//! The glue of a value of an associated type of a trait of the crate's, through its witness.

use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::AssociatedTypeId;

use super::defaults::member_glue_name;
use crate::SwiftCodegen;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The glue type for a projection of a user trait, through the bound witness in scope.
    pub(super) fn associated_glue_type(
        &self,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let TraitId::User(symbol) = trait_ref.trait_id else {
            return Some(None);
        };
        let Some(name) = self.associated_name(associated) else {
            return Some(None);
        };
        let Some(mut path) = self.context.index.path(self.context.krate, symbol) else {
            return Some(None);
        };
        let Some(protocol) = path.pop() else {
            return Some(None);
        };
        let witness = self.projection_witness_type(trait_ref, span)?;
        path.push(member_glue_name(&protocol, &name));
        Some(Some(SwiftType::Named {
            path,
            arguments: vec![witness],
        }))
    }
}
