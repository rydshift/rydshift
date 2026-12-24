//! The codec of each value that crosses to an island as bytes, as an expression: one of the
//! runtime's `IslandCodecs` for a value the runtime holds, and for a struct or an enum of the
//! crate's, its type's `_islandCodec()`, which writes its codec out in place over the codecs of
//! its fields. A type that holds itself through a box reaches its own codec only as a value is
//! written or read, so making one never recurses.

mod collections;
mod parts;
mod records;

use rydshift_ir::types::{Ty, Tys};
use std::collections::BTreeSet;

use rydshift_ir::call::TraitId;
use rydshift_ir::island::home::Scalar;
use rydshift_ir::item::{Code, Function, Item};
use rydshift_ir::std_item::path::PathType;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{ArrayLength, IntType, Type};

use super::binding::layouts::kind;
use crate::SwiftCodegen;
use crate::runtime::island::{Codec, IslandMember};
use crate::runtime::{IslandType, Runtime};
use crate::swift::{Argument, Expression, Statement, Type as SwiftType};
use crate::types::mutable_reference_is_object;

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
    pub(crate) fn uncrossed<T>(&self, span: SpanId, what: &str) -> Option<T> {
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
        self.deeper(|| self.written_codec(ty, span))
    }

    /// The codec of a value of type `ty`, inside what `island_codec` was asked for.
    fn written_codec(&self, ty: &Type, span: SpanId) -> Option<Expression> {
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
            Type::Never => Some(codecs(Codec::Never)),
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
            // A trait object in an allocation shared with the island is an object of either side.
            Type::TraitObject(_) => self.shared_object_codec(ty, span),
            // A slice of values that stay in the island is lent where they are, however it is
            // borrowed.
            Type::Reference { pointee, .. } if self.kept_elements(pointee) => {
                Some(codecs(Codec::HandleElements))
            }
            Type::Slice(_) if self.kept_elements(ty) => Some(codecs(Codec::HandleElements)),
            // A shared slice the program holds where it lies, as the type printer writes it but at
            // the top of an island's signature, comes back as the program's own window of it.
            Type::Reference {
                mutable: false,
                pointee,
            } if !self.signature_value()
                && self.written_as_place(ty)
                && let Type::Slice(element) = &**pointee =>
            {
                let held = codecs(Codec::HeldSlice)
                    .call(vec![self.island_codec(element, span)?, kind(pointee)]);
                let shares = rydshift_ir::island::shared::holds_shared(pointee, &|symbol| {
                    self.context.index.adt(symbol).and_then(|adt| adt.fields())
                });
                Some(if shares {
                    codecs(Codec::Lending).call(vec![held])
                } else {
                    held
                })
            }
            // A shared reference to a sized value the program holds where it lies, inside what
            // crosses or where the binding keeps it at the top, is the program's `MutRef` of it.
            Type::Reference {
                mutable: false,
                pointee,
            } if self.written_as_place(ty)
                && (!self.signature_value()
                    || self.island_places.get() && !matches!(**pointee, Type::Slice(_))) =>
            {
                let value = self.island_codec(pointee, span)?;
                let shares = rydshift_ir::island::shared::holds_shared(pointee, &|symbol| {
                    self.context.index.adt(symbol).and_then(|adt| adt.fields())
                });
                let value = if shares {
                    codecs(Codec::Lending).call(vec![value])
                } else {
                    value
                };
                Some(codecs(Codec::HeldValue).call(vec![value, kind(pointee)]))
            }
            // What is borrowed crosses as what it borrows, which a shared borrow is in Swift, and
            // an allocation shared with the island inside it is lent for the call.
            Type::Reference {
                mutable: false,
                pointee,
            } if rydshift_ir::island::shared::holds_shared(pointee, &|symbol| {
                self.context.index.adt(symbol).and_then(|adt| adt.fields())
            }) =>
            {
                let lending = codecs(Codec::Lending).call(vec![self.island_codec(pointee, span)?]);
                Some(self.referring_codec(lending, pointee))
            }
            Type::Reference {
                mutable: false,
                pointee,
            } => Some(self.referring_codec(self.island_codec(pointee, span)?, pointee)),
            // An answer that refers into what the call lent to change is where it refers.
            Type::Reference {
                mutable: true,
                pointee,
            } if let Some(placed) = self.placed_codec(pointee, span) => Some(placed),
            Type::Reference {
                mutable: true,
                pointee,
            } => self.changing_codec(pointee, span),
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
            // One allocation or cell the program and the island share, reached through its entries.
            Type::Std(
                linked @ (StdType::Rc
                | StdType::Weak
                | StdType::Cell
                | StdType::RefCell
                | StdType::OnceCell
                | StdType::OnceLock
                | StdType::Mutex
                | StdType::RwLock
                | StdType::Atomic),
                arguments,
            ) => match arguments.first() {
                Some(value) => {
                    self.import_island()?;
                    let codec = match linked {
                        StdType::Weak => Codec::Weak,
                        StdType::Cell => Codec::Cell,
                        StdType::RefCell => Codec::RefCell,
                        StdType::OnceCell | StdType::OnceLock => Codec::Once,
                        StdType::Mutex => Codec::Mutex,
                        StdType::RwLock => Codec::RwLock,
                        StdType::Atomic => Codec::Atomic,
                        _ => Codec::Shared,
                    };
                    // A mutable reference a cell holds is the cell's to number, wherever the cell
                    // crosses, and never a place among what the call lent.
                    let celled = !matches!(linked, StdType::Rc | StdType::Weak | StdType::Atomic);
                    let outer = celled.then(|| self.answer_lent.replace(None)).flatten();
                    let held = self.island_codec(value, span);
                    if celled {
                        self.answer_lent.replace(outer);
                    }
                    let mut arguments = vec![
                        Argument {
                            label: None,
                            value: self.island_entries(),
                        },
                        Argument {
                            label: None,
                            value: held?,
                        },
                    ];
                    if matches!(linked, StdType::Rc | StdType::Weak) {
                        arguments.push(Argument::unlabelled(kind(value)));
                    }
                    // Which kind of once cell it is, which differs where it is initialized
                    // from within its own closure.
                    if let once @ (StdType::OnceCell | StdType::OnceLock) = linked {
                        arguments.push(Argument {
                            label: Some("kind".to_owned()),
                            value: Expression::Implicit(
                                if *once == StdType::OnceCell {
                                    "cell"
                                } else {
                                    "lock"
                                }
                                .to_owned(),
                            ),
                        });
                    }
                    Some(codecs(codec).call_with(arguments))
                }
                None => self.uncrossed(span, "a shared allocation or a cell of nothing"),
            },
            // An owned path is the vector of its bytes, and a borrowed one those bytes.
            Type::Std(StdType::Path(PathType::OsString | PathType::PathBuf), _) => {
                Some(codecs(Codec::Vec).call(vec![codecs(Codec::Scalar(Scalar::Int(IntType::U8)))]))
            }
            Type::Std(StdType::Path(PathType::OsStr | PathType::Path), _) => {
                Some(codecs(Codec::OsBytes))
            }
            Type::Std(StdType::RandomState, _) => Some(codecs(Codec::RandomState)),
            Type::Std(StdType::Ordering, _) => Some(codecs(Codec::Ordering)),
            Type::Std(StdType::ExitCode, _) => Some(codecs(Codec::ExitCode)),
            Type::Std(StdType::Duration, _) => Some(codecs(Codec::Duration)),
            // A buffer of vectored io the island hands the program is the bytes it views.
            Type::Std(StdType::IoSlice, _) => self.island_codec(
                &Type::Reference {
                    mutable: false,
                    pointee: Ty::new(Type::Slice(Ty::new(Type::Int(IntType::U8)))),
                },
                span,
            ),
            Type::Std(StdType::IpAddr, _) => Some(codecs(Codec::IpAddr)),
            Type::Std(StdType::Ipv4Addr, _) => Some(codecs(Codec::Ipv4Addr)),
            Type::Std(StdType::Ipv6Addr, _) => Some(codecs(Codec::Ipv6Addr)),
            Type::Std(StdType::SocketAddr, _) => Some(codecs(Codec::SocketAddr)),
            Type::Std(StdType::SocketAddrV4, _) => Some(codecs(Codec::SocketAddrV4)),
            Type::Std(StdType::SocketAddrV6, _) => Some(codecs(Codec::SocketAddrV6)),
            Type::Std(StdType::Cow, arguments) => match arguments.as_slice() {
                // A borrow that keeps its place crosses as the reference it is.
                [borrowed, owned] => {
                    let reference = Type::Reference {
                        mutable: false,
                        pointee: Ty::new(borrowed.clone()),
                    };
                    if self.held_reference(&reference) {
                        applied(Codec::Cow, &[reference, owned.clone()])
                    } else {
                        applied(Codec::Cow, arguments)
                    }
                }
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
            Type::Bool
            | Type::Char
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Array {
                length: ArrayLength::Parameter(_) | ArrayLength::Computed(_),
                ..
            }
            | Type::Function { .. }
            | Type::Host(_) => self.uncrossed(span, "a value of a type with no bytes to cross as"),
            Type::Std(standard, arguments) => self
                .collection_codec(*standard, arguments, span)
                .unwrap_or_else(|| {
                    self.uncrossed(span, "a value of a type with no bytes to cross as")
                }),
        }
    }

    /// The codec of a mutable reference to a `pointee` inside another value, which is read back
    /// into the place it names once the call is over.
    fn changing_codec(&self, pointee: &Type, span: SpanId) -> Option<Expression> {
        let codec = self.island_codec(pointee, span)?;
        if matches!(pointee, Type::Slice(_)) {
            return Some(codecs(Codec::ChangingSlice).call(vec![codec]));
        }
        if self.stays_in_island(pointee) {
            return Some(codecs(Codec::ChangingHandle).call(vec![codec]));
        }
        if !mutable_reference_is_object(pointee) {
            return Some(codecs(Codec::Changing).call(vec![codec]));
        }
        let ty = self.swift_type(pointee, Some(span))?;
        let replace = Expression::Closure {
            params: vec![("lent".to_owned(), ty.clone()), ("left".to_owned(), ty)],
            throws: None,
            output: SwiftType::unit(),
            body: vec![Statement::Assign {
                target: Expression::name("_"),
                value: Expression::name("lent")
                    .member("replace")
                    .call_labelled("with", Expression::name("left")),
            }],
        };
        Some(codecs(Codec::ChangingObject).call(vec![codec, replace]))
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
                for ty in island.crossing_types() {
                    self.crossing_types(ty, &mut found);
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
