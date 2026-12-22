//! What a trait object of a trait of the crate's holds: the methods its vtable holds, the
//! objects of its supertraits, and the formatting of those of the standard library's.

use rydshift_ir::call::TraitId;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::generics::{
    GenericArgument, GenericParam, GenericParamId, GenericParamKind, ProjectionEquality, TraitRef,
};
use rydshift_ir::item::TraitMethod;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::{AssociatedTypeId, TraitObject, Type};

use super::callables::ObjectCallable;
use super::standard_kinds::Standard;
use crate::SwiftCodegen;
use crate::drops::glues::drops_trait_parameter;
use crate::generics::own_bound;
use crate::items::inout::requirement_place;
use crate::runtime::Runtime;
use crate::types::parameter;
use crate::witnesses::associated::copied;

mod inherited;
pub(crate) use inherited::inherited_object;
mod bound_items;
pub(crate) use bound_items::{BoundItem, ItemNamed};
mod bounds;
mod fixed;
mod parameter_bounds;
pub(crate) use parameter_bounds::ParameterBound;
mod reached;
mod std_members;
mod supertraits;
pub(crate) use fixed::{fixing, opened_object};
pub(crate) use supertraits::declaring;

/// How a method in a vtable takes the value the object was made of.
#[derive(Clone, Copy)]
pub(crate) enum Receiver {
    Shared,
    /// `&self` whose place the method keeps, as the crate reads its address: a `MutRef` of the
    /// value, at where the object's value lies.
    Kept,
    /// `&mut self` the method keeps beyond the call: a `MutRef` of the value.
    Mutable,
    /// `&mut self` whose borrow ends with the call: the value's place, `inout`.
    Passed,
    /// `self: Box<Self>`: the box, which the call consumes.
    Boxed,
    /// `self: Rc<Self>` or `self: Arc<Self>`: the `Rc` of the object, which the call consumes,
    /// and of which the method is handed one of the value it was made of.
    Counted,
}

/// A method a trait object's vtable holds.
pub(crate) struct ObjectMethod<'ir> {
    pub(crate) method: &'ir TraitMethod,
    /// The name the trait declares it by, which each impl's witness names it by.
    pub(crate) name: String,
    pub(crate) receiver: Receiver,
    /// Whether the method declares bounds of its own, on the trait's parameters, whose witnesses
    /// it is handed as the trait's requirement is (`declaration/bounded.rs`).
    pub(crate) bounded: bool,
}

/// A supertrait whose object a trait object holds: one of the crate's, whose struct it is,
/// `Any`, whose object is the runtime's `DynAny`, `Iterator`, whose is the runtime's `Iter`, or
/// `Error`, whose is the runtime's `DynError`.
#[derive(Clone, Copy)]
pub(crate) enum Inherited {
    User(SymbolId),
    /// One of the crate's whose protocol, or one it refines, is refined already at other
    /// arguments, as `Conv<String>` beside `Conv<u8>`: Swift refines a protocol once, so the
    /// object gives its object instead, over the same value (`declaration/viewed_user.rs`).
    Viewed(SymbolId),
    Any,
    Iterator,
    Error,
    /// Another of the standard library's, whose runtime object the object makes of the value it
    /// was made of (`viewed.rs`).
    Standard(Standard),
    /// One of the standard library's whose methods take the value by value, which Rust never
    /// calls on an unsized one: an operator, `Termination`, `IntoIterator` or `SliceIndex`. Its
    /// impl is the runtime's, never called, and its object only holds the value (`holding.rs`).
    Held,
}

/// A supertrait whose object a trait object holds.
pub(crate) struct ObjectSupertrait {
    pub(crate) inherited: Inherited,
    pub(crate) witness: String,
    pub(crate) trait_ref: TraitRef,
    /// The step to it from the object's trait.
    pub(crate) step: SupertraitStep,
}

impl ObjectSupertrait {
    pub(crate) fn trait_id(&self) -> TraitId {
        self.trait_ref.trait_id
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

/// What an associated type of a trait object's protocol stands for: a type parameter of the
/// trait, at its position among them, an associated type of it, or an associated type of a bound
/// it declares on one of those, which a method of its vtable names (`shape/bound_items.rs`).
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum ObjectMember {
    Parameter(usize, GenericParamId),
    Associated(AssociatedTypeId),
    BoundItem(BoundItem),
}

/// A type parameter or associated type of a trait, which a trait object of it fixes: its protocol
/// has a primary associated type for each, by its name.
pub(crate) struct ObjectAssociated {
    pub(crate) id: ObjectMember,
    pub(crate) name: String,
    pub(crate) needs_drop: bool,
    /// Members reached from the impl witness to name this type.
    pub(crate) witness_path: Vec<String>,
    /// What the trait itself binds it to, of its other types: the item of an `Iterator`
    /// supertrait the trait binds, which an object's witness is not generic at.
    pub(crate) bound: Option<Type>,
    /// The supertrait that declares an associated type of one, at its arguments in the trait's
    /// terms; none of the trait's own types and of its parameters.
    pub(crate) declaring: Option<TraitRef>,
}

impl ObjectAssociated {
    /// The type `object` fixes it at.
    pub(crate) fn fixed(&self, object: &TraitObject) -> Option<Type> {
        match &self.id {
            ObjectMember::Parameter(position, _) => object.types().nth(*position).cloned(),
            ObjectMember::Associated(id) => object.fixed_named(id).cloned(),
            ObjectMember::BoundItem(item) => Some(item.fixed(&self.name, object)),
        }
    }
}

/// Why a trait object of a trait is not translated: what the back end does not translate, or
/// what an earlier step guarantees never reaches it.
#[derive(Clone, Copy)]
pub(crate) enum ShapeRefusal {
    Unsupported(&'static str),
    Internal(&'static str),
}

/// What a trait object of a trait holds.
pub(crate) struct ObjectShape<'ir> {
    pub(crate) symbol: SymbolId,
    /// The trait's own parameters after `Self`, as arguments, which an object opened at its
    /// members names its constants by.
    pub(crate) parameters: Vec<GenericArgument>,
    pub(crate) associated: Vec<ObjectAssociated>,
    /// What the trait and its supertraits bind each associated type of `Self` to, by the
    /// supertrait whose it is.
    pub(crate) bound: Vec<ProjectionEquality>,
    pub(crate) methods: Vec<ObjectMethod<'ir>>,
    /// Methods Rust excludes from the vtable because they require `Self: Sized`.
    pub(crate) omitted_methods: Vec<&'ir TraitMethod>,
    pub(crate) supertraits: Vec<ObjectSupertrait>,
    /// Each supertrait of the crate's whose protocol the object's refines, directly or through
    /// another, at the trait's own parameters.
    pub(crate) refined: Vec<TraitRef>,
    pub(crate) formats: Vec<Formatted>,
    /// Whether `Error` is a supertrait of the trait, directly or through one of the crate's: the
    /// object gives its source, and has a witness of it.
    pub(crate) errors: bool,
    /// Whether the trait's protocol asks for no associated type or bound the object cannot name,
    /// so the object has a witness of the trait. Its omitted methods get unreachable bodies.
    pub(crate) complete: bool,
    /// The supertraits of the function traits, whose function the object holds.
    pub(crate) callables: Vec<ObjectCallable>,
}

fn is_self(ty: &Type) -> bool {
    matches!(ty, Type::Parameter(id) if id.is_self)
}

/// The formatting trait `bound` is of `Self`, where the vtable holds it among `formats`.
pub(super) fn formatted_bound(bound: &TraitRef, formats: &[Formatted]) -> Option<Formatted> {
    let formatted = Formatted::of(bound.trait_id)?;
    (is_self(&bound.self_ty) && formats.contains(&formatted)).then_some(formatted)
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
        Type::Std(StdType::Rc, held) if held.first().is_some_and(is_self) => {
            Some(Receiver::Counted)
        }
        // A pin is what it pins, which Swift never moves.
        Type::Std(StdType::Pin, held) => held.first().and_then(receiver_of),
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::Reference { .. }
        | Type::RawPointer { .. }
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
    /// How a trait object's vtable holds `method` of its trait, whose associated types
    /// `opened` stand for, and whether it declares bounds of its own on the trait's parameters:
    /// none where Rust leaves it out (generic, or bound on `Self`, as by `Self: Sized`), where it
    /// takes its receiver other than by reference or in a box, or where what it takes or gives
    /// names `Self` other than by those.
    fn object_receiver(
        &self,
        method: &TraitMethod,
        shape: &ObjectShape<'_>,
        opened: &TraitObject,
    ) -> Option<(Receiver, bool)> {
        let generic = method.generics.params.iter().any(|param| !param.id.is_self);
        let handed: Vec<&TraitRef> = method
            .generics
            .bounds
            .iter()
            .filter(|bound| {
                (bound.trait_id == TraitId::Std(StdTrait::Sized) && is_self(&bound.self_ty))
                    || self.witnessed(bound)
            })
            .collect();
        let of_self = handed.iter().any(|bound| {
            let mut named = Vec::new();
            bound.self_ty.collect_parameters(&mut named);
            for argument in bound.types() {
                argument.collect_parameters(&mut named);
            }
            named.iter().any(|parameter| parameter.is_self)
        });
        let (receiver, rest) = method.params.split_first()?;
        let mut mentioned = Vec::new();
        for ty in rest.iter().chain(std::iter::once(&method.output)) {
            fixing(ty, shape, opened).collect_parameters(&mut mentioned);
        }
        if generic || of_self || !mentioned.is_empty() {
            return None;
        }
        let kind = match receiver_of(receiver)? {
            Receiver::Mutable if requirement_place(method, 0).is_some() => Receiver::Passed,
            Receiver::Shared if self.kept_receiver(method) => Receiver::Kept,
            kind @ (Receiver::Shared
            | Receiver::Kept
            | Receiver::Mutable
            | Receiver::Passed
            | Receiver::Boxed
            | Receiver::Counted) => kind,
        };
        Some((kind, !handed.is_empty()))
    }

    /// What a trait object of the trait `symbol` holds, or why it is not translated.
    pub(crate) fn object_shape(&self, symbol: SymbolId) -> Result<ObjectShape<'ir>, ShapeRefusal> {
        use ShapeRefusal::{Internal, Unsupported};
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            return Err(Unsupported(
                "a trait object of a trait the crate does not link",
            ));
        };
        if trait_item.host.is_some() {
            return Err(Unsupported(
                "a trait object of a trait that stands for a protocol of Swift's",
            ));
        }
        // rustc rejects an object of a trait with an associated constant (E0038).
        if !trait_item.associated_constants.is_empty() {
            return Err(Internal(
                "rydshift: a trait object of a trait with associated constants, which rustc rejects",
            ));
        }
        // rustc rejects an object of a trait with an associated type generic over parameters of
        // its own that it does not set aside for `Self: Sized` (E0038).
        if trait_item
            .associated_types
            .iter()
            .any(|declared| declared.has_own_generics && !declared.requires_sized_self)
        {
            return Err(Internal(
                "rydshift: a trait object of a trait with a generic associated type, which rustc rejects",
            ));
        }
        // rustc rejects an object of a trait with a supertrait that names `Self` beside it, as
        // `Eq`'s `PartialEq<Self>` does (E0038).
        if trait_item.generics.bounds.iter().any(|bound| {
            is_self(&bound.self_ty)
                && bound.types().any(|argument| {
                    let mut named = Vec::new();
                    argument.collect_parameters(&mut named);
                    named.iter().any(|parameter| parameter.is_self)
                })
        }) {
            return Err(Internal(
                "rydshift: a trait object of a trait whose supertrait names `Self`, which rustc rejects",
            ));
        }
        // Each type parameter is fixed by the object as an associated type is; no type keeps a
        // constant, so the object of a trait generic over constants is one type, whichever it is
        // of.
        let renamed = self.trait_parameter_renames(trait_item);
        let mut associated = Vec::new();
        for (position, param) in trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
            .enumerate()
        {
            let name = renamed
                .iter()
                .find(|(id, _)| *id == param.id)
                .map_or_else(|| parameter(&param.id), |(_, name)| name.clone());
            associated.push(ObjectAssociated {
                id: ObjectMember::Parameter(position, param.id.clone()),
                witness_path: vec![name.clone()],
                name,
                needs_drop: drops_trait_parameter(trait_item, &param.id),
                bound: None,
                declaring: None,
            });
        }
        for declared in trait_item
            .associated_types
            .iter()
            .filter(|declared| !declared.requires_sized_self)
        {
            let AssociatedTypeId::User(declared_symbol) = declared.id else {
                return Err(Internal(
                    "rydshift: a trait of the crate declares an associated type of the standard library's",
                ));
            };
            // The name the trait's protocol gives it, which the object's witness declares.
            let Some(name) = self.associated_name(&AssociatedTypeId::User(declared_symbol)) else {
                return Err(Internal(
                    "rydshift: an associated type of a trait object's trait the symbol table does not name",
                ));
            };
            associated.push(ObjectAssociated {
                id: ObjectMember::Associated(declared.id.clone()),
                witness_path: vec![name.clone()],
                name,
                needs_drop: !copied(declared),
                bound: None,
                declaring: None,
            });
        }
        let parameters: Vec<GenericArgument> = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self)
            .map(GenericParam::argument)
            .collect();
        let supertraits::HeldSupertraits {
            supertraits,
            refined,
            witnessed: witnessed_supertraits,
            callables,
            formats,
            errors,
            bound,
        } = self.held_supertraits(trait_item, &mut associated)?;
        // What a method names of the associated types, its supertraits' among them, is the
        // object's: no `Self` is left in it.
        let opened = opened_object(symbol, &associated, &parameters, |_, _| Type::Unit);
        // The protocol of a trait with bounds but its own has their witnesses, which no object's
        // witness could declare: the object's `Value` is not the impl's. The witnesses of the
        // bounds of its associated types are what the witness is generic at
        // (`object_associated_bounds`), but one set aside for `Self: Sized` the object has none
        // of.
        let own = own_bound(trait_item);
        let associated_complete = !trait_item
            .associated_types
            .iter()
            .any(|associated| associated.requires_sized_self);
        // A formatting supertrait the vtable holds is the object's own witness of it, and a
        // complete supertrait of the crate's the object's witness of that, which the object's
        // witness names as its bound.
        let complete = associated_complete
            && trait_item
                .generics
                .bounds
                .iter()
                .enumerate()
                .all(|(position, bound)| {
                    Some(position) == own
                        || formatted_bound(bound, &formats).is_some()
                        || witnessed_supertraits.contains(bound)
                        || (errors
                            && bound.trait_id == TraitId::Std(StdTrait::Error)
                            && is_self(&bound.self_ty))
                        || supertraits.iter().any(|supertrait| {
                            matches!(
                                supertrait.inherited,
                                Inherited::Iterator | Inherited::Standard(_) | Inherited::Held
                            ) && supertrait.trait_ref == *bound
                        })
                        || !self.witnessed(bound)
                        // One of other than `Self` the vtable proof carries the impl of.
                        || !is_self(&bound.self_ty)
                });
        let mut shape = ObjectShape {
            symbol,
            parameters,
            associated,
            bound,
            methods: Vec::new(),
            omitted_methods: Vec::new(),
            supertraits,
            refined,
            formats,
            errors,
            complete,
            callables,
        };
        for method in &trait_item.methods {
            let Some((receiver, bounded)) = self.object_receiver(method, &shape, &opened) else {
                shape.omitted_methods.push(method);
                continue;
            };
            let Some(name) = self.symbol_name(method.symbol) else {
                return Err(Internal(
                    "rydshift: a method of a trait object's trait the symbol table does not name",
                ));
            };
            shape.methods.push(ObjectMethod {
                method,
                name,
                receiver,
                bounded,
            });
        }
        let items = self.bound_items(&shape).ok_or(Internal(
            "rydshift: an associated type of a bound a trait object's method names, without its bound",
        ))?;
        shape.associated.extend(items);
        Ok(shape)
    }
}
