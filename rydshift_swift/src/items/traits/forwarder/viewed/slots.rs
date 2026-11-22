//! What a view's forwarder is instantiated at for the objects it crosses and those the forwarder
//! of each of its supertraits of the crate's crosses: the methods vacant in their vtables and the
//! witnesses of their slots, and the forwarder's generics standing for those, each supertrait's
//! prefixed by its place, which the forwarder hands that supertrait's forwarder.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::IMPL;
use super::super::members::impl_member;
use super::crossable::in_forwarder;
use super::members::ViewLeaves;
use super::objects::{ForwardedObject, ObjectInstance, instantiated};
use super::{HELD_ITEM, caller_name, seen_name};
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::handed::iterated::Seen;
use crate::generics::own_bound;
use crate::runtime::Runtime;
use crate::swift::{Generic, Requirement, Type as SwiftType};
use crate::witnesses::associated::bound_member;

/// The methods vacant in the vtable of each object a forwarder crosses, in the order
/// `forwarded_objects` names them, and of each object the forwarder of each of its supertraits
/// `forwarded_supertraits` names crosses.
#[derive(Clone, Default, PartialEq, Eq)]
pub(crate) struct Vacancies {
    pub(crate) own: Vec<Vec<SymbolId>>,
    pub(crate) supertraits: Vec<Vacancies>,
}

/// What a forwarder is instantiated at for the objects it crosses, and the forwarder of each of
/// its supertraits `forwarded_supertraits` names for those it crosses.
#[derive(Clone, Default)]
pub(crate) struct ForwardedInstances {
    pub(crate) own: Vec<ObjectInstance>,
    pub(crate) supertraits: Vec<ForwardedInstances>,
}

impl ForwardedInstances {
    /// The methods vacant in the vtables of the objects it is of.
    pub(crate) fn vacancies(&self) -> Vacancies {
        Vacancies {
            own: self
                .own
                .iter()
                .map(|instance| instance.vacant.clone())
                .collect(),
            supertraits: self
                .supertraits
                .iter()
                .map(ForwardedInstances::vacancies)
                .collect(),
        }
    }

    /// The witness of each slot, in the order a forwarder is generic at them: each object's toward
    /// the impl, then toward generic code, then each supertrait's.
    pub(crate) fn slots(&self) -> Vec<SwiftType> {
        let mut slots: Vec<SwiftType> = self
            .own
            .iter()
            .flat_map(|instance| instance.slots.iter().flatten().cloned())
            .collect();
        for supertrait in &self.supertraits {
            slots.extend(supertrait.slots());
        }
        slots
    }

    /// Itself, each slot as `rename` writes it.
    fn renamed(&self, rename: &dyn Fn(&SwiftType) -> SwiftType) -> ForwardedInstances {
        ForwardedInstances {
            own: self
                .own
                .iter()
                .map(|instance| ObjectInstance {
                    vacant: instance.vacant.clone(),
                    slots: instance
                        .slots
                        .clone()
                        .map(|slots| slots.iter().map(rename).collect()),
                })
                .collect(),
            supertraits: self
                .supertraits
                .iter()
                .map(|supertrait| supertrait.renamed(rename))
                .collect(),
        }
    }
}

/// The objects a forwarder crosses, its generics standing for the slots of their conformers and
/// of the forwarders of its supertraits, what ties those to its types, and what it hands each of
/// those forwarders, the slots it is generic at standing for the witnesses.
pub(super) struct ForwarderSlots {
    pub(super) objects: Vec<ForwardedObject>,
    pub(super) generics: Vec<Generic>,
    pub(super) requirements: Vec<Requirement>,
    pub(super) template: ForwardedInstances,
}

impl SwiftCodegen<'_> {
    /// Each bound of `trait_item` on `Self` by a trait of the crate's, a supertrait whose
    /// forwarder of views the trait's is handed, with its position among the trait's bounds.
    pub(crate) fn forwarded_supertraits<'trait_item>(
        &self,
        trait_item: &'trait_item Trait,
    ) -> Vec<(usize, &'trait_item TraitRef)> {
        let own = own_bound(trait_item);
        trait_item
            .generics
            .bounds
            .iter()
            .enumerate()
            .filter(|(position, bound)| {
                Some(*position) != own
                    && matches!(&bound.self_ty, Type::Parameter(param) if param.is_self)
                    && matches!(bound.trait_id, TraitId::User(_))
            })
            .collect()
    }

    /// Whether the forwarder of views of `trait_item`, or of one of its supertraits, crosses an
    /// object whose methods have bounds of their own.
    pub(crate) fn forwarder_bounded(&self, trait_item: &Trait) -> bool {
        self.forwarded_objects(trait_item)
            .iter()
            .any(|object| self.object_bounded(object.trait_id))
            || self
                .forwarded_supertraits(trait_item)
                .iter()
                .any(|(_, bound)| match bound.trait_id {
                    TraitId::User(symbol) => self
                        .context
                        .index
                        .trait_item(symbol)
                        .is_some_and(|supertrait| self.forwarder_bounded(supertrait)),
                    TraitId::Std(_) => false,
                })
    }

    /// What a forwarder of views of `trait_item` that crosses no object whose methods have
    /// bounds of their own is instantiated at for the objects it and its supertraits' cross.
    pub(crate) fn unbounded_instances(&self, trait_item: &Trait) -> ForwardedInstances {
        ForwardedInstances {
            own: self
                .forwarded_objects(trait_item)
                .iter()
                .map(|_| ObjectInstance::default())
                .collect(),
            supertraits: self
                .forwarded_supertraits(trait_item)
                .iter()
                .map(|(_, bound)| match bound.trait_id {
                    TraitId::User(symbol) => self
                        .context
                        .index
                        .trait_item(symbol)
                        .map(|supertrait| self.unbounded_instances(supertrait))
                        .unwrap_or_default(),
                    TraitId::Std(_) => ForwardedInstances::default(),
                })
                .collect(),
        }
    }

    /// The slots of the forwarder of views of `trait_item` crossing the objects `vacancies` says
    /// the vtables of, of its own types: the objects it crosses, each by the conformer of its
    /// vacant methods, and the generics standing for their slots and for its supertraits'
    /// forwarders' slots, each of those prefixed by the supertrait's place.
    pub(super) fn forwarder_slots(
        &self,
        trait_item: &Trait,
        vacancies: &Vacancies,
        place: SpanId,
    ) -> Option<ForwarderSlots> {
        let Some(own) = own_bound(trait_item) else {
            self.error(place, "rydshift: a trait without its bound of `Self`");
            return None;
        };
        let crossed: Vec<String> = self
            .view_crossed_members(trait_item)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        let crossed_bounds: Vec<String> = self
            .view_crossed_bounds(trait_item)
            .into_iter()
            .map(|(name, _)| name)
            .collect();
        let declared: Vec<String> = trait_item
            .associated_types
            .iter()
            .filter_map(|declared| self.associated_name(&declared.id))
            .collect();
        let held = Runtime::Iter.ty(vec![SwiftType::named(HELD_ITEM, &[])]);
        let of_forwarder = |ty: &SwiftType| {
            in_forwarder(ty, &|member: &str| {
                if member == VALUE {
                    Some(held.clone())
                } else if crossed
                    .iter()
                    .chain(&crossed_bounds)
                    .any(|known| known == member)
                {
                    Some(SwiftType::named(&seen_name(member), &[]))
                } else if declared.iter().any(|known| known == member) {
                    Some(impl_member(member))
                } else {
                    None
                }
            })
        };
        let leaves = ViewLeaves {
            crossed: &crossed,
            holder: None,
            objects: &[],
        };
        let (objects, mut generics, mut requirements, own_instances) =
            self.trait_scoped(trait_item, own, || {
                self.forwarder_objects(trait_item, &vacancies.own, &leaves, &of_forwarder, place)
            })?;
        let mut template = ForwardedInstances {
            own: own_instances,
            supertraits: Vec::new(),
        };
        for (index, (position, bound)) in self
            .forwarded_supertraits(trait_item)
            .into_iter()
            .enumerate()
        {
            let TraitId::User(symbol) = bound.trait_id else {
                continue;
            };
            let Some(supertrait) = self.context.index.trait_item(symbol) else {
                self.error(place, "rydshift: a trait the crate does not have");
                return None;
            };
            let empty = Vacancies::default();
            let inner = vacancies.supertraits.get(index).unwrap_or(&empty);
            let slots = self.forwarder_slots(supertrait, inner, place)?;
            // What the forwarder of the supertrait is handed, of this one's types.
            let caller = impl_member(&bound_member(position));
            let seen_bounds = match self.supertrait_seen_bounds(trait_item, bound) {
                Ok(seen_bounds) => seen_bounds,
                Err(what) => return self.unsupported(Some(place), what),
            };
            let handed = self.forwarder_seen_arguments(
                supertrait,
                &caller,
                Seen {
                    members: &self.supertrait_seen(trait_item, bound, seen_name),
                    bounds: &seen_bounds,
                    callers: &self.supertrait_seen(trait_item, bound, caller_name),
                    objects: None,
                },
            );
            let mut names: Vec<(String, SwiftType)> = vec![(IMPL.to_owned(), caller)];
            let seen_names = self
                .view_crossed_members(supertrait)
                .into_iter()
                .map(|(name, _)| seen_name(&name))
                .chain(
                    self.view_crossed_bounds(supertrait)
                        .into_iter()
                        .map(|(name, _)| seen_name(&name)),
                )
                .chain(
                    self.view_crossed_members(supertrait)
                        .into_iter()
                        .map(|(name, _)| caller_name(&name)),
                );
            names.extend(seen_names.zip(handed));
            for generic in &slots.generics {
                names.push((
                    generic.name.clone(),
                    SwiftType::named(&format!("Super{index}_{}", generic.name), &[]),
                ));
            }
            let rename = |ty: &SwiftType| instantiated(ty, &names);
            generics.extend(slots.generics.iter().map(|generic| Generic {
                name: format!("Super{index}_{}", generic.name),
                conforms: generic.conforms.as_ref().map(rename),
            }));
            requirements.extend(slots.requirements.iter().map(|requirement| Requirement {
                left: rename(&requirement.left),
                relation: requirement.relation.clone(),
                right: rename(&requirement.right),
            }));
            template.supertraits.push(slots.template.renamed(&rename));
        }
        Some(ForwarderSlots {
            objects,
            generics,
            requirements,
            template,
        })
    }
}
