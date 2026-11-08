//! What a trait object of a trait of the crate's holds: the methods its vtable holds, the
//! objects of its supertraits, and the formatting of those of the standard library's.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::item::TraitMethod;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, TraitObject, Type};

use crate::SwiftCodegen;
use crate::drops::glues::drops_trait_parameter;
use crate::generics::own_bound;
use crate::items::inout::requirement_place;
use crate::runtime::Runtime;
use crate::types::parameter;
use crate::witnesses::associated::copied;

mod inherited;
pub(crate) use inherited::inherited_object;
mod fixed;
pub(crate) use fixed::{fixing, opened_object};

/// How a method in a vtable takes the value the object was made of.
#[derive(Clone, Copy)]
pub(crate) enum Receiver {
    Shared,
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
}

/// A supertrait whose object a trait object holds: one of the crate's, whose struct it is, or
/// `Any`, whose object is the runtime's `DynAny`.
#[derive(Clone, Copy)]
pub(crate) enum Inherited {
    User(SymbolId),
    Any,
    Iterator,
}

/// A supertrait whose object a trait object holds.
pub(crate) struct ObjectSupertrait {
    pub(crate) inherited: Inherited,
    pub(crate) witness: String,
    pub(crate) trait_ref: TraitRef,
}

impl ObjectSupertrait {
    pub(crate) fn trait_id(&self) -> TraitId {
        match self.inherited {
            Inherited::User(symbol) => TraitId::User(symbol),
            Inherited::Any => TraitId::Std(StdTrait::Any),
            Inherited::Iterator => TraitId::Std(StdTrait::Iterator),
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

/// What an associated type of a trait object's protocol stands for: a type parameter of the
/// trait, at its position among them, or an associated type of it.
#[derive(Clone, PartialEq, Eq)]
pub(crate) enum ObjectMember {
    Parameter(usize, GenericParamId),
    Associated(AssociatedTypeId),
}

/// A type parameter or associated type of a trait, which a trait object of it fixes: its protocol
/// has a primary associated type for each, by its name.
pub(crate) struct ObjectAssociated {
    pub(crate) id: ObjectMember,
    pub(crate) name: String,
    pub(crate) needs_drop: bool,
    /// Members reached from the impl witness to name this type.
    pub(crate) witness_path: Vec<String>,
}

impl ObjectAssociated {
    /// The type `object` fixes it at.
    pub(crate) fn fixed<'object>(&self, object: &'object TraitObject) -> Option<&'object Type> {
        match &self.id {
            ObjectMember::Parameter(position, _) => object.arguments.get(*position),
            ObjectMember::Associated(id) => object
                .associated
                .iter()
                .find(|(fixed, _)| fixed == id)
                .map(|(_, ty)| ty),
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
    pub(crate) associated: Vec<ObjectAssociated>,
    pub(crate) methods: Vec<ObjectMethod<'ir>>,
    /// Methods Rust excludes from the vtable because they require `Self: Sized`.
    pub(crate) omitted_methods: Vec<&'ir TraitMethod>,
    pub(crate) supertraits: Vec<ObjectSupertrait>,
    pub(crate) formats: Vec<Formatted>,
    /// Whether the trait's protocol asks for no associated type or bound the object cannot name,
    /// so the object has a witness of the trait. Its omitted methods get unreachable bodies.
    pub(crate) complete: bool,
}

fn is_self(ty: &Type) -> bool {
    matches!(ty, Type::Parameter(id) if id.is_self)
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
        members: &[ObjectAssociated],
        opened: &TraitObject,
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
            fixing(ty, symbol, members, opened).collect_parameters(&mut mentioned);
        }
        if generic || handed || !mentioned.is_empty() {
            return None;
        }
        match receiver_of(receiver)? {
            Receiver::Mutable if requirement_place(method, 0).is_some() => Some(Receiver::Passed),
            kind @ (Receiver::Shared
            | Receiver::Mutable
            | Receiver::Passed
            | Receiver::Boxed
            | Receiver::Counted) => Some(kind),
        }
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
            });
        }
        // What a method names of the associated types is the object's: no `Self` is left in it.
        let opened = opened_object(symbol, &associated, |_, _| Type::Unit);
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
                    return Err(Internal(
                        "rydshift: a supertrait of a trait object's trait that is not one of its bounds",
                    ));
                };
                supertraits.push(ObjectSupertrait {
                    inherited: Inherited::Any,
                    witness: crate::witnesses::associated::bound_member(index),
                    trait_ref: supertrait.clone(),
                });
                continue;
            }
            if supertrait.trait_id == TraitId::Std(StdTrait::Iterator) {
                let Some(index) = trait_item
                    .generics
                    .bounds
                    .iter()
                    .position(|bound| bound == supertrait)
                else {
                    return Err(Internal(
                        "rydshift: an iterator supertrait that is not one of the trait's bounds",
                    ));
                };
                let id = AssociatedTypeId::Std(rydshift_ir::types::StdAssociatedType::Item);
                if !associated
                    .iter()
                    .any(|member| member.id == ObjectMember::Associated(id.clone()))
                {
                    let mut name = "Item".to_owned();
                    while associated.iter().any(|member| member.name == name) {
                        name.insert_str(0, "Iterator");
                    }
                    associated.push(ObjectAssociated {
                        id: ObjectMember::Associated(id),
                        name,
                        needs_drop: true,
                        witness_path: vec![
                            crate::witnesses::associated::bound_member(index),
                            "Item".to_owned(),
                        ],
                    });
                }
                supertraits.push(ObjectSupertrait {
                    inherited: Inherited::Iterator,
                    witness: crate::witnesses::associated::bound_member(index),
                    trait_ref: supertrait.clone(),
                });
                continue;
            }
            let TraitId::User(inherited) = supertrait.trait_id else {
                return Err(Unsupported(
                    "a trait object of a trait with a supertrait of the standard library's",
                ));
            };
            let inherited_shape = self.object_shape(inherited)?;
            for formatted in inherited_shape.formats {
                if !formats.contains(&formatted) {
                    formats.push(formatted);
                }
            }
            let Some(index) = trait_item
                .generics
                .bounds
                .iter()
                .position(|bound| bound == supertrait)
            else {
                return Err(Internal(
                    "rydshift: a supertrait of a trait object's trait that is not one of its bounds",
                ));
            };
            supertraits.push(ObjectSupertrait {
                inherited: Inherited::User(inherited),
                witness: crate::witnesses::associated::bound_member(index),
                trait_ref: supertrait.clone(),
            });
        }
        // The protocol of a trait with bounds but its own has their witnesses, which no object's
        // witness could declare: the object's `Value` is not the impl's.
        let own = own_bound(trait_item);
        let associated_complete = !trait_item
            .associated_types
            .iter()
            .any(|associated| associated.requires_sized_self)
            && trait_item.associated_types.iter().all(|associated| {
                associated.bounds.iter().all(|bound| {
                    !self.witnessed(bound) && self.direct_protocol(bound.trait_id).is_none()
                })
            });
        let complete = associated_complete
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
        let mut omitted_methods = Vec::new();
        for method in &trait_item.methods {
            let Some(receiver) = self.object_receiver(symbol, method, &associated, &opened) else {
                omitted_methods.push(method);
                continue;
            };
            let Some(name) = self.symbol_name(method.symbol) else {
                return Err(Internal(
                    "rydshift: a method of a trait object's trait the symbol table does not name",
                ));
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
            omitted_methods,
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
            Err(ShapeRefusal::Unsupported(reason)) => self.unsupported(span, reason),
            Err(ShapeRefusal::Internal(message)) => {
                self.error_at(span, message);
                None
            }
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
                        Inherited::Any | Inherited::Iterator => true,
                    })
        })
    }
}
