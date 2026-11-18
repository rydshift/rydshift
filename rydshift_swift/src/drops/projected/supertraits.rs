//! Projections inherited through a declared bound's supertraits.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{ProjectionEquality, TraitRef};
use rydshift_ir::types::{StdAssociatedType, Type};

use super::{given, projection};
use crate::SwiftCodegen;
use crate::witnesses::associated::supertrait_bounds;

/// A projection reached from a declared bound, directly or through its supertraits.
pub(super) struct BoundProjection {
    pub(super) index: usize,
    pub(super) trait_ref: TraitRef,
    pub(super) associated: StdAssociatedType,
    pub(super) supertraits: Vec<TraitId>,
}

impl SwiftCodegen<'_> {
    /// What the declared `bounds` and their supertraits give that generic code may drop.
    pub(super) fn expanded_projected_bounds<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        projections: &[ProjectionEquality],
    ) -> Vec<BoundProjection> {
        let mut expanded = Vec::new();
        for (index, bound) in bounds.enumerate() {
            // What a bound of `Self` gives, the witness or the protocol holds the glue of.
            if !matches!(&bound.self_ty, Type::Parameter(param) if !param.is_self) {
                continue;
            }
            expanded.extend(self.expanded_bound(index, bound, projections));
        }
        expanded
    }

    /// What `bound` and its supertraits give that generic code is handed the glue of, where
    /// nothing pins it.
    pub(crate) fn bound_given(
        &self,
        bound: &TraitRef,
        projections: &[ProjectionEquality],
    ) -> Vec<StdAssociatedType> {
        self.expanded_bound(0, bound, projections)
            .into_iter()
            .map(|projected| projected.associated)
            .collect()
    }

    /// What `bound` and its supertraits give, using `index` to name their glue.
    pub(super) fn expanded_bound(
        &self,
        index: usize,
        bound: &TraitRef,
        projections: &[ProjectionEquality],
    ) -> Vec<BoundProjection> {
        let mut expanded = Vec::new();
        self.expand_projected_bound(
            index,
            bound.clone(),
            Vec::new(),
            projections,
            &mut Vec::new(),
            &mut expanded,
        );
        expanded
    }

    fn expand_projected_bound(
        &self,
        index: usize,
        bound: TraitRef,
        supertraits: Vec<TraitId>,
        projections: &[ProjectionEquality],
        visiting: &mut Vec<TraitId>,
        expanded: &mut Vec<BoundProjection>,
    ) {
        if visiting.contains(&bound.trait_id) {
            return;
        }
        visiting.push(bound.trait_id);
        for associated in given(bound.trait_id) {
            let projected = projection(&bound, *associated);
            if !projections
                .iter()
                .any(|equality| equality.projection == projected)
                && !expanded
                    .iter()
                    .any(|known| projection(&known.trait_ref, known.associated) == projected)
            {
                expanded.push(BoundProjection {
                    index,
                    trait_ref: bound.clone(),
                    associated: *associated,
                    supertraits: supertraits.clone(),
                });
            }
        }
        for inherited in self.instantiated_supertraits(&bound) {
            let mut steps = supertraits.clone();
            steps.push(inherited.trait_id);
            self.expand_projected_bound(index, inherited, steps, projections, visiting, expanded);
        }
        visiting.pop();
    }

    /// The immediate supertraits of `bound`, with its `Self` and type arguments substituted.
    pub(crate) fn instantiated_supertraits(&self, bound: &TraitRef) -> Vec<TraitRef> {
        match bound.trait_id {
            TraitId::Std(trait_id) => supertrait_bounds(TraitId::Std(trait_id))
                .iter()
                .map(|supertrait| TraitRef {
                    trait_id: *supertrait,
                    self_ty: bound.self_ty.clone(),
                    arguments: bound.arguments.clone(),
                })
                .collect(),
            TraitId::User(symbol) => {
                let Some(trait_item) = self.context.index.trait_item(symbol) else {
                    return Vec::new();
                };
                let mut inherited = Vec::new();
                for supertrait in trait_item
                    .supertraits
                    .iter()
                    .chain(trait_item.generics.bounds.iter().filter(|candidate| {
                        matches!(&candidate.self_ty, Type::Parameter(param) if param.is_self)
                    }))
                {
                    let Some(instantiated) = self.instantiated_trait_ref(bound, supertrait) else {
                        continue;
                    };
                    if instantiated != *bound && !inherited.contains(&instantiated) {
                        inherited.push(instantiated);
                    }
                }
                inherited
            }
        }
    }

    /// `template`, a bound declared by the user trait `bound` is of, at `bound`'s arguments.
    pub(crate) fn instantiated_trait_ref(
        &self,
        bound: &TraitRef,
        template: &TraitRef,
    ) -> Option<TraitRef> {
        let TraitId::User(symbol) = bound.trait_id else {
            return None;
        };
        let trait_item = self.context.index.trait_item(symbol)?;
        let mut arguments = bound.arguments.iter();
        let replacements: Vec<_> = trait_item
            .generics
            .params
            .iter()
            .filter_map(|param| {
                let replacement = if param.id.is_self {
                    Some(bound.self_ty.clone())
                } else {
                    arguments.next().cloned()
                }?;
                Some((param.id.clone(), replacement))
            })
            .collect();
        let replace = |part: &Type| {
            let Type::Parameter(param) = part else {
                return None;
            };
            replacements
                .iter()
                .find(|(known, _)| known == param)
                .map(|(_, replacement)| replacement.clone())
        };
        Some(TraitRef {
            trait_id: template.trait_id,
            self_ty: template.self_ty.replaced(&replace),
            arguments: template
                .arguments
                .iter()
                .map(|argument| argument.replaced(&replace))
                .collect(),
        })
    }
}
