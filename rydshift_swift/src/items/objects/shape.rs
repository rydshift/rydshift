//! What a trait object of a trait of the crate's holds: the methods its vtable holds, the
//! objects of its supertraits, and the formatting of those of the standard library's.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::TraitMethod;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, Type};

use crate::SwiftCodegen;
use crate::generics::own_bound;
use crate::runtime::Runtime;
use crate::witnesses::associated::copied;

/// How a method in a vtable takes the value the object was made of.
#[derive(Clone, Copy)]
pub(crate) enum Receiver {
    Shared,
    Mutable,
    /// `self: Box<Self>`: the box, which the call consumes.
    Boxed,
}

/// A method a trait object's vtable holds.
pub(crate) struct ObjectMethod<'ir> {
    pub(crate) method: &'ir TraitMethod,
    /// The name the trait declares it by, which each impl's witness names it by.
    pub(crate) name: String,
    pub(crate) receiver: Receiver,
}

/// A supertrait whose object a trait object holds: one of the crate's, whose struct it is, or
/// `Any`, whose object is the runtime's `DynAny`.
#[derive(Clone, Copy)]
pub(crate) enum Inherited {
    User(SymbolId),
    Any,
}

/// A supertrait whose object a trait object holds.
pub(crate) struct ObjectSupertrait {
    pub(crate) inherited: Inherited,
    pub(crate) witness: String,
}

impl ObjectSupertrait {
    pub(crate) fn trait_id(&self) -> TraitId {
        match self.inherited {
            Inherited::User(symbol) => TraitId::User(symbol),
            Inherited::Any => TraitId::Std(StdTrait::Any),
        }
    }
}

/// A trait of `std::fmt` a trait object's trait has as a supertrait, whose `fmt` the object
/// holds and whose witness it has.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Formatted {
    Display,
    Debug,
}

impl Formatted {
    pub(crate) fn of(trait_id: TraitId) -> Option<Formatted> {
        match trait_id {
            TraitId::Std(StdTrait::Fmt(FmtTrait::Display)) => Some(Formatted::Display),
            TraitId::Std(StdTrait::Fmt(FmtTrait::Debug)) => Some(Formatted::Debug),
            TraitId::Std(_) | TraitId::User(_) => None,
        }
    }

    pub(crate) fn trait_id(self) -> TraitId {
        TraitId::Std(StdTrait::Fmt(match self {
            Formatted::Display => FmtTrait::Display,
            Formatted::Debug => FmtTrait::Debug,
        }))
    }

    /// The name of the object's witness of the trait, which the runtime's types name theirs by.
    pub(crate) fn witness(self) -> &'static str {
        match self {
            Formatted::Display => "Display",
            Formatted::Debug => "Debug",
        }
    }

    /// The protocol its witnesses conform to.
    pub(crate) fn protocol(self) -> Runtime {
        match self {
            Formatted::Display => Runtime::DisplayWitness,
            Formatted::Debug => Runtime::DebugWitness,
        }
    }
}

/// An associated type of a trait, which a trait object of it fixes: its struct is generic at
/// each, by its name.
pub(crate) struct ObjectAssociated {
    pub(crate) id: AssociatedTypeId,
    pub(crate) name: String,
    pub(crate) needs_drop: bool,
}

/// What a trait object of a trait holds.
pub(crate) struct ObjectShape<'ir> {
    pub(crate) symbol: SymbolId,
    pub(crate) associated: Vec<ObjectAssociated>,
    pub(crate) methods: Vec<ObjectMethod<'ir>>,
    pub(crate) supertraits: Vec<ObjectSupertrait>,
    pub(crate) formats: Vec<Formatted>,
    /// Whether the vtable holds every method of the trait, and the trait's protocol asks for no
    /// witness of a bound, so the object has a witness of the trait.
    pub(crate) complete: bool,
}

fn is_self(ty: &Type) -> bool {
    matches!(ty, Type::Parameter(id) if id.is_self)
}

/// `ty` with each associated type of `Self` by the trait `symbol` that `fixed` has a type for
/// replaced by it: what a trait object's vtable takes and gives.
pub(crate) fn fixing(ty: &Type, symbol: SymbolId, fixed: &[(AssociatedTypeId, Type)]) -> Type {
    let each = |parts: &[Type]| -> Vec<Type> {
        parts
            .iter()
            .map(|part| fixing(part, symbol, fixed))
            .collect()
    };
    match ty {
        Type::Projection {
            trait_ref,
            associated,
        } if trait_ref.trait_id == TraitId::User(symbol)
            && is_self(&trait_ref.self_ty)
            && let Some((_, value)) = fixed.iter().find(|(id, _)| id == associated) =>
        {
            value.clone()
        }
        Type::Reference { mutable, pointee } => Type::Reference {
            mutable: *mutable,
            pointee: Box::new(fixing(pointee, symbol, fixed)),
        },
        Type::Tuple(parts) => Type::Tuple(each(parts)),
        Type::Array { element, length } => Type::Array {
            element: Box::new(fixing(element, symbol, fixed)),
            length: length.clone(),
        },
        Type::Slice(element) => Type::Slice(Box::new(fixing(element, symbol, fixed))),
        Type::Adt(adt, parts) => Type::Adt(*adt, each(parts)),
        Type::Std(std_type, parts) => Type::Std(*std_type, each(parts)),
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
        | Type::Host(_) => ty.clone(),
    }
}

/// How a method takes its receiver, where a vtable can hold it.
fn receiver_of(receiver: &Type) -> Option<Receiver> {
    match receiver {
        Type::Reference {
            mutable: false,
            pointee,
        } if is_self(pointee) => Some(Receiver::Shared),
        Type::Reference {
            mutable: true,
            pointee,
        } if is_self(pointee) => Some(Receiver::Mutable),
        Type::Std(StdType::Box, held) if held.first().is_some_and(is_self) => Some(Receiver::Boxed),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::Parameter(_)
        | Type::Projection { .. }
        | Type::Tuple(_)
        | Type::Array { .. }
        | Type::Slice(_)
        | Type::Function { .. }
        | Type::Adt(..)
        | Type::Std(..)
        | Type::TraitObject(_)
        | Type::Host(_) => None,
    }
}

impl<'ir> SwiftCodegen<'ir> {
    /// How a trait object's vtable holds `method` of the trait `symbol`, whose associated types
    /// `opened` stand for: none where Rust leaves it out (generic, or of `Self: Sized`), where it
    /// takes its receiver other than by reference or in a box, or where what it takes or gives
    /// names `Self` other than by those.
    fn object_receiver(
        &self,
        symbol: SymbolId,
        method: &TraitMethod,
        opened: &[(AssociatedTypeId, Type)],
    ) -> Option<Receiver> {
        let generic = method.generics.params.iter().any(|param| !param.id.is_self);
        let handed = method.generics.bounds.iter().any(|bound| {
            (bound.trait_id == TraitId::Std(StdTrait::Sized) && is_self(&bound.self_ty))
                || self.witnessed(bound)
                || self.direct_protocol(bound.trait_id).is_some()
        });
        let (receiver, rest) = method.params.split_first()?;
        let mut mentioned = Vec::new();
        for ty in rest.iter().chain(std::iter::once(&method.output)) {
            fixing(ty, symbol, opened).collect_parameters(&mut mentioned);
        }
        if generic || handed || !mentioned.is_empty() {
            return None;
        }
        receiver_of(receiver)
    }

    /// What a trait object of the trait `symbol` holds, or why it is not translated.
    pub(crate) fn object_shape(&self, symbol: SymbolId) -> Result<ObjectShape<'ir>, &'static str> {
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            return Err("a trait object of a trait the crate does not link");
        };
        if trait_item.host.is_some() {
            return Err("a trait object of a trait that stands for a protocol of Swift's");
        }
        // A trait object names none of its trait's arguments, and no type keeps a constant: the
        // object of a trait generic over constants alone is one type, whichever it is of.
        if trait_item
            .generics
            .params
            .iter()
            .any(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
        {
            return Err("a trait object of a trait generic over types");
        }
        if !trait_item.associated_constants.is_empty() {
            return Err("a trait object of a trait with associated constants");
        }
        let mut associated = Vec::new();
        for declared in &trait_item.associated_types {
            let AssociatedTypeId::User(declared_symbol) = declared.id else {
                return Err(
                    "a trait object of a trait with an associated type of the standard library's",
                );
            };
            let Some(name) = self.symbol_name(declared_symbol) else {
                return Err(
                    "a trait object of a trait whose associated types the symbol table does not name",
                );
            };
            associated.push(ObjectAssociated {
                id: declared.id.clone(),
                name,
                needs_drop: !copied(declared),
            });
        }
        // What a method names of the associated types is the object's: no `Self` is left in it.
        let opened: Vec<(AssociatedTypeId, Type)> = associated
            .iter()
            .map(|declared| (declared.id.clone(), Type::Unit))
            .collect();
        let mut supertraits = Vec::new();
        let mut formats = Vec::new();
        for supertrait in &trait_item.supertraits {
            if !self.witnessed(supertrait) {
                continue;
            }
            if let Some(formatted) = Formatted::of(supertrait.trait_id) {
                formats.push(formatted);
                continue;
            }
            if supertrait.trait_id == TraitId::Std(StdTrait::Any) {
                let Some(index) = trait_item
                    .generics
                    .bounds
                    .iter()
                    .position(|bound| bound == supertrait)
                else {
                    return Err("a trait object whose supertrait is not one of its bounds");
                };
                supertraits.push(ObjectSupertrait {
                    inherited: Inherited::Any,
                    witness: crate::witnesses::associated::bound_member(index),
                });
                continue;
            }
            let TraitId::User(inherited) = supertrait.trait_id else {
                return Err(
                    "a trait object of a trait with a supertrait of the standard library's",
                );
            };
            if !self.object_shape(inherited)?.associated.is_empty() {
                return Err("a trait object of a trait whose supertrait has associated types");
            }
            let Some(index) = trait_item
                .generics
                .bounds
                .iter()
                .position(|bound| bound == supertrait)
            else {
                return Err("a trait object whose supertrait is not one of its bounds");
            };
            supertraits.push(ObjectSupertrait {
                inherited: Inherited::User(inherited),
                witness: crate::witnesses::associated::bound_member(index),
            });
        }
        // The protocol of a trait with bounds but its own has their witnesses, which no object's
        // witness could declare: the object's `Value` is not the impl's.
        let own = own_bound(trait_item);
        let associated_complete = trait_item.associated_types.iter().all(|associated| {
            associated.bounds.iter().all(|bound| {
                !self.witnessed(bound) && self.direct_protocol(bound.trait_id).is_none()
            })
        });
        let mut complete = associated_complete
            && trait_item
                .generics
                .bounds
                .iter()
                .enumerate()
                .all(|(position, bound)| {
                    Some(position) == own
                        || (!self.witnessed(bound)
                            && self.direct_protocol(bound.trait_id).is_none())
                });
        let mut methods = Vec::new();
        for method in &trait_item.methods {
            let Some(receiver) = self.object_receiver(symbol, method, &opened) else {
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
            associated,
            methods,
            supertraits,
            formats,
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
                || !shape.formats.is_empty()
                || shape
                    .supertraits
                    .iter()
                    .any(|supertrait| match supertrait.inherited {
                        Inherited::User(symbol) => self.object_reads(symbol),
                        Inherited::Any => true,
                    })
        })
    }
}
