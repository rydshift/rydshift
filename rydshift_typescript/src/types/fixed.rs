//! What a projection is fixed as: by the bounds of the scope, or by the declaration of the
//! associated type it projects from, which every value of that type meets.

use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::items::substitutions::substitute_trait_type;

impl TsCodegen<'_, '_> {
    /// The type `ty`, a projection, is fixed as, where the scope or a declaration fixes it.
    pub(crate) fn fixed_projection(&self, ty: &Type) -> Option<Type> {
        if let Some(fixed) = self.projections.borrow().get(ty).cloned() {
            return Some(fixed);
        }
        self.declared_projection(ty)
    }

    /// What the associated type `ty` projects from declares `ty` as, as
    /// `type Bag: IntoIterator<Item = u16>` declares `<X::Bag as IntoIterator>::Item` of any `X`.
    /// One that names a parameter of the associated type's own is left to the scope.
    pub(crate) fn declared_projection(&self, ty: &Type) -> Option<Type> {
        let Type::Projection { trait_ref, .. } = ty else {
            return None;
        };
        let Type::Projection {
            trait_ref: inner,
            associated: within,
        } = &trait_ref.self_ty
        else {
            return None;
        };
        let declaration = self.index.user_trait(inner.trait_id)?;
        let associated = declaration
            .associated_types
            .iter()
            .find(|declared| declared.id == *within)?;
        let key = self.projection_key(ty);
        associated.projections.iter().find_map(|equality| {
            let projection = substitute_trait_type(&equality.projection, declaration, inner);
            if self.projection_key(&projection) != key {
                return None;
            }
            let mut named = Vec::new();
            equality.value.collect_parameters(&mut named);
            let own = named.iter().any(|parameter| {
                associated
                    .own_params
                    .iter()
                    .any(|param| param.id == *parameter)
            });
            (!own).then(|| substitute_trait_type(&equality.value, declaration, inner))
        })
    }
}
