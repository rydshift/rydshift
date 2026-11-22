//! The witness of a trait of the crate's for the view of an iterator generic code holds crossed
//! (`generics/handed/iterated.rs`), met by the caller's impl, which the module declares the first
//! time it needs it: generic at the caller's witness, `Impl`, at the caller's iterator and at what
//! each side holds as its items. Each requirement is the impl's, a view it takes handed as what
//! the impl takes of it, a place of one lent as a place of that, written back to the view as the
//! call ends, and what it gives of `Self` viewed as the view it was handed was, or, handed none,
//! as the code that handed the view registered (`iter/CrossedViews.swift`), inside the types
//! `nested.rs` crosses. Each type parameter and associated type of the trait with no bound of its
//! own is what generic code holds it as, a value of it crossed as the code that handed the view
//! registered, each other associated type the impl's, and the witness of a bound on `Self` the
//! view's.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::item::Trait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::{AssociatedTypeId, Type};

use super::IMPL;
use super::members::impl_member;
use crate::SwiftCodegen;
use crate::drops::glues::VALUE;
use crate::generics::handed::iterated::View;
use crate::generics::own_bound;
use crate::paths;
use crate::swift::{Declaration, Generic, Type as SwiftType};
use crate::witnesses::associated::bound_member;

mod members;

use members::{SOURCE, viewed_member};

/// The generic parameters of a view's forwarder beside the caller's witness and its iterator:
/// what that iterator yields, and what the callee holds as its items.
const SOURCE_ITEM: &str = "SourceItem";
const HELD_ITEM: &str = "HeldItem";

/// The name of the module's forwarder of views it declared `index`th.
fn forwarder_name(index: usize) -> String {
    format!("ViewForwarded{index}")
}

/// The generic parameter of a view's forwarder that is what generic code holds the member `name`
/// of the trait's protocol as.
fn seen_name(name: &str) -> String {
    format!("Seen_{name}")
}

/// A member of a trait's protocol a view's forwarder crosses: a type parameter or an associated
/// type of the trait with no bound of its own, which generic code may hold otherwise than the
/// caller's impl does.
pub(crate) enum Crossable {
    Parameter(usize, GenericParamId),
    Associated(AssociatedTypeId),
}

impl<'ir> SwiftCodegen<'ir> {
    /// The witness at `view` of the trait of the crate's `symbol`, met by `caller`, the caller's
    /// impl: the module's forwarder of its views.
    /// `seen` is what generic code holds each member `view_crossed_members` names as, where it holds
    /// it otherwise than the caller's impl, which holds each other one.
    pub(crate) fn view_forwarder(
        &self,
        symbol: SymbolId,
        caller: SwiftType,
        view: &View,
        seen: &[Option<SwiftType>],
        place: SpanId,
    ) -> Option<SwiftType> {
        let Some(trait_item) = self.context.index.trait_item(symbol) else {
            self.error(place, "rydshift: a trait the crate does not have");
            return None;
        };
        let index = self.view_forwarder_index(symbol, place)?;
        let mut path = paths::namespace(self.module);
        path.push(forwarder_name(index));
        let mut arguments = vec![
            caller.clone(),
            view.source.clone(),
            view.source_item.clone(),
            view.item.clone(),
        ];
        for (position, (name, _)) in self.view_crossed_members(trait_item).iter().enumerate() {
            arguments.push(
                seen.get(position)
                    .cloned()
                    .flatten()
                    .unwrap_or_else(|| caller.clone().member(name, Vec::new())),
            );
        }
        Some(SwiftType::Named { path, arguments })
    }

    /// The members of `trait_item`'s protocol a view's forwarder crosses, by their names in it:
    /// its type parameters, then its associated types, that no bound of the trait's bounds.
    pub(crate) fn view_crossed_members(&self, trait_item: &Trait) -> Vec<(String, Crossable)> {
        let bounded = |param: &GenericParamId| {
            trait_item
                .generics
                .bounds
                .iter()
                .any(|bound| bound.self_ty == Type::Parameter(param.clone()))
        };
        let mut crossed = Vec::new();
        for (position, param) in trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self && matches!(param.kind, GenericParamKind::Type))
            .enumerate()
        {
            if !bounded(&param.id) {
                crossed.push((
                    self.trait_parameter_name(trait_item, &param.id),
                    Crossable::Parameter(position, param.id.clone()),
                ));
            }
        }
        for declared in &trait_item.associated_types {
            if declared.bounds.is_empty()
                && !declared.has_own_generics
                && let Some(name) = self.associated_name(&declared.id)
            {
                crossed.push((name, Crossable::Associated(declared.id.clone())));
            }
        }
        crossed
    }

    /// What generic code holds each member `view_crossed_members` names of the trait `bound`, a bound
    /// on `Self` of `trait_item`, a trait of the crate's, as, inside the forwarder of views of
    /// `trait_item`: the forwarder's own of a parameter of `trait_item` it crosses that `bound`
    /// hands it, and the impl's otherwise.
    fn supertrait_seen(&self, trait_item: &Trait, bound: &TraitRef) -> Vec<Option<SwiftType>> {
        let TraitId::User(symbol) = bound.trait_id else {
            return Vec::new();
        };
        let Some(supertrait) = self.context.index.trait_item(symbol) else {
            return Vec::new();
        };
        let own = self.view_crossed_members(trait_item);
        let seen_of = |ty: &Type| {
            own.iter().find_map(|(name, member)| match member {
                Crossable::Parameter(_, param) if *ty == Type::Parameter(param.clone()) => {
                    Some(SwiftType::named(&seen_name(name), &[]))
                }
                Crossable::Parameter(..) | Crossable::Associated(_) => None,
            })
        };
        self.view_crossed_members(supertrait)
            .iter()
            .map(|(_, member)| match member {
                Crossable::Parameter(position, _) => {
                    bound.arguments.get(*position).and_then(seen_of)
                }
                Crossable::Associated(id) => trait_item
                    .generics
                    .projections
                    .iter()
                    .find(|equality| {
                        matches!(&equality.projection, Type::Projection { trait_ref, associated }
                            if **trait_ref == *bound && associated == id)
                    })
                    .and_then(|equality| seen_of(&equality.value)),
            })
            .collect()
    }

    /// The index of the module's forwarder of views of the trait `symbol`, declared the first time
    /// it is asked for.
    fn view_forwarder_index(&self, symbol: SymbolId, place: SpanId) -> Option<usize> {
        if let Some(known) = self
            .view_forwarders
            .borrow()
            .iter()
            .position(|(forwarded, _)| *forwarded == symbol)
        {
            return Some(known);
        }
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
            forwarders.push((symbol, None));
            forwarders.len().saturating_sub(1)
        };
        let made = self.trait_scoped(trait_item, own, || {
            self.view_forwarder_declaration(trait_item, protocol, forwarder_name(index), own, place)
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
    /// is at `own`, named `name`.
    fn view_forwarder_declaration(
        &self,
        trait_item: &'ir Trait,
        protocol: SwiftType,
        name: String,
        own: usize,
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
                Declaration::AssociatedType { name, .. } if crossed.contains(name) => {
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
                        Some(bound) => self.crossed_view_witness(
                            &view,
                            bound,
                            &impl_member(name),
                            &self.supertrait_seen(trait_item, bound),
                            place,
                        )?,
                        None => impl_member(name),
                    };
                    forwarded.push(Declaration::TypeAlias {
                        name: name.clone(),
                        ty,
                    });
                }
                Declaration::Function(requirement) => match viewed_member(requirement, &crossed) {
                    Ok(function) => forwarded.push(Declaration::Function(function)),
                    Err(what) => return self.unsupported(Some(place), what),
                },
                Declaration::MainActor(_)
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
        generics.extend(crossed.iter().map(|name| Generic {
            name: seen_name(name),
            conforms: None,
        }));
        Some(Declaration::Witness {
            name,
            generics,
            conforms: vec![protocol],
            requirements: Vec::new(),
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
