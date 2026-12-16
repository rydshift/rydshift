//! The trait objects of the crate's traits a view's forwarder crosses: each a requirement takes or
//! gives, or a method of one of those takes or gives in turn, which crosses between the impl's
//! form and generic code's as the module's crossed conformer of its trait
//! (`items/objects/declaration/crossed.rs`), made inside the forwarder of the original and of a
//! closure crossing each value a requirement of it takes or gives, each crossed as the forwarder
//! crosses it. The methods vacant in the object's vtable pick the conformer, and the witnesses
//! of the bounds of their own of the others, toward either side, are generics of the forwarder
//! the code handing the view writes (`generics/handed/iterated/objects.rs`), as are those of the
//! forwarder of each supertrait of the crate's, which the forwarder hands it.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{ObjectBinding, TraitObject, Type};

use std::cell::RefCell;

use super::super::nested::{Leaves, Toward, crossing, impl_type};
use super::crossable::in_forwarder;
use crate::SwiftCodegen;
use crate::items::objects::{
    Bounded, CrossedObject, CrossingWay, Inherited, ORIGINAL, fixing, original_name,
};
use crate::swift::{Argument, Cast, Expression, Generic, Requirement, Type as SwiftType};

/// How many objects a forwarder crosses at most: an object whose methods name an object of a
/// larger type of it reaches no end.
const OBJECTS: usize = 64;

/// A trait object a view's forwarder crosses.
pub(crate) struct ForwardedObject {
    /// The object as generic code writes it, the existential of its trait's object protocol.
    pub(super) existential: SwiftType,
    pub(super) crossing: CrossedObject,
    /// The forwarder's generics that stand for the conformer's slots, toward the impl and
    /// toward generic code.
    pub(super) slots: [Vec<SwiftType>; 2],
}

/// What the code that hands a view instantiates a forwarder at for each object
/// `forwarded_objects` names: the methods vacant in its vtable, and the witness of each slot of
/// its conformer toward the impl and toward generic code.
#[derive(Clone, Default)]
pub(crate) struct ObjectInstance {
    pub(crate) vacant: Vec<SymbolId>,
    pub(crate) slots: [Vec<SwiftType>; 2],
}

/// The position among a forwarded object's slots of those toward `toward`.
fn side(toward: Toward) -> usize {
    match toward {
        Toward::Impl => 0,
        Toward::Generic => 1,
    }
}

/// The forwarder's generic that stands for the `index`th slot toward `toward` of the `object`th
/// object it crosses.
fn slot_name(object: usize, toward: Toward, index: usize) -> String {
    let toward = match toward {
        Toward::Impl => "Impl",
        Toward::Generic => "Generic",
    };
    format!("Slot{object}_{toward}_{index}")
}

/// The types of the existential `ty`'s protocol, as generic code writes them.
fn existential_arguments(ty: &SwiftType) -> &[SwiftType] {
    match ty {
        SwiftType::Existential(inner) => match inner.as_ref() {
            SwiftType::Named { arguments, .. } => arguments,
            SwiftType::Member { .. }
            | SwiftType::Tuple(_)
            | SwiftType::Opaque(_)
            | SwiftType::Metatype(_)
            | SwiftType::Existential(_)
            | SwiftType::Function { .. }
            | SwiftType::Conforming
            | SwiftType::Any => &[],
        },
        SwiftType::Named { .. }
        | SwiftType::Member { .. }
        | SwiftType::Tuple(_)
        | SwiftType::Opaque(_)
        | SwiftType::Metatype(_)
        | SwiftType::Function { .. }
        | SwiftType::Conforming
        | SwiftType::Any => &[],
    }
}

/// Whether `object` names a parameter of the trait whose terms it is of, `Self` among them, which
/// alone a forwarder may hold otherwise than the impl.
fn names_parameter(object: &TraitObject) -> bool {
    object
        .types()
        .chain(object.associated.iter().flat_map(ObjectBinding::types))
        .any(|ty| {
            let named = RefCell::new(false);
            ty.replaced(&|part| {
                if matches!(part, Type::Parameter(_)) {
                    named.replace(true);
                }
                None
            });
            named.into_inner()
        })
}

/// `ty`, of a conformer's generics, with each of `names` the type it pairs with it, a member of
/// one, `Witness.Value`, a member of that type.
pub(super) fn instantiated(ty: &SwiftType, names: &[(String, SwiftType)]) -> SwiftType {
    in_forwarder(ty, &|name: &str| {
        names
            .iter()
            .find(|(known, _)| known == name)
            .map(|(_, to)| to.clone())
    })
}

/// What each of the conformer's generics is, toward a side, as `reached` and `originals` say of
/// its members, and each of its slot generics `slots`.
fn conformer_names(
    crossing: &CrossedObject,
    (reached, originals): (&[SwiftType], &[SwiftType]),
    slots: &[SwiftType],
) -> Vec<(String, SwiftType)> {
    let mut names: Vec<(String, SwiftType)> = Vec::new();
    for ((member, reached), original) in crossing.member_names.iter().zip(reached).zip(originals) {
        names.push((member.clone(), reached.clone()));
        names.push((original_name(member), original.clone()));
    }
    for (generic, slot) in crossing.slot_generics.iter().zip(slots) {
        names.push((generic.name.clone(), slot.clone()));
    }
    names
}

impl SwiftCodegen<'_> {
    /// Whether a method of the trait `trait_id`, or of one of its supertraits of the crate's, has
    /// bounds of its own, so that its objects' vtables may leave it vacant and a crossed conformer
    /// of them is handed the witnesses of those bounds.
    pub(crate) fn object_bounded(&self, trait_id: TraitId) -> bool {
        let TraitId::User(symbol) = trait_id else {
            return false;
        };
        let Ok(shape) = self.object_shape(symbol) else {
            return false;
        };
        shape.methods.iter().any(|method| method.bounded)
            || shape
                .supertraits
                .iter()
                .any(|supertrait| match supertrait.inherited {
                    Inherited::User(inherited) | Inherited::Viewed(inherited) => {
                        self.object_bounded(TraitId::User(inherited))
                    }
                    Inherited::Any
                    | Inherited::Iterator
                    | Inherited::Error
                    | Inherited::Standard(_)
                    | Inherited::Held => false,
                })
    }

    /// The trait objects of the crate's traits a view's forwarder of `trait_item` crosses, of
    /// its terms: each one a requirement takes or gives, then each a method of one takes or gives,
    /// each once.
    pub(crate) fn forwarded_objects(&self, trait_item: &Trait) -> Vec<TraitObject> {
        let mut found: Vec<TraitObject> = Vec::new();
        let mut pending: Vec<Type> = trait_item
            .methods
            .iter()
            .flat_map(|method| method.params.iter().chain([&method.output]))
            .cloned()
            .collect();
        pending.reverse();
        while let Some(ty) = pending.pop() {
            let objects = RefCell::new(Vec::new());
            ty.replaced(&|part| {
                if let Type::TraitObject(object) = part
                    && matches!(object.trait_id, TraitId::User(_))
                {
                    objects.borrow_mut().push((**object).clone());
                }
                None
            });
            for object in objects.into_inner() {
                if found.contains(&object) || found.len() >= OBJECTS || !names_parameter(&object) {
                    continue;
                }
                let TraitId::User(symbol) = object.trait_id else {
                    continue;
                };
                if let Ok(shape) = self.object_shape(symbol) {
                    for method in &shape.methods {
                        for taken in method.method.params.iter().chain([&method.method.output]) {
                            pending.push(fixing(taken, &shape, &object));
                        }
                    }
                }
                found.push(object);
            }
        }
        found
    }

    /// The objects the forwarder of views of `trait_item` crosses, each by the conformer of the
    /// methods `vacant` says are vacant in its vtable, with the forwarder's generics standing for
    /// their slots and what ties those to the types the conformer is made at, of the forwarder's
    /// types as `of_forwarder` writes them, and those generics as what each object is crossed
    /// by. `leaves` are what the forwarder crosses.
    pub(super) fn forwarder_objects(
        &self,
        trait_item: &Trait,
        vacant: &[Vec<SymbolId>],
        leaves: &dyn Leaves,
        of_forwarder: &dyn Fn(&SwiftType) -> SwiftType,
        place: SpanId,
    ) -> Option<ForwardedObjects> {
        let mut objects = Vec::new();
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        let mut instances = Vec::new();
        for (index, object) in self.forwarded_objects(trait_item).into_iter().enumerate() {
            let TraitId::User(symbol) = object.trait_id else {
                continue;
            };
            let existential =
                self.swift_type(&Type::TraitObject(Box::new(object.clone())), Some(place))?;
            let vacant = vacant.get(index).cloned().unwrap_or_default();
            let crossing = self.crossed_object(symbol, Bounded::Slotted(vacant.clone()), place)?;
            let generic_side: Vec<SwiftType> = existential_arguments(&existential)
                .iter()
                .map(of_forwarder)
                .collect();
            let impl_side: Vec<SwiftType> = existential_arguments(&existential)
                .iter()
                .map(|argument| of_forwarder(&impl_type(argument, leaves)))
                .collect();
            let mut slots: [Vec<SwiftType>; 2] = [Vec::new(), Vec::new()];
            for toward in [Toward::Impl, Toward::Generic] {
                let named: Vec<SwiftType> = (0..crossing.slot_generics.len())
                    .map(|slot| SwiftType::named(&slot_name(index, toward, slot), &[]))
                    .collect();
                let sides = match toward {
                    Toward::Impl => (impl_side.as_slice(), generic_side.as_slice()),
                    Toward::Generic => (generic_side.as_slice(), impl_side.as_slice()),
                };
                let names = conformer_names(&crossing, sides, &named);
                for (slot, generic) in crossing.slot_generics.iter().enumerate() {
                    generics.push(Generic {
                        name: slot_name(index, toward, slot),
                        conforms: generic
                            .conforms
                            .as_ref()
                            .map(|conforms| instantiated(conforms, &names)),
                    });
                }
                requirements.extend(crossing.slot_requirements.iter().map(|requirement| {
                    Requirement {
                        left: instantiated(&requirement.left, &names),
                        relation: requirement.relation,
                        right: instantiated(&requirement.right, &names),
                    }
                }));
                if let Some(held) = slots.get_mut(side(toward)) {
                    *held = named;
                }
            }
            instances.push(ObjectInstance {
                vacant,
                slots: slots.clone(),
            });
            objects.push(ForwardedObject {
                existential,
                crossing,
                slots,
            });
        }
        Some((objects, generics, requirements, instances))
    }
}

/// The objects a forwarder crosses, its generics standing for their conformers' slots, what ties
/// those to its types, and those generics as what each object is crossed by.
pub(super) type ForwardedObjects = (
    Vec<ForwardedObject>,
    Vec<Generic>,
    Vec<Requirement>,
    Vec<ObjectInstance>,
);

/// `value`, an object of `ty`, the existential of a trait's object protocol as generic code writes
/// it, crossed `toward` a side as the conformer `objects` hold of it, each value a requirement of
/// it takes or gives crossed as `leaves` cross it. None where the forwarder crosses no such
/// object.
pub(super) fn crossed_object(
    value: Expression,
    ty: &SwiftType,
    (objects, leaves): (&[ForwardedObject], &dyn Leaves),
    toward: Toward,
) -> Option<Expression> {
    let object = objects.iter().find(|object| object.existential == *ty)?;
    let SwiftType::Existential(inner) = ty else {
        return None;
    };
    let SwiftType::Named { path, arguments } = inner.as_ref() else {
        return None;
    };
    let impl_side: Vec<SwiftType> = arguments
        .iter()
        .map(|argument| impl_type(argument, leaves))
        .collect();
    let (reached, originals) = match toward {
        Toward::Impl => (impl_side, arguments.clone()),
        Toward::Generic => (arguments.clone(), impl_side),
    };
    let mut handed = vec![Argument {
        label: Some(ORIGINAL.to_owned()),
        value,
    }];
    // Each closure crosses a value of a member's type as generic code writes it.
    let members: Vec<(String, SwiftType)> = object
        .crossing
        .member_names
        .iter()
        .cloned()
        .zip(arguments.iter().cloned())
        .collect();
    for each in &object.crossing.crossings {
        let written = instantiated(&each.side, &members);
        let way = match each.way {
            CrossingWay::Taken | CrossingWay::PlacedIn => toward.back(),
            CrossingWay::Given | CrossingWay::PlacedBack => toward,
        };
        handed.push(Argument {
            label: Some(each.label.clone()),
            value: crossing(&written, leaves, way)?,
        });
    }
    let mut made_at = reached.clone();
    made_at.extend(originals);
    made_at.extend(object.slots.get(side(toward)).cloned().unwrap_or_default());
    let made = Expression::TypeName(SwiftType::Named {
        path: object.crossing.path.clone(),
        arguments: made_at,
    })
    .call_with(handed);
    Some(Expression::Cast {
        value: Box::new(made),
        ty: SwiftType::Existential(Box::new(SwiftType::Named {
            path: path.clone(),
            arguments: reached,
        })),
        cast: Cast::Up,
    })
}
