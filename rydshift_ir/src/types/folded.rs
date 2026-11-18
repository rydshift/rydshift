//! What a projection is in a short-circuiting fold an impl writes its own of (`try_fold`,
//! `try_for_each`, `try_find`, `try_reduce` and `try_rfold`), whose result parameter each back end
//! holds as its runtime's flow, generic at what stops it, which it names by the parameter.

use super::{AssociatedTypeId, StdAssociatedType, Type};
use crate::call::TraitId;
use crate::generics::GenericParamId;
use crate::std_item::StdTrait;

/// A projection of a short-circuiting fold's result parameter.
pub enum Folded<'ty> {
    /// `<R as Try>::Residual`: what stops the flow.
    Residual,
    /// `<<R as Try>::Residual as Residual<X>>::TryType`: the flow that goes on with `X`.
    Flow(&'ty Type),
}

/// What `ty` is of the fold whose result parameter is `result`, where it is one of its
/// projections.
pub fn folded<'ty>(ty: &'ty Type, result: &GenericParamId) -> Option<Folded<'ty>> {
    let Type::Projection {
        trait_ref,
        associated: AssociatedTypeId::Std(associated),
    } = ty
    else {
        return None;
    };
    let residual = |of: &Type| {
        matches!(of, Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(StdAssociatedType::Residual),
        } if trait_ref.trait_id == TraitId::Std(StdTrait::Try)
            && trait_ref.self_ty == Type::Parameter(result.clone()))
    };
    if residual(ty) {
        return Some(Folded::Residual);
    }
    if *associated == StdAssociatedType::TryType
        && trait_ref.trait_id == TraitId::Std(StdTrait::Residual)
        && residual(&trait_ref.self_ty)
    {
        return trait_ref.arguments.first().map(Folded::Flow);
    }
    None
}
