//! Whether and how a witness drops a value of an associated type of a user trait.

use rydshift_ir::generics::TraitRef;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::AssociatedTypeId;

use super::associated::{associated_drop, copied};
use crate::SwiftCodegen;
use crate::drops::Glue;
use crate::swift::{Expression, Statement};

impl SwiftCodegen<'_> {
    /// What dropping a value of the associated type `associated` of `trait_ref` runs: the drop
    /// its witness declares, unless its trait holds it to `Copy`.
    pub(crate) fn projection_glue(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
    ) -> Glue {
        match self.associated_declaration(trait_ref.trait_id, associated) {
            Some(declaration) if copied(declaration) => Glue::Nothing,
            Some(_) => Glue::Runs,
            None => {
                self.error_unplaced(
                    "rydshift: user projection drop analysis found no associated declaration",
                );
                Glue::Nothing
            }
        }
    }

    /// The drop of `value`, of the associated type `associated` of `trait_ref`, by the impl that
    /// proves it.
    pub(crate) fn projection_drop(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
        value: Expression,
        span: SpanId,
    ) -> Option<Vec<Statement>> {
        let Some(name) = self.associated_name(associated) else {
            self.error(
                span,
                "rydshift: a witness was asked to drop a standard associated type it does not declare drop glue for",
            );
            return None;
        };
        // A value generic code holds as `Any` is dropped by the glue the impl's witness gives.
        if let Some(glue) = self.erased_glue(trait_ref, associated, span)? {
            return Some(vec![Statement::Expression(
                Expression::TypeName(glue)
                    .member("drop")
                    .call(vec![value])
                    .tried(),
            )]);
        }
        let witness = self.projected_witness(trait_ref, Some(span))?;
        Some(vec![Statement::Expression(
            Expression::TypeName(witness)
                .member(&associated_drop(&name))
                .call(vec![value])
                .tried(),
        )])
    }
}
