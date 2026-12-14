//! How a mutable borrow is held: as a reference object, or as what it refers to.

use rydshift_ir::call::TraitId;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use super::super::TsCodegen;
use super::boxed::{boxed_mutable_reference, held_value};
use super::held_as_runtime_hasher;

/// Whether a bound by `trait_id` says the type is stepped or hashed into.
pub(crate) fn stepped(trait_id: TraitId) -> bool {
    trait_id == TraitId::Std(StdTrait::Iterator) || trait_id == TraitId::Std(StdTrait::Hasher)
}

impl TsCodegen<'_, '_> {
    /// Whether a mutable borrow of `pointee` is a reference object. A callable type parameter
    /// needs one because generic code may replace the function. A type parameter or an associated
    /// type that stands for an iterator or a hasher is lent as itself (`lent_itself`).
    pub(crate) fn reference_is_boxed(&self, pointee: &Type) -> bool {
        if matches!(pointee, Type::Projection { .. }) {
            let resolved = self.fixed_projection(pointee);
            if let Some(resolved) = resolved {
                return self.reference_is_boxed(&resolved);
            }
        }
        let peeled = pointee.peel_references();
        // The hasher a `BuildHasher` makes is the runtime's `Hasher`, an object a borrow
        // reaches directly, as the record of `Hash` takes it.
        if held_as_runtime_hasher(peeled) {
            return false;
        }
        if self.held_stepped(peeled) {
            return false;
        }
        matches!(peeled, Type::Parameter(parameter)
            if self.callable_parameters.borrow().contains_key(parameter))
            || boxed_mutable_reference(pointee, self.index)
    }

    /// Whether generic code lends a place of type `pointee` as what it holds: a type parameter or
    /// an associated type that stands for an iterator or a hasher, an object unless the type is
    /// the name of its own state, whose borrow is its place (`lent` of the runtime).
    pub(crate) fn lent_itself(&self, pointee: &Type) -> bool {
        !self.reference_is_boxed(pointee)
            && self.fixed_projection(pointee).is_none()
            && !held_as_runtime_hasher(pointee)
            && self.held_stepped(pointee)
    }

    /// Whether `ty` is a mutable reference whose referent is read and written through the runtime,
    /// as generic code holds it: a place or an object.
    pub(crate) fn either_reference(&self, ty: &Type) -> bool {
        self.generic_reference(ty)
            || matches!(ty, Type::Reference { mutable: true, pointee } if self.lent_itself(pointee))
    }

    /// The reference generic code writes `target` through, a place or an object: the one it
    /// dereferences, or that of a box or another wrapper that is the value it holds.
    pub(crate) fn written_reference<'target>(
        &self,
        target: &'target Expression,
    ) -> Option<&'target Expression> {
        let ExpressionKind::Deref(reference) = &target.kind else {
            return None;
        };
        if self.either_reference(&reference.ty) {
            return Some(reference);
        }
        (held_value(&reference.ty) != &reference.ty)
            .then(|| self.written_reference(reference))
            .flatten()
    }

    /// Whether `ty` is a type parameter or an associated type that stands for an iterator or a
    /// hasher.
    fn held_stepped(&self, ty: &Type) -> bool {
        if let Type::Projection {
            trait_ref,
            associated: AssociatedTypeId::Std(StdAssociatedType::IntoIter),
        } = ty
            && trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator)
        {
            return true;
        }
        // One by a bound of the function's, or by what its trait declares of the associated type
        // (`type Bytes: Iterator`).
        matches!(ty, Type::Parameter(_) | Type::Projection { .. })
            && (self
                .bounds
                .borrow()
                .iter()
                .any(|bound| stepped(bound.trait_id) && bound.self_ty == *ty)
                || self.declared_stepped(ty))
    }

    /// Whether `ty` is an associated type of a trait of the crate's that its declaration bounds
    /// by `Iterator` or `Hasher`.
    fn declared_stepped(&self, ty: &Type) -> bool {
        let Type::Projection {
            trait_ref,
            associated,
        } = ty
        else {
            return false;
        };
        self.index
            .user_trait(trait_ref.trait_id)
            .and_then(|declaration| {
                declaration
                    .associated_types
                    .iter()
                    .find(|declared| declared.id == *associated)
            })
            .is_some_and(|declared| declared.bounds.iter().any(|bound| stepped(bound.trait_id)))
    }
}
