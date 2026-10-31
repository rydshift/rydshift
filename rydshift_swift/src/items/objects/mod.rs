//! A trait object of a trait of the crate's is a struct beside the trait's protocol,
//! `Dyn_<Trait>`: a closure for each method its vtable holds, which calls the method of the impl
//! the object was made with on the value it was made of, the object of each supertrait, made of
//! the same value, and what drops that value where the object owns it. Where the vtable holds
//! every method, its `Witness` is the impl of the trait for the trait object.

mod made;

use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::item::{Trait, TraitMethod};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{TraitObject, Type};

use super::Placed;
use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::runtime::panic_type;
use crate::swift::{
    Declaration, Expression, Function as SwiftFunction, Param, Statement, Type as SwiftType,
};
use crate::types::changed_in_place;

/// The member of a trait object that drops the value it was made of, where it owns it.
const GLUE: &str = "glue";

/// The impl of a trait for a trait object of it, declared in the object's struct.
const WITNESS: &str = "Witness";

/// How a method in a vtable takes the value the object was made of.
#[derive(Clone, Copy)]
pub(crate) enum Receiver {
    Shared,
    Mutable,
}

/// A method a trait object's vtable holds.
pub(crate) struct ObjectMethod<'ir> {
    pub(crate) method: &'ir TraitMethod,
    /// The name the trait declares it by, which each impl's witness names it by.
    pub(crate) name: String,
    pub(crate) receiver: Receiver,
}

impl ObjectMethod<'_> {
    /// The member of the object that holds the closure the method calls.
    pub(crate) fn field(&self) -> String {
        format!("_{}", self.name)
    }
}

/// A supertrait whose object a trait object holds.
pub(crate) struct ObjectSupertrait {
    pub(crate) symbol: SymbolId,
    pub(crate) field: String,
}

/// What a trait object of a trait holds.
pub(crate) struct ObjectShape<'ir> {
    pub(crate) symbol: SymbolId,
    pub(crate) methods: Vec<ObjectMethod<'ir>>,
    pub(crate) supertraits: Vec<ObjectSupertrait>,
    /// Whether the vtable holds every method of the trait, and the trait's protocol asks for no
    /// witness of a bound, so the object has a witness of the trait.
    pub(crate) complete: bool,
}

fn is_self(ty: &Type) -> bool {
    matches!(ty, Type::Parameter(id) if id.is_self)
}

impl<'ir> SwiftCodegen<'ir> {
    /// How a trait object's vtable holds `method`: none where Rust leaves it out (generic, or
    /// of `Self: Sized`) or where it takes its receiver other than by reference.
    fn object_receiver(&self, method: &TraitMethod) -> Option<Receiver> {
        let generic = method.generics.params.iter().any(|param| !param.id.is_self);
        let handed = method.generics.bounds.iter().any(|bound| {
            (bound.trait_id == TraitId::Std(StdTrait::Sized) && is_self(&bound.self_ty))
                || self.witnessed(bound.trait_id)
                || self.direct_protocol(bound.trait_id).is_some()
        });
        let (Type::Reference { mutable, pointee }, rest) = method.params.split_first()? else {
            return None;
        };
        let mut mentioned = Vec::new();
        for ty in rest.iter().chain(std::iter::once(&method.output)) {
            ty.collect_parameters(&mut mentioned);
        }
        if generic || handed || !mentioned.is_empty() || !is_self(pointee) {
            return None;
        }
        Some(if *mutable {
            Receiver::Mutable
        } else {
            Receiver::Shared
        })
    }

    /// What a trait object of the trait `symbol` holds, or why it is not translated.
    pub(crate) fn object_shape(&self, symbol: SymbolId) -> Result<ObjectShape<'ir>, &'static str> {
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            return Err("a trait object of a trait the crate does not link");
        };
        if trait_item.host.is_some() {
            return Err("a trait object of a trait that stands for a protocol of Swift's");
        }
        if trait_item
            .generics
            .params
            .iter()
            .any(|param| !param.id.is_self)
        {
            return Err("a trait object of a generic trait");
        }
        if !trait_item.associated_types.is_empty() || !trait_item.associated_constants.is_empty() {
            return Err("a trait object of a trait with associated types or constants");
        }
        let mut supertraits = Vec::new();
        for (index, supertrait) in trait_item.supertraits.iter().enumerate() {
            if !self.witnessed(supertrait.trait_id) {
                continue;
            }
            let TraitId::User(inherited) = supertrait.trait_id else {
                return Err(
                    "a trait object of a trait with a supertrait of the standard library's",
                );
            };
            self.object_shape(inherited)?;
            supertraits.push(ObjectSupertrait {
                symbol: inherited,
                field: format!("super_{index}"),
            });
        }
        // The protocol of a trait with bounds but its own has their witnesses, which no object's
        // witness could declare: the object's `Value` is not the impl's.
        let own = own_bound(trait_item);
        let mut complete =
            trait_item
                .generics
                .bounds
                .iter()
                .enumerate()
                .all(|(position, bound)| {
                    Some(position) == own
                        || (!self.witnessed(bound.trait_id)
                            && self.direct_protocol(bound.trait_id).is_none())
                });
        let mut methods = Vec::new();
        for method in &trait_item.methods {
            let Some(receiver) = self.object_receiver(method) else {
                complete = false;
                continue;
            };
            let Some(name) = self.symbol_name(method.symbol) else {
                return Err(
                    "a trait object of a trait whose methods the symbol table does not name",
                );
            };
            methods.push(ObjectMethod {
                method,
                name,
                receiver,
            });
        }
        Ok(ObjectShape {
            symbol,
            methods,
            supertraits,
            complete,
        })
    }

    /// `object_shape`, reporting at `span` why it is not translated.
    pub(crate) fn object_shape_at(
        &self,
        symbol: SymbolId,
        span: Option<SpanId>,
    ) -> Option<ObjectShape<'ir>> {
        match self.object_shape(symbol) {
            Ok(shape) => Some(shape),
            Err(reason) => self.unsupported(span, reason),
        }
    }

    /// Whether a trait object of the trait `symbol` calls a method of the value it is made of.
    pub(crate) fn object_reads(&self, symbol: SymbolId) -> bool {
        self.object_shape(symbol).is_ok_and(|shape| {
            !shape.methods.is_empty()
                || shape
                    .supertraits
                    .iter()
                    .any(|supertrait| self.object_reads(supertrait.symbol))
        })
    }

    /// The namespace the struct of a trait object of the trait `symbol` is in, its protocol's,
    /// and the struct's name.
    fn object_name(&self, symbol: SymbolId, span: Option<SpanId>) -> Option<(Vec<String>, String)> {
        let path = self.context.index.path(self.context.krate, symbol);
        let Some((name, namespace)) = path.as_deref().and_then(<[String]>::split_last) else {
            self.error_at(span, "rydshift: a trait the Swift back end cannot name");
            return None;
        };
        Some((namespace.to_vec(), format!("Dyn_{name}")))
    }

    /// The Swift type of a trait object of the trait `symbol`: the struct beside its protocol.
    fn object_type_of(&self, symbol: SymbolId, span: Option<SpanId>) -> Option<SwiftType> {
        self.object_shape_at(symbol, span)?;
        let (mut path, name) = self.object_name(symbol, span)?;
        path.push(name);
        Some(SwiftType::Named {
            path,
            arguments: Vec::new(),
        })
    }

    /// The Swift type of `object`, a trait object.
    pub(crate) fn trait_object_type(
        &self,
        object: &TraitObject,
        span: Option<SpanId>,
    ) -> Option<SwiftType> {
        let TraitId::User(symbol) = object.trait_id else {
            return self.unsupported(span, "a trait object");
        };
        if !object.associated.is_empty() {
            return self.unsupported(
                span,
                "a trait object that fixes its trait's associated types",
            );
        }
        self.object_type_of(symbol, span)
    }

    /// The witness of the impl of a trait of the crate's for a trait object of it, which `proof`
    /// proves by the object's vtable: the object's `Witness`.
    pub(crate) fn object_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let (ProofSource::Vtable { supertraits }, TraitId::User(symbol), Type::TraitObject(object)) = (
            &proof.source,
            proof.trait_ref.trait_id,
            &proof.trait_ref.self_ty,
        ) else {
            return self.unsupported(Some(span), "an impl a generic item is handed");
        };
        let shape = self.object_shape_at(symbol, Some(span))?;
        if !supertraits.is_empty() || !shape.complete {
            return self.unsupported(
                Some(span),
                "the impl of a trait for a trait object whose vtable does not hold all of it",
            );
        }
        Some(
            self.trait_object_type(object, Some(span))?
                .member(WITNESS, Vec::new()),
        )
    }

    /// The struct a trait object of `trait_item` is, where the Swift back end translates one.
    pub(crate) fn trait_object(&self, trait_item: &'ir Trait) -> Vec<Placed> {
        // A module that already failed has no file, and what failed would be reported again.
        if self.failed.get() {
            return Vec::new();
        }
        let Ok(shape) = self.object_shape(trait_item.symbol) else {
            return Vec::new();
        };
        self.object_declaration(&shape)
            .map(|declaration| vec![Placed::Member(declaration)])
            .unwrap_or_default()
    }

    fn object_declaration(&self, shape: &ObjectShape<'ir>) -> Option<Declaration> {
        let span = self.symbol_span(shape.symbol);
        let (_, name) = self.object_name(shape.symbol, span)?;
        let object = self.object_type_of(shape.symbol, span)?;
        let mut fields = Vec::new();
        for method in &shape.methods {
            let mut params = Vec::new();
            for ty in method.method.params.iter().skip(1) {
                params.push(self.swift_type(ty, span)?);
            }
            fields.push((
                method.field(),
                SwiftType::Function {
                    params,
                    throws: Some(Box::new(panic_type())),
                    output: Box::new(self.swift_type(&method.method.output, span)?),
                },
            ));
        }
        for supertrait in &shape.supertraits {
            fields.push((
                supertrait.field.clone(),
                self.object_type_of(supertrait.symbol, span)?,
            ));
        }
        fields.push((GLUE.to_owned(), glue_type()));
        let mut members: Vec<Declaration> = fields
            .iter()
            .map(|(field, ty)| Declaration::Stored {
                name: field.clone(),
                ty: ty.clone(),
            })
            .collect();
        members.push(Declaration::Initializer {
            params: fields
                .iter()
                .map(|(field, ty)| Param {
                    label: None,
                    name: field.clone(),
                    ty: ty.clone(),
                    inout: false,
                })
                .collect(),
            body: fields
                .iter()
                .map(|(field, _)| Statement::Assign {
                    target: Expression::SelfValue.member(field),
                    value: Expression::name(field),
                })
                .collect(),
        });
        members.push(Declaration::Function(SwiftFunction {
            name: "drop".to_owned(),
            is_static: false,
            generics: Vec::new(),
            params: Vec::new(),
            throws: Some(panic_type()),
            output: SwiftType::unit(),
            requirements: Vec::new(),
            body: Some(vec![Statement::Expression(
                Expression::SelfValue.member(GLUE).call(Vec::new()).tried(),
            )]),
        }));
        if shape.complete {
            members.push(self.object_witness_declaration(shape, &object, span)?);
        }
        Some(Declaration::Struct {
            name,
            generics: Vec::new(),
            members,
        })
    }

    /// The object's `Witness`: each method calls the object's closure.
    fn object_witness_declaration(
        &self,
        shape: &ObjectShape<'ir>,
        object: &SwiftType,
        span: Option<SpanId>,
    ) -> Option<Declaration> {
        let Some(place) = span else {
            self.error_unplaced("rydshift: a trait with no place in the source");
            return None;
        };
        let protocol = self.witness_protocol(TraitId::User(shape.symbol), place)?;
        let dynamic = Type::TraitObject(TraitObject {
            trait_id: TraitId::User(shape.symbol),
            associated: Vec::new(),
        });
        let mut members = vec![Declaration::TypeAlias {
            name: "Value".to_owned(),
            ty: object.clone(),
        }];
        for method in &shape.methods {
            let mutable = matches!(method.receiver, Receiver::Mutable);
            let receiver = Type::Reference {
                mutable,
                pointee: Box::new(dynamic.clone()),
            };
            let mut params = vec![Param {
                label: None,
                name: "param0".to_owned(),
                ty: self.swift_type(&receiver, span)?,
                inout: false,
            }];
            let mut arguments = Vec::new();
            for (position, ty) in method.method.params.iter().enumerate().skip(1) {
                let name = format!("param{position}");
                params.push(Param {
                    label: None,
                    name: name.clone(),
                    ty: self.swift_type(ty, span)?,
                    inout: false,
                });
                arguments.push(Expression::Name(name));
            }
            let held = if mutable && !changed_in_place(&dynamic) {
                Expression::name("param0").member("value")
            } else {
                Expression::name("param0")
            };
            members.push(Declaration::Function(SwiftFunction {
                name: method.name.clone(),
                is_static: true,
                generics: Vec::new(),
                params,
                throws: Some(panic_type()),
                output: self.swift_type(&method.method.output, span)?,
                requirements: Vec::new(),
                body: Some(vec![Statement::Return(Some(
                    held.member(&method.field()).call(arguments).tried(),
                ))]),
            }));
        }
        Some(Declaration::Witness {
            name: WITNESS.to_owned(),
            generics: Vec::new(),
            conforms: vec![protocol],
            requirements: Vec::new(),
            members,
        })
    }
}

/// The trait object behind the boxes, pins, counted pointers and references of `ty`.
pub(crate) fn object_behind(ty: &Type) -> Option<&TraitObject> {
    match ty {
        Type::TraitObject(object) => Some(object),
        Type::Reference { pointee, .. } => object_behind(pointee),
        Type::Std(StdType::Box | StdType::Pin | StdType::Rc, held) => {
            held.first().and_then(object_behind)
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
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::Host(_) => None,
    }
}

/// The type of what drops the value a trait object was made of.
fn glue_type() -> SwiftType {
    SwiftType::Function {
        params: Vec::new(),
        throws: Some(Box::new(panic_type())),
        output: Box::new(SwiftType::unit()),
    }
}
