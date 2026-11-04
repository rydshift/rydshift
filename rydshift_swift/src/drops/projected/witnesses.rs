//! What a witness holds of the glue of what the bounds of its impl give: a type parameter of its
//! own each, which whoever names the witness hands it, as a function is handed its own.

use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;

use super::{Projected, ProjectedGlue, projected_bounds, projected_glue_name, projection};
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::{Generic, Relation, Requirement, Type as SwiftType};

impl SwiftCodegen<'_> {
    /// What the witness of `implementation` holds of the glue of what its bounds give: a type
    /// parameter of its own each, which whoever names the witness hands it.
    pub(crate) fn witness_projected(&self, implementation: &Impl) -> Vec<Projected> {
        projected_bounds(
            implementation.generics.bounds.iter(),
            &implementation.generics.projections,
        )
        .into_iter()
        .map(|(index, bound, associated)| Projected {
            projection: projection(bound, associated),
            glue: ProjectedGlue::Held(SwiftType::named(
                &projected_glue_name(index, associated),
                &[],
            )),
        })
        .collect()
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
            let glue = projected_glue_name(index, associated);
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
