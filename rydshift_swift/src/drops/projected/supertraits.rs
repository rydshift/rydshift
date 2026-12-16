//! Projections inherited through a declared bound's supertraits.

use rydshift_ir::call::TraitId;
use rydshift_ir::call::supertraits::SupertraitStep;
use rydshift_ir::generics::{
    GenericArgument, GenericParam, GenericParamId, ParamOwner, ProjectionEquality, TraitRef,
};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{StdAssociatedType, Type};

use super::{given, projected_of, projection};
use crate::SwiftCodegen;
use crate::generics::callables::callable;
use crate::witnesses::associated::supertrait_bounds;

/// A projection reached from a declared bound, directly or through its supertraits.
pub(crate) struct BoundProjection {
    pub(crate) index: usize,
    pub(crate) trait_ref: TraitRef,
    pub(crate) associated: StdAssociatedType,
    /// Its place among what the bound gives as `associated`, through all its supertraits.
    pub(crate) occurrence: usize,
    pub(crate) supertraits: Vec<SupertraitStep>,
}

/// Whether `bound` is a `Deref` or `DerefMut` of a type parameter that a function-trait bound
/// among `bounds` makes a callable, whose target generic code is handed no glue of: a function
/// type drops what it holds itself, and no code moves a target out from behind a parameter.
fn callable_target(bound: &TraitRef, bounds: &[&TraitRef]) -> bool {
    matches!(
        bound.trait_id,
        TraitId::Std(StdTrait::Deref | StdTrait::DerefMut)
    ) && bounds
        .iter()
        .any(|other| other.self_ty == bound.self_ty && callable(other.trait_id))
}

impl SwiftCodegen<'_> {
    /// What the declared `bounds` and their supertraits give that generic code may drop.
    pub(crate) fn expanded_projected_bounds<'bound>(
        &self,
        bounds: impl Iterator<Item = &'bound TraitRef>,
        projections: &[ProjectionEquality],
    ) -> Vec<BoundProjection> {
        let bounds: Vec<&TraitRef> = bounds.collect();
        let mut expanded = Vec::new();
        for (index, bound) in bounds.iter().copied().enumerate() {
            // What a bound of `Self` gives, the witness or the protocol holds the glue of.
            let handed = match &bound.self_ty {
                Type::Parameter(param) => !param.is_self && !callable_target(bound, &bounds),
                ty => projected_of(ty).is_some_and(|param| self.declares_for_calls(param)),
            };
            if !handed {
                continue;
            }
            expanded.extend(self.expanded_bound(index, bound, projections));
        }
        expanded
    }

    /// Whether a call hands the glue of what a bound of a projection of `param` gives. A trait's
    /// parameter or `Self` appears in such a bound only as a method's own, which its requirement
    /// is handed, as is the method of an impl that meets it; a `Drop` impl's is never called so.
    fn declares_for_calls(&self, param: &GenericParamId) -> bool {
        let ParamOwner::Item(owner) = param.owner else {
            return !param.is_self;
        };
        if self.context.index.trait_item(owner).is_some() {
            return true;
        }
        !param.is_self
            && self
                .context
                .index
                .implementation(owner)
                .and_then(|implementation| implementation.trait_ref.as_ref())
                .is_none_or(|trait_ref| trait_ref.trait_id != TraitId::Std(StdTrait::Drop))
    }

    /// What `bound` and its supertraits give that generic code is handed the glue of, where
    /// nothing pins it, each with its occurrence.
    pub(crate) fn bound_given(
        &self,
        bound: &TraitRef,
        projections: &[ProjectionEquality],
    ) -> Vec<(StdAssociatedType, usize)> {
        self.expanded_bound(0, bound, projections)
            .into_iter()
            .map(|projected| (projected.associated, projected.occurrence))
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
            &mut Vec::new(),
            &mut expanded,
        );
        // What is pinned is dropped as the type it is pinned at, and counts among the occurrences,
        // so that a bound names each the same whatever is pinned.
        expanded.retain(|given| {
            let projected = projection(&given.trait_ref, given.associated);
            !projections
                .iter()
                .any(|equality| equality.projection == projected)
        });
        expanded
    }

    fn expand_projected_bound(
        &self,
        index: usize,
        bound: TraitRef,
        supertraits: Vec<SupertraitStep>,
        visiting: &mut Vec<TraitId>,
        expanded: &mut Vec<BoundProjection>,
    ) {
        if visiting.contains(&bound.trait_id) {
            return;
        }
        visiting.push(bound.trait_id);
        for associated in given(bound.trait_id) {
            let projected = projection(&bound, *associated);
            if !expanded
                .iter()
                .any(|known| projection(&known.trait_ref, known.associated) == projected)
            {
                let occurrence = expanded
                    .iter()
                    .filter(|known| known.associated == *associated)
                    .count();
                expanded.push(BoundProjection {
                    index,
                    trait_ref: bound.clone(),
                    associated: *associated,
                    occurrence,
                    supertraits: supertraits.clone(),
                });
            }
        }
        for (step, inherited) in self.instantiated_supertraits(&bound) {
            let mut steps = supertraits.clone();
            steps.push(step);
            self.expand_projected_bound(index, inherited, steps, visiting, expanded);
        }
        visiting.pop();
    }

    /// The immediate supertraits of `bound`, with its `Self` and type arguments substituted, each
    /// with the step to it.
    pub(crate) fn instantiated_supertraits(
        &self,
        bound: &TraitRef,
    ) -> Vec<(SupertraitStep, TraitRef)> {
        match bound.trait_id {
            TraitId::Std(trait_id) => supertrait_bounds(TraitId::Std(trait_id))
                .iter()
                .map(|supertrait| {
                    (
                        SupertraitStep::only(*supertrait),
                        TraitRef {
                            trait_id: *supertrait,
                            self_ty: bound.self_ty.clone(),
                            arguments: bound.arguments.clone(),
                        },
                    )
                })
                .collect(),
            TraitId::User(symbol) => {
                let Some(trait_item) = self.context.index.trait_item(symbol) else {
                    return Vec::new();
                };
                let supertraits = (0..trait_item.supertraits.len()).filter_map(|index| {
                    Some((
                        SupertraitStep::to(&trait_item.supertraits, index)?,
                        trait_item.supertraits.get(index)?,
                    ))
                });
                let bounds = trait_item
                    .generics
                    .bounds
                    .iter()
                    .filter(|candidate| {
                        matches!(&candidate.self_ty, Type::Parameter(param) if param.is_self)
                    })
                    .map(|candidate| (SupertraitStep::only(candidate.trait_id), candidate));
                let mut inherited: Vec<(SupertraitStep, TraitRef)> = Vec::new();
                for (step, supertrait) in supertraits.chain(bounds) {
                    let Some(instantiated) = self.instantiated_trait_ref(bound, supertrait) else {
                        continue;
                    };
                    if instantiated != *bound
                        && !inherited.iter().any(|(_, known)| *known == instantiated)
                    {
                        inherited.push((step, instantiated));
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
        let params: Vec<&GenericParam> = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self)
            .collect();
        Some(template.with_arguments(&|parameter| {
            if trait_item
                .generics
                .params
                .iter()
                .any(|param| param.id.is_self && param.id == *parameter)
            {
                return Some(GenericArgument::Type(bound.self_ty.clone()));
            }
            params
                .iter()
                .position(|param| param.id == *parameter)
                .and_then(|position| bound.arguments.get(position))
                .cloned()
        }))
    }
}
