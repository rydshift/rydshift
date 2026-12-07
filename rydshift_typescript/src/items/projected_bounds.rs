//! The bound a projection's type is defined by.

use rydshift_ir::generics::TraitRef;
use rydshift_ir::types::Type;

use super::super::TsCodegen;

impl TsCodegen<'_, '_> {
    /// The bound whose record defines what `projection` projects: its trait reference without
    /// the arguments of the associated type's own, which follow the trait's.
    pub(crate) fn projected_bound(&self, projection: &Type) -> Option<TraitRef> {
        let Type::Projection { trait_ref, .. } = projection else {
            return None;
        };
        let Some(trait_item) = self.index.user_trait(trait_ref.trait_id) else {
            return Some((**trait_ref).clone());
        };
        let trait_arguments = trait_item
            .generics
            .params
            .iter()
            .filter(|param| !param.id.is_self)
            .count();
        Some(TraitRef {
            arguments: trait_ref
                .arguments
                .iter()
                .take(trait_arguments)
                .cloned()
                .collect(),
            ..(**trait_ref).clone()
        })
    }
}
