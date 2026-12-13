//! What ties the witnesses of an item's bounds to each other. A trait that bounds its parameters,
//! as `trait Feed<I: Iterator>` does, has its protocol name the impl of each bound, and Rust's one
//! impl of a trait for a type makes that the impl a bound of the item's own by the same trait of
//! the same type is: code under `I: Iterator` and `F: Feed<I>` holds what either gives as one
//! type. Swift is told so by a `where` clause.

use std::collections::VecDeque;

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::Trait;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::associated::{associated_bound_member, bound_member, supertrait_bounds};
use crate::SwiftCodegen;
use crate::drops::projected::given;
use crate::swift::{Relation, Requirement, Type as SwiftType};

/// A bound and the witness that is its impl.
#[derive(Clone)]
pub(crate) struct Witnessed {
    pub(crate) witness: SwiftType,
    pub(crate) bound: TraitRef,
}

/// A bound that the trait of a bound of an item's makes, directly or through others.
struct Reached {
    /// The position of the item's bound it is reached from, or none of one that encloses the item,
    /// which says itself what it requires.
    from: Option<usize>,
    held: Witnessed,
    /// The traits on the way to it, which a trait that bounds its own associated type by itself
    /// would go through without end.
    through: Vec<TraitId>,
}

/// The associated types the runtime's protocol of `trait_id`, a trait of the standard library's,
/// has.
fn gives(trait_id: TraitId) -> &'static [StdAssociatedType] {
    match trait_id {
        TraitId::Std(StdTrait::Binary(_) | StdTrait::Unary(_)) => &[StdAssociatedType::Output],
        TraitId::Std(StdTrait::FromStr) => &[StdAssociatedType::Err],
        TraitId::Std(StdTrait::TryFrom | StdTrait::TryInto) => &[StdAssociatedType::Error],
        TraitId::Std(_) | TraitId::User(_) => given(trait_id),
    }
}

/// What the operator `bound` is by computes of a number or a truth value, or of a borrow of one:
/// another.
fn computed(bound: &TraitRef) -> Option<Type> {
    let operand = bound.self_ty.peel_references();
    (matches!(
        bound.trait_id,
        TraitId::Std(StdTrait::Binary(_) | StdTrait::Unary(_))
    ) && matches!(operand, Type::Int(_) | Type::Float(_) | Type::Bool))
    .then(|| operand.clone())
}

impl SwiftCodegen<'_> {
    /// What each bound of `scope` requires of the impls its trait names: that each is the impl a
    /// bound of `enclosing` or of `scope` hands in, or gives what the type it is of is known to.
    /// Each is with the position in `scope` of the bound it is of. `own`, the bound of a trait by
    /// itself, is the impl being written and ties nothing.
    pub(crate) fn shared_impls(
        &self,
        enclosing: &[Witnessed],
        scope: &[Witnessed],
        own: Option<&TraitRef>,
        span: SpanId,
    ) -> Option<Vec<(usize, Requirement)>> {
        let mut known: Vec<Witnessed> = enclosing.iter().chain(scope).cloned().collect();
        let seeded = |from: Option<usize>, held: &Witnessed| Reached {
            from,
            held: held.clone(),
            through: vec![held.bound.trait_id],
        };
        let outer = enclosing.iter().map(|held| seeded(None, held)).collect();
        let inner = scope
            .iter()
            .enumerate()
            .map(|(from, held)| seeded(Some(from), held))
            .collect();
        let mut requirements = Vec::new();
        // What encloses the item names every impl it does before the item's bounds are tied to it.
        for pending in [outer, inner] {
            self.tie_impls(pending, &mut known, own, &mut requirements, span)?;
        }
        Some(requirements)
    }

    /// Follows `pending` through the impls their traits name, tying each to the one of `known` that
    /// is its bound's.
    fn tie_impls(
        &self,
        mut pending: VecDeque<Reached>,
        known: &mut Vec<Witnessed>,
        own: Option<&TraitRef>,
        requirements: &mut Vec<(usize, Requirement)>,
        span: SpanId,
    ) -> Option<()> {
        while let Some(reached) = pending.pop_front() {
            for named in self.named_impls(&reached.held)? {
                if own == Some(&named.bound) {
                    continue;
                }
                if let Some(shared) = known.iter().find(|known| known.bound == named.bound) {
                    if let Some(from) = reached.from
                        && shared.witness != named.witness
                    {
                        requirements.push((
                            from,
                            Requirement {
                                left: named.witness,
                                relation: Relation::Same,
                                right: shared.witness.clone(),
                            },
                        ));
                    }
                    continue;
                }
                if let Some(from) = reached.from {
                    requirements.extend(
                        self.known_members(&named, span)?
                            .into_iter()
                            .map(|requirement| (from, requirement)),
                    );
                }
                known.push(named.clone());
                if reached.through.contains(&named.bound.trait_id) {
                    continue;
                }
                let mut through = reached.through.clone();
                through.push(named.bound.trait_id);
                pending.push_back(Reached {
                    from: reached.from,
                    held: named,
                    through,
                });
            }
        }
        Some(())
    }

    /// The impls the protocol of `held`'s trait names that its witness is asked of: each supertrait
    /// of one of the standard library's, and each bound of one of the crate's and of its associated
    /// types by a trait that gives a type.
    fn named_impls(&self, held: &Witnessed) -> Option<Vec<Witnessed>> {
        let symbol = match held.bound.trait_id {
            TraitId::Std(_) => {
                return Some(
                    supertrait_bounds(held.bound.trait_id)
                        .iter()
                        .enumerate()
                        .map(|(position, supertrait)| Witnessed {
                            witness: held
                                .witness
                                .clone()
                                .member(&bound_member(position), Vec::new()),
                            bound: TraitRef {
                                trait_id: *supertrait,
                                ..held.bound.clone()
                            },
                        })
                        .collect(),
                );
            }
            TraitId::User(symbol) => symbol,
        };
        let trait_item = self.context.index.trait_item(symbol)?;
        let named = |member: String, declared: &TraitRef| {
            if !self.witnessed(declared) || !self.gives_types(declared.trait_id, &mut Vec::new()) {
                return None;
            }
            let bound = self.instantiated_trait_ref(&held.bound, declared)?;
            (bound != held.bound).then(|| Witnessed {
                witness: held.witness.clone().member(&member, Vec::new()),
                bound,
            })
        };
        let mut impls: Vec<Witnessed> = trait_item
            .generics
            .bounds
            .iter()
            .enumerate()
            .filter_map(|(position, declared)| named(bound_member(position), declared))
            .collect();
        for (member, declared) in self.associated_type_bounds(trait_item)? {
            impls.extend(named(member, declared));
        }
        Some(impls)
    }

    /// Each witnessed bound of an associated type of `trait_item` that its protocol names an impl
    /// of, by that name.
    pub(crate) fn associated_type_bounds<'item>(
        &self,
        trait_item: &'item Trait,
    ) -> Option<Vec<(String, &'item TraitRef)>> {
        let mut bounds = Vec::new();
        for declaration in &trait_item.associated_types {
            if declaration.has_own_generics {
                continue;
            }
            let name = self.associated_name(&declaration.id)?;
            bounds.extend(
                declaration
                    .bounds
                    .iter()
                    .enumerate()
                    .filter(|(_, bound)| self.witnessed(bound))
                    .map(|(position, bound)| (associated_bound_member(&name, position), bound)),
            );
        }
        Some(bounds)
    }

    /// Whether an impl of `trait_id` gives a type, itself or through a trait its own bounds name:
    /// code that holds no such type never sees two witnesses differ.
    fn gives_types(&self, trait_id: TraitId, seen: &mut Vec<TraitId>) -> bool {
        if seen.contains(&trait_id) {
            return false;
        }
        seen.push(trait_id);
        match trait_id {
            TraitId::Std(_) => {
                !gives(trait_id).is_empty()
                    || supertrait_bounds(trait_id)
                        .iter()
                        .any(|supertrait| self.gives_types(*supertrait, seen))
            }
            TraitId::User(symbol) => {
                self.context
                    .index
                    .trait_item(symbol)
                    .is_some_and(|trait_item| {
                        !trait_item.associated_types.is_empty()
                            || trait_item
                                .generics
                                .bounds
                                .iter()
                                .any(|bound| self.gives_types(bound.trait_id, seen))
                    })
            }
        }
    }

    /// What `named`'s witness gives, where the type its bound is of is one that says so.
    fn known_members(&self, named: &Witnessed, span: SpanId) -> Option<Vec<Requirement>> {
        if matches!(
            named.bound.self_ty,
            Type::Parameter(_) | Type::Projection { .. }
        ) {
            return Some(Vec::new());
        }
        let associated: Vec<AssociatedTypeId> = match named.bound.trait_id {
            TraitId::Std(_) => gives(named.bound.trait_id)
                .iter()
                .map(|associated| AssociatedTypeId::Std(*associated))
                .collect(),
            TraitId::User(symbol) => self
                .context
                .index
                .trait_item(symbol)?
                .associated_types
                .iter()
                .filter(|declaration| !declaration.has_own_generics)
                .map(|declaration| declaration.id.clone())
                .collect(),
        };
        let mut requirements = Vec::new();
        for associated in associated {
            let value = match &associated {
                AssociatedTypeId::Std(_) => self
                    .known_projection(&Type::Projection {
                        trait_ref: Box::new(named.bound.clone()),
                        associated: associated.clone(),
                    })
                    .or_else(|| computed(&named.bound)),
                AssociatedTypeId::User(_) => None,
            }
            .or_else(|| self.context.index.given_by_impl(&named.bound, &associated));
            if let Some(value) = value
                && let Some(member) =
                    self.associated_member(named.witness.clone(), named.bound.trait_id, &associated)
            {
                requirements.push(Requirement {
                    left: member,
                    relation: Relation::Same,
                    right: self.swift_type(&value, Some(span))?,
                });
            }
        }
        Some(requirements)
    }
}
