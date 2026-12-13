//! The codec of each value that crosses to an island as bytes, as an expression: one of the
//! runtime's `IslandCodecs` for a value the runtime holds, and for a struct or an enum of the
//! crate's, its type's `_islandCodec()`, which writes its codec out in place over the codecs of
//! its fields. A type that holds itself through a box reaches its own codec only as a value is
//! written or read, so making one never recurses.

mod records;

use rydshift_ir::types::Tys;
use std::collections::BTreeSet;

use rydshift_ir::call::TraitId;
use rydshift_ir::island::home::Scalar;
use rydshift_ir::item::{Code, Function, Item};
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{ArrayLength, IntType, Type};

use crate::SwiftCodegen;
use crate::runtime::island::{Codec, IslandMember};
use crate::runtime::{IslandType, Runtime};
use crate::swift::{Argument, Expression, Statement};
use crate::types::stepped;
use crate::witnesses::Witnessed;

/// The field of a value that stays in an island: the handle it is held by.
pub(crate) const HANDLE: &str = "_handle";

/// The static function of a type of the crate's that gives its codec.
const CODEC: &str = "_islandCodec";

/// `IslandCodecs.<codec>`.
pub(crate) fn codecs(codec: Codec) -> Expression {
    Runtime::Island(IslandType::Codecs)
        .value()
        .member(codec.as_str())
}

/// `&name`: a variable handed to be changed.
pub(crate) fn inout(name: &str) -> Expression {
    Expression::Prefix {
        operator: "&",
        operand: Box::new(Expression::name(name)),
    }
}

/// `try codec.encode(value, &writer)`.
pub(crate) fn encoded(codec: Expression, value: Expression, writer: &str) -> Statement {
    Statement::Expression(
        codec
            .member(IslandMember::Encode.as_str())
            .call(vec![value, inout(writer)])
            .tried(),
    )
}

/// `try codec.decode(&reader)`.
pub(crate) fn decoded(codec: Expression, reader: &str) -> Expression {
    codec
        .member(IslandMember::Decode.as_str())
        .call(vec![inout(reader)])
        .tried()
}

impl SwiftCodegen<'_> {
    /// Reports that a value of `what` crosses to an island where it has no codec.
    fn uncrossed<T>(&self, span: SpanId, what: &str) -> Option<T> {
        self.error(
            span,
            format!("rydshift: {what} was selected to cross to an island, and has no codec"),
        );
        None
    }

    /// Whether `ty` is a slice of values that stay in the island, which stays there with them.
    pub(crate) fn kept_elements(&self, ty: &Type) -> bool {
        matches!(ty, Type::Slice(element) if matches!(&**element, Type::Adt(symbol, _, _)
            if self.context.index.adt(*symbol).is_some_and(|adt| adt.fields().is_none())))
    }

    /// The codec of a value of type `ty`, whose `Value` is the Swift type the back end gives it.
    pub(crate) fn island_codec(&self, ty: &Type, span: SpanId) -> Option<Expression> {
        if let Some(scalar) = Scalar::of(ty) {
            return Some(codecs(Codec::Scalar(scalar)));
        }
        // A value of a slot crosses as its entry, by the holder of the slot's values.
        let held = self
            .slot_codecs
            .borrow()
            .iter()
            .find(|(slot, _, _)| slot == ty)
            .map(|(_, holder, member)| (holder.clone(), *member));
        if let Some((holder, member)) = held {
            return Some(Expression::name(&holder).member(member));
        }
        let applied = |codec: Codec, parts: &[Type]| -> Option<Expression> {
            let parts = parts
                .iter()
                .map(|part| self.island_codec(part, span))
                .collect::<Option<Vec<_>>>()?;
            Some(codecs(codec).call(parts))
        };
        match ty {
            Type::Unit => Some(codecs(Codec::Unit)),
            Type::RawPointer { .. } => self.uncrossed(span, "a raw pointer"),
            Type::Std(StdType::PhantomData, _) => Some(codecs(Codec::PhantomData)),
            Type::Str => Some(codecs(Codec::Text)),
            Type::Std(StdType::String, _) => Some(codecs(Codec::String)),
            Type::Std(StdType::FmtError, _) => Some(codecs(Codec::FmtError)),
            Type::Std(StdType::FromUtf8Error, _) => Some(codecs(Codec::FromUtf8Error)),
            // A payload the island keeps, or the program's that it holds, is reached through the
            // island's entries.
            Type::Std(StdType::IoError, _) => {
                self.import_island()?;
                Some(codecs(Codec::IoError).call(vec![self.island_entries()]))
            }
            Type::TraitObject(object) if object.trait_id == TraitId::Std(StdTrait::Error) => {
                self.import_island()?;
                Some(codecs(Codec::ErrorObject).call(vec![self.island_entries()]))
            }
            // A slice of values that stay in the island is lent where they are, however it is
            // borrowed.
            Type::Reference { pointee, .. } if self.kept_elements(pointee) => {
                Some(codecs(Codec::HandleElements))
            }
            Type::Slice(_) if self.kept_elements(ty) => Some(codecs(Codec::HandleElements)),
            // What is borrowed crosses as what it borrows, which a shared borrow is in Swift, and
            // an allocation shared with the island inside it is lent for the call.
            Type::Reference {
                mutable: false,
                pointee,
            } if rydshift_ir::island::shared::holds_shared(pointee, &|symbol| {
                self.context.index.adt(symbol).and_then(|adt| adt.fields())
            }) =>
            {
                Some(codecs(Codec::Lending).call(vec![self.island_codec(pointee, span)?]))
            }
            Type::Reference {
                mutable: false,
                pointee,
            } => self.island_codec(pointee, span),
            Type::Slice(element) => applied(Codec::Slice, std::slice::from_ref(&**element)),
            Type::Std(StdType::Vec, arguments) => match arguments.first() {
                Some(element) => applied(Codec::Vec, std::slice::from_ref(element)),
                None => self.uncrossed(span, "a vector of nothing"),
            },
            Type::Std(StdType::Box, arguments) => match arguments.first() {
                // A box owns its slice, whose elements cross as a vector's do.
                Some(Type::Slice(element)) => Some(codecs(Codec::Box).call(vec![applied(
                    Codec::Slice,
                    std::slice::from_ref(&**element),
                )?])),
                Some(inner) => applied(Codec::Box, std::slice::from_ref(inner)),
                None => self.uncrossed(span, "a box of nothing"),
            },
            Type::Std(StdType::Option, arguments) => match arguments.first() {
                Some(payload) => applied(Codec::Option, std::slice::from_ref(payload)),
                None => self.uncrossed(span, "an option of nothing"),
            },
            // One allocation the program and the island share, reached through its entries.
            Type::Std(StdType::Rc, arguments) => match arguments.first() {
                Some(value) => {
                    self.import_island()?;
                    Some(
                        codecs(Codec::Shared)
                            .call(vec![self.island_entries(), self.island_codec(value, span)?]),
                    )
                }
                None => self.uncrossed(span, "an `Rc` of nothing"),
            },
            // A number that is never zero is held as its integer, and crosses as one.
            Type::Std(StdType::NonZero, arguments) => match arguments.first() {
                Some(integer) => self.island_codec(integer, span),
                None => self.uncrossed(span, "a number that is never zero of no integer"),
            },
            // An owned path is the vector of its bytes, and a borrowed one those bytes.
            Type::Std(StdType::Path(PathType::OsString | PathType::PathBuf), _) => {
                Some(codecs(Codec::Vec).call(vec![codecs(Codec::Scalar(Scalar::Int(IntType::U8)))]))
            }
            Type::Std(StdType::Path(PathType::OsStr | PathType::Path), _) => {
                Some(codecs(Codec::OsBytes))
            }
            // An ordered collection is built again with how its keys compare, and a map with what
            // drops its entries, which it holds.
            Type::Std(standard @ (StdType::BTreeMap | StdType::BTreeSet), arguments) => {
                let held = if *standard == StdType::BTreeMap { 2 } else { 1 };
                let Some(key) = arguments.first() else {
                    return self.uncrossed(span, "an ordered collection without its keys");
                };
                let codec = if *standard == StdType::BTreeMap {
                    Codec::BTreeMap
                } else {
                    Codec::BTreeSet
                };
                let mut parts = Vec::new();
                for part in arguments.iter().take(held) {
                    parts.push(self.island_codec(part, span)?);
                }
                parts.push(Expression::Metatype(self.key_witness(
                    Witnessed::Ord,
                    key,
                    span,
                )?));
                if let Codec::BTreeMap = codec
                    && let Some(value) = arguments.get(1)
                {
                    parts.extend(self.map_drops(key, value, span)?);
                }
                Some(codecs(codec).call(parts))
            }
            // A hashed collection of the default hasher is built again from its entries in the
            // order they were inserted, with how its keys hash and compare.
            Type::Std(standard @ (StdType::HashMap | StdType::HashSet), arguments) => {
                let (held, codec) = if *standard == StdType::HashMap {
                    (2, Codec::HashMap)
                } else {
                    (1, Codec::HashSet)
                };
                let (Some(values @ [key, ..]), Some(Type::Std(StdType::RandomState, _))) =
                    (arguments.get(..held), arguments.get(held))
                else {
                    return self.uncrossed(
                        span,
                        "a hash map or set without its default randomized state",
                    );
                };
                let mut parts = Vec::new();
                for value in values {
                    parts.push(self.island_codec(value, span)?);
                }
                parts.push(Expression::Metatype(self.key_witness(
                    Witnessed::Hash,
                    key,
                    span,
                )?));
                parts.push(Expression::Metatype(self.key_witness(
                    Witnessed::PartialEq,
                    key,
                    span,
                )?));
                parts.push(self.table_group());
                Some(codecs(codec).call(parts))
            }
            Type::Std(StdType::RandomState, _) => Some(codecs(Codec::RandomState)),
            Type::Std(StdType::Ordering, _) => Some(codecs(Codec::Ordering)),
            Type::Std(StdType::ExitCode, _) => Some(codecs(Codec::ExitCode)),
            Type::Std(StdType::Duration, _) => Some(codecs(Codec::Duration)),
            Type::Std(StdType::IpAddr, _) => Some(codecs(Codec::IpAddr)),
            Type::Std(StdType::Ipv4Addr, _) => Some(codecs(Codec::Ipv4Addr)),
            Type::Std(StdType::Ipv6Addr, _) => Some(codecs(Codec::Ipv6Addr)),
            Type::Std(StdType::SocketAddr, _) => Some(codecs(Codec::SocketAddr)),
            Type::Std(StdType::SocketAddrV4, _) => Some(codecs(Codec::SocketAddrV4)),
            Type::Std(StdType::SocketAddrV6, _) => Some(codecs(Codec::SocketAddrV6)),
            // A range is its ends, as the runtime holds it: stepped or as a value.
            Type::Std(StdType::Range, arguments) => match arguments.as_slice() {
                [bound] if stepped(bound) => applied(Codec::Range, arguments),
                [_] => applied(Codec::ValueRange, arguments),
                _ => self.uncrossed(span, "a range of other than one type"),
            },
            Type::Std(StdType::Cow, arguments) => match arguments.as_slice() {
                [_, _] => applied(Codec::Cow, arguments),
                _ => self.uncrossed(span, "a `Cow` without what it borrows and owns"),
            },
            // The IR holds a `ControlFlow` as a result, what continues first.
            Type::Std(StdType::Result | StdType::ControlFlow, arguments) => {
                match arguments.as_slice() {
                    [_, _] => applied(Codec::Result, arguments),
                    _ => self.uncrossed(span, "a result of other than two types"),
                }
            }
            Type::Array {
                element,
                length: ArrayLength::Constant(length),
            } => match usize::try_from(*length) {
                Ok(length) => Some(codecs(Codec::Array).call_with(vec![
                    Argument::unlabelled(self.island_codec(element, span)?),
                    Argument {
                        label: Some("length".to_owned()),
                        value: Expression::index(length),
                    },
                ])),
                Err(_) => self.uncrossed(span, "an array longer than memory"),
            },
            Type::Tuple(fields) => match fields.as_slice() {
                [] => Some(codecs(Codec::Unit)),
                [_] => applied(Codec::Tuple1, fields),
                _ => applied(Codec::Tuple, fields),
            },
            // The crate's own type has its codec beside it; a linked crate's, or one generic
            // over types, is written where it crosses.
            Type::Adt(symbol, arguments, _)
                if arguments.is_empty() && symbol.krate == self.context.krate.key =>
            {
                Some(
                    Expression::TypeName(self.swift_type(ty, Some(span))?)
                        .member(CODEC)
                        .call(Vec::new()),
                )
            }
            Type::Adt(..) => self.crossing_record_codec(ty, span),
            Type::Never
            | Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Reference { mutable: true, .. }
            | Type::Array {
                length: ArrayLength::Parameter(_) | ArrayLength::Computed(_),
                ..
            }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Std(_, _)
            | Type::Host(_) => self.uncrossed(span, "a value of a type with no bytes to cross as"),
        }
    }

    /// Whether values of `symbol`, a type of the crate's, cross to its island as bytes: the
    /// signature of an island function of the crate names it, or the payload of an `io::Error`
    /// that crosses as its value does, or a field of a type that does.
    fn crosses(&self, symbol: SymbolId) -> bool {
        let mut found = BTreeSet::new();
        for payload in &self.context.krate.island_payloads {
            self.crossing_types(
                &Type::Adt(payload.symbol, Tys::new(Vec::new()), Box::default()),
                &mut found,
            );
        }
        let mut signature = |function: &Function| {
            if let Code::Island(island) = &function.code {
                for param in &island.params {
                    self.crossing_types(&param.ty, &mut found);
                }
                self.crossing_types(&function.output, &mut found);
                // What the island hands the program's methods through a proxy, and what they
                // give back, crosses too.
                for method in island.proxied.iter().flat_map(|proxied| &proxied.methods) {
                    for (ty, _) in &method.inputs {
                        self.crossing_types(ty, &mut found);
                    }
                    self.crossing_types(&method.output, &mut found);
                }
            }
        };
        for item in self
            .context
            .krate
            .modules
            .iter()
            .flat_map(|module| &module.items)
        {
            match item {
                Item::Function(function) => signature(function),
                Item::Impl(implementation) => {
                    implementation.functions.iter().for_each(&mut signature);
                }
                Item::Trait(trait_item) => trait_item
                    .methods
                    .iter()
                    .filter_map(|method| method.default.as_ref())
                    .for_each(&mut signature),
                Item::Adt(_) | Item::TypeAlias(_) | Item::Constant(_) => {}
            }
        }
        found.contains(&symbol)
    }

    /// Adds to `found` each record type a value of `ty` is made of.
    fn crossing_types(&self, ty: &Type, found: &mut BTreeSet<SymbolId>) {
        match ty {
            Type::Adt(symbol, arguments, _) => {
                for argument in arguments {
                    self.crossing_types(argument, found);
                }
                if found.insert(*symbol)
                    && let Some(fields) =
                        self.context.index.adt(*symbol).and_then(|adt| adt.fields())
                {
                    for field in fields.variants.iter().flat_map(|variant| &variant.fields) {
                        self.crossing_types(&field.ty, found);
                    }
                }
            }
            Type::Reference { pointee, .. } | Type::RawPointer { pointee, .. } => {
                self.crossing_types(pointee, found)
            }
            Type::Array { element, .. } | Type::Slice(element) => {
                self.crossing_types(element, found);
            }
            Type::Tuple(parts) | Type::Std(_, parts) => {
                for part in parts {
                    self.crossing_types(part, found);
                }
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_) => {}
        }
    }
}
