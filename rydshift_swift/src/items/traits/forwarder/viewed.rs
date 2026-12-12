//! The witness of a trait of the crate's for the view of an iterator generic code holds crossed
//! (`generics/handed/iterated.rs`), met by the caller's impl, which the module declares the first
//! time it needs it: generic at the caller's witness, `Impl`, at the caller's iterator and at what
//! each side holds as its items. Each requirement is the impl's, a view it takes handed as what
//! the impl takes of it, a place of one lent as a place of that, written back to the view as the
//! call ends, and what it gives of `Self` viewed as the view it was handed was, or, handed none,
//! as the code that handed the view registered (`iter/CrossedViews.swift`), inside the types
//! `nested.rs` crosses, an object of a trait of the crate's as the module's crossed conformer of
//! it (`objects.rs`). Each type parameter and associated type of the trait with no bound of its
//! own is what generic code holds it as, a value of it crossed as the code that handed the view
//! registered, each other associated type the impl's, and the witness of a bound on `Self` the
//! view's.

use rydshift_ir::call::TraitId;
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::IMPL;
use super::members::impl_member;
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::handed::iterated::{Seen, View};
use crate::generics::own_bound;
use crate::paths;
use crate::swift::{Declaration, Generic, Requirement, Type as SwiftType};
use crate::witnesses::associated::bound_member;

mod crossable;
mod members;
mod objects;
mod slots;

use crossable::in_forwarder;
pub(crate) use crossable::{Crossable, supertrait_terms};
use members::{SOURCE, viewed_member};
pub(crate) use objects::ObjectInstance;
pub(crate) use slots::{ForwardedInstances, Vacancies};

/// The generic parameters of a view's forwarder beside the caller's witness and its iterator:
/// what that iterator yields, and what the callee holds as its items.
const SOURCE_ITEM: &str = "SourceItem";
const HELD_ITEM: &str = "HeldItem";

/// What a forwarder of views is declared for: the trait, and the methods vacant in the vtable of
/// each object it crosses, in the order `forwarded_objects` names them.
pub(crate) type ViewForwarderKey = (SymbolId, Vacancies);

/// What a forwarder of views meets where it crosses an object whose methods have bounds of their
/// own and nothing says what crosses it: the proof of a bound carries what does.
const UNPROVED_OBJECTS: &str = "rydshift: a forwarder of views crossing an object whose methods have bounds of their own, without the proofs of those bounds";

/// The name of the module's forwarder of views it declared `index`th.
fn forwarder_name(index: usize) -> String {
    format!("ViewForwarded{index}")
}

/// The generic parameter of a view's forwarder that is what generic code holds the member `name`
/// of the trait's protocol as.
fn seen_name(name: &str) -> String {
    format!("Seen_{name}")
}

/// The generic parameter of a view's forwarder that is what the caller holds the member `name` of
/// the trait's protocol as, which the forwarder crosses a value of the member through.
fn caller_name(name: &str) -> String {
    format!("Caller_{name}")
}

impl<'ir> SwiftCodegen<'ir> {
    /// The witness at `view` of the trait of the crate's `symbol`, met by `caller`, the caller's
    /// impl: the module's forwarder of its views.
    /// `seen` says what generic code holds each member `view_crossed_members` names as, where it
    /// holds it otherwise than the caller's impl, which holds each other one, the witness of each
    /// bound `view_crossed_bounds` names, and what the objects `forwarded_objects` names are
    /// crossed by, where the call knows it.
    pub(crate) fn view_forwarder(
        &self,
        symbol: SymbolId,
        caller: SwiftType,
        view: &View,
        seen: Seen<'_>,
        place: SpanId,
    ) -> Option<SwiftType> {
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            self.error(place, "rydshift: a trait the crate does not have");
            return None;
        };
        let instances = match seen.objects {
            Some(instances) => instances.clone(),
            None => {
                // An object with methods bounded of their own is crossed by what the vtable of
                // the object the caller's impl makes holds, which only the proof of the bound
                // carries.
                if self.forwarder_bounded(trait_item) {
                    self.error(place, UNPROVED_OBJECTS);
                    return None;
                }
                self.unbounded_instances(trait_item)
            }
        };
        let index = self.view_forwarder_index((symbol, instances.vacancies()), place)?;
        let mut path = paths::namespace(self.module);
        path.push(forwarder_name(index));
        let mut arguments = vec![
            caller.clone(),
            view.source.clone(),
            view.source_item.clone(),
            view.item.clone(),
        ];
        arguments.extend(self.forwarder_seen_arguments(trait_item, &caller, seen));
        arguments.extend(instances.slots());
        Some(SwiftType::Named { path, arguments })
    }

    /// What the forwarder of views of `trait_item`, met by `caller`, is handed for each member
    /// `view_crossed_members` names and each bound `view_crossed_bounds` names: what `seen` says,
    /// and the caller's own where it says nothing; and what it says the caller holds each member
    /// as, the impl's where it says nothing, whose values then never cross.
    pub(super) fn forwarder_seen_arguments(
        &self,
        trait_item: &Trait,
        caller: &SwiftType,
        seen: Seen<'_>,
    ) -> Vec<SwiftType> {
        let Seen {
            members: seen,
            bounds: seen_bounds,
            callers,
            ..
        } = seen;
        let mut arguments = Vec::new();
        for (position, (name, _)) in self.view_crossed_members(trait_item).iter().enumerate() {
            arguments.push(
                seen.get(position)
                    .cloned()
                    .flatten()
                    .unwrap_or_else(|| caller.clone().member(name, Vec::new())),
            );
        }
        for (position, (name, _)) in self.view_crossed_bounds(trait_item).iter().enumerate() {
            arguments.push(
                seen_bounds
                    .get(position)
                    .cloned()
                    .flatten()
                    .unwrap_or_else(|| caller.clone().member(name, Vec::new())),
            );
        }
        for (position, (name, _)) in self.view_crossed_members(trait_item).iter().enumerate() {
            arguments.push(
                callers
                    .get(position)
                    .cloned()
                    .flatten()
                    .unwrap_or_else(|| caller.clone().member(name, Vec::new())),
            );
        }
        arguments
    }

    /// The index of the module's forwarder of views of the trait of `key`, crossing each object
    /// it crosses by the conformer of the methods `key` says are vacant in its vtable, declared
    /// the first time it is asked for.
    fn view_forwarder_index(&self, key: ViewForwarderKey, place: SpanId) -> Option<usize> {
        if let Some(known) = self
            .view_forwarders
            .borrow()
            .iter()
            .position(|(forwarded, _)| *forwarded == key)
        {
            return Some(known);
        }
        let symbol = key.0;
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            self.error(place, "rydshift: a trait the crate does not have");
            return None;
        };
        let Some(own) = own_bound(trait_item) else {
            self.error(place, "rydshift: a trait without its bound of `Self`");
            return None;
        };
        let protocol = self.witness_protocol(TraitId::User(symbol), place)?;
        // Numbered by its entry, so a forwarder of a supertrait made while it is made takes
        // another number, and one of the trait itself names it.
        let index = {
            let mut forwarders = self.view_forwarders.borrow_mut();
            forwarders.push((key.clone(), None));
            forwarders.len().saturating_sub(1)
        };
        let made = self.trait_scoped(trait_item, own, || {
            self.view_forwarder_declaration(
                trait_item,
                (protocol, forwarder_name(index)),
                (own, &key.1),
                place,
            )
        })?;
        let mut forwarders = self.view_forwarders.borrow_mut();
        let Some(entry) = forwarders.get_mut(index) else {
            self.error(
                place,
                "rydshift: a forwarder of views the module did not number",
            );
            return None;
        };
        entry.1 = Some(made);
        Some(index)
    }

    /// The forwarder of views of `trait_item`, whose protocol is `protocol` and whose own bound
    /// is at `own`, named `name`, crossing each object it crosses by the conformer of the methods
    /// `vacant` says are vacant in its vtable.
    fn view_forwarder_declaration(
        &self,
        trait_item: &'ir Trait,
        (protocol, name): (SwiftType, String),
        (own, vacancies): (usize, &Vacancies),
        place: SpanId,
    ) -> Option<Declaration> {
        let members = self.protocol_requirements(trait_item, own, place)?;
        let view = View::of(
            SwiftType::named(SOURCE, &[]),
            SwiftType::named(SOURCE_ITEM, &[]),
            SwiftType::named(HELD_ITEM, &[]),
        );
        let is_self = |ty: &Type| matches!(ty, Type::Parameter(param) if param.is_self);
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
        // What the protocol's members are of the forwarder's types.
        let declared: Vec<&String> = members
            .iter()
            .filter_map(|member| {
                if let Declaration::AssociatedType { name, .. } = member {
                    Some(name)
                } else {
                    None
                }
            })
            .collect();
        let of_forwarder = |ty: &SwiftType| {
            in_forwarder(ty, &|member: &str| {
                if member == VALUE {
                    Some(view.held.clone())
                } else if crossed
                    .iter()
                    .chain(&crossed_bounds)
                    .any(|known| known == member)
                {
                    Some(SwiftType::named(&seen_name(member), &[]))
                } else if declared.iter().any(|known| *known == member) {
                    Some(impl_member(member))
                } else {
                    None
                }
            })
        };
        // The objects a requirement takes or gives, each crossed by its conformer, and the slots
        // of the forwarders of its supertraits.
        let slots = self.forwarder_slots(trait_item, vacancies, place)?;
        let supertraits = self.forwarded_supertraits(trait_item);
        let mut forwarded = Vec::new();
        for member in &members {
            match member {
                Declaration::AssociatedType {
                    name, requirements, ..
                } if name == VALUE => {
                    if !requirements.is_empty() {
                        return self.unsupported(
                            Some(place),
                            "a trait of the crate's whose protocol bounds its `Value`, as the bound of a type parameter generic code takes an iterator of a closure for",
                        );
                    }
                    forwarded.push(Declaration::TypeAlias {
                        name: VALUE.to_owned(),
                        ty: view.held.clone(),
                    });
                }
                Declaration::AssociatedType { name, .. }
                    if crossed.contains(name) || crossed_bounds.contains(name) =>
                {
                    forwarded.push(Declaration::TypeAlias {
                        name: name.clone(),
                        ty: SwiftType::named(&seen_name(name), &[]),
                    });
                }
                Declaration::AssociatedType { name, .. } => {
                    // The witness of a bound of the trait on `Self` is the view's; any other
                    // member is the impl's.
                    let on_self = trait_item
                        .generics
                        .bounds
                        .iter()
                        .enumerate()
                        .find(|(position, bound)| {
                            *position != own
                                && bound_member(*position) == *name
                                && is_self(&bound.self_ty)
                        })
                        .map(|(_, bound)| bound);
                    let ty = match on_self {
                        Some(bound) => {
                            let seen_bounds = match self.supertrait_seen_bounds(trait_item, bound) {
                                Ok(seen_bounds) => seen_bounds,
                                Err(what) => return self.unsupported(Some(place), what),
                            };
                            self.crossed_view_witness(
                                &view,
                                bound,
                                &impl_member(name),
                                Seen {
                                    members: &self.supertrait_seen(trait_item, bound, seen_name),
                                    callers: &self.supertrait_seen(trait_item, bound, caller_name),
                                    bounds: &seen_bounds,
                                    objects: supertraits
                                        .iter()
                                        .position(|(held, _)| bound_member(*held) == *name)
                                        .and_then(|index| slots.template.supertraits.get(index)),
                                },
                                place,
                            )?
                        }
                        None => impl_member(name),
                    };
                    forwarded.push(Declaration::TypeAlias {
                        name: name.clone(),
                        ty,
                    });
                }
                Declaration::Function(requirement) => {
                    match viewed_member(requirement, (&crossed, &slots.objects)) {
                        Ok(function) => forwarded.push(Declaration::Function(function)),
                        Err(what) => return self.unsupported(Some(place), what),
                    }
                }
                Declaration::MainActor(_)
                | Declaration::Disfavored(_)
                | Declaration::Entry(_)
                | Declaration::Namespace { .. }
                | Declaration::Extension { .. }
                | Declaration::Conformance { .. }
                | Declaration::Struct { .. }
                | Declaration::GenericStruct { .. }
                | Declaration::Enum { .. }
                | Declaration::Stored { .. }
                | Declaration::Computed { .. }
                | Declaration::StaticComputed { .. }
                | Declaration::Initializer { .. }
                | Declaration::OverridingInitializer { .. }
                | Declaration::Override(_)
                | Declaration::Private(_)
                | Declaration::Static { .. }
                | Declaration::Protocol { .. }
                | Declaration::TypeAlias { .. }
                | Declaration::Class { .. }
                | Declaration::FinalClass { .. }
                | Declaration::Deinit(_)
                | Declaration::Witness { .. } => {
                    return self.unsupported(
                        Some(place),
                        "a trait of the crate's whose protocol requires other than types and functions, as the bound of a type parameter generic code takes an iterator of a closure for",
                    );
                }
            }
        }
        let mut generics = vec![
            Generic {
                name: IMPL.to_owned(),
                conforms: Some(protocol.clone()),
            },
            Generic {
                name: SOURCE.to_owned(),
                conforms: None,
            },
            Generic {
                name: SOURCE_ITEM.to_owned(),
                conforms: None,
            },
            Generic {
                name: HELD_ITEM.to_owned(),
                conforms: None,
            },
        ];
        let mut requirements = Vec::new();
        for member_name in crossed.iter().chain(&crossed_bounds) {
            let asked = members.iter().find_map(|member| {
                if let Declaration::AssociatedType {
                    name: declared,
                    conforms,
                    requirements: asked,
                    ..
                } = member
                    && declared == member_name
                {
                    Some((conforms, asked))
                } else {
                    None
                }
            });
            let (conforms, asked) = match asked {
                Some((conforms, asked)) => (conforms.clone(), asked.as_slice()),
                None => (None, &[][..]),
            };
            generics.push(Generic {
                name: seen_name(member_name),
                conforms: conforms.as_ref().map(of_forwarder),
            });
            requirements.extend(asked.iter().map(|requirement| Requirement {
                left: of_forwarder(&requirement.left),
                relation: requirement.relation,
                right: of_forwarder(&requirement.right),
            }));
        }
        generics.extend(crossed.iter().map(|member_name| Generic {
            name: caller_name(member_name),
            conforms: None,
        }));
        generics.extend(slots.generics);
        requirements.extend(slots.requirements);
        Some(Declaration::Witness {
            name,
            generics,
            conforms: vec![protocol],
            requirements,
            members: forwarded,
        })
    }

    /// The forwarders of views the module declares.
    pub(crate) fn view_forwarder_declarations(&self) -> Vec<Declaration> {
        self.view_forwarders
            .take()
            .into_iter()
            .filter_map(|(_, made)| made)
            .collect()
    }
}
