//! What a witness holds of the glue of what the bounds of its impl give: a type parameter of its
//! own each, which whoever names the witness hands it, as a function is handed its own.

use rydshift_ir::call::Proof;
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;

use super::names::projected_glue_name;
use super::supertraits::BoundProjection;
use super::{Projected, ProjectedGlue, projected_bounds, projection};
use crate::SwiftCodegen;
use crate::items::projected::projected_drop_parameter;
use crate::runtime::Runtime;
use crate::swift::{Generic, Relation, Requirement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// What the witness of `implementation` holds of the glue of what its bounds give: a type
    /// parameter of its own each, which whoever names the witness hands it.
    pub(crate) fn witness_projected(&self, implementation: &Impl) -> Vec<Projected> {
        let bounded = projected_bounds(
            implementation.generics.bounds.iter(),
            &implementation.generics.projections,
        )
        .into_iter()
        .map(|(index, bound, associated)| Projected {
            projection: projection(bound, associated),
            glue: ProjectedGlue::Held(SwiftType::named(
                &projected_glue_name(index, associated, 0),
                &[],
            )),
        });
        // Each projection its self type holds that no bound proves has its glue beside it.
        let held = self
            .witness_projections(implementation)
            .into_iter()
            .enumerate()
            .map(|(index, projection)| Projected {
                projection,
                glue: ProjectedGlue::Held(SwiftType::named(&projected_drop_parameter(index), &[])),
            });
        bounded.chain(held).collect()
    }

    /// The glue types whoever names the witness of `implementation` hands it of what its bounds
    /// give, by `proofs`, those of its witnessed bounds: one for each type parameter the witness
    /// declares of them, of what each bound gives itself.
    pub(crate) fn witness_glue_types(
        &self,
        implementation: &Impl,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<Vec<SwiftType>> {
        let projected = projected_bounds(
            implementation.generics.bounds.iter(),
            &implementation.generics.projections,
        )
        .into_iter()
        .map(|(index, bound, associated)| BoundProjection {
            index,
            trait_ref: bound.clone(),
            associated,
            occurrence: 0,
            supertraits: Vec::new(),
        })
        .collect();
        self.glue_types_of(
            implementation.generics.bounds.iter(),
            projected,
            proofs,
            span,
        )
    }

    /// The type parameters the witness of `implementation` holds that glue as, and what each is
    /// the glue of.
    pub(crate) fn witness_projected_generics(
        &self,
        implementation: &Impl,
        span: SpanId,
    ) -> Option<(Vec<Generic>, Vec<Requirement>)> {
        let mut generics = Vec::new();
        let mut requirements = Vec::new();
        for (index, bound, associated) in projected_bounds(
            implementation.generics.bounds.iter(),
            &implementation.generics.projections,
        ) {
            let glue = projected_glue_name(index, associated, 0);
            generics.push(Generic {
                name: glue.clone(),
                conforms: Some(Runtime::DropGlue.ty(Vec::new())),
            });
            requirements.push(Requirement {
                left: SwiftType::named(&glue, &[]).member("Value", Vec::new()),
                relation: Relation::Same,
                right: self.swift_type(&projection(bound, associated), Some(span))?,
            });
        }
        Some((generics, requirements))
    }
}
