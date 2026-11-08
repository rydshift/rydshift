//! What `Option::as_deref` and `as_deref_mut` dereference the value they hold through.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::super::body::BodyResolver;
use super::super::paths::{is_cow, std_path};

/// Whether the back ends know how `ty` dereferences without an impl record.
fn deref_is_standard<'tcx>(resolver: &BodyResolver<'_, 'tcx>, ty: Ty<'tcx>) -> bool {
    match ty.kind() {
        TyKind::Ref(..) => true,
        TyKind::Adt(adt, arguments) => {
            let std_type = StdType::parse(&std_path(resolver.resolver.tcx, adt.did()));
            matches!(
                std_type,
                Some(
                    StdType::String
                        | StdType::Vec
                        | StdType::Box
                        | StdType::Rc
                        | StdType::Ref
                        | StdType::RefMut
                        | StdType::MutexGuard
                        | StdType::RwLockReadGuard
                        | StdType::RwLockWriteGuard
                        | StdType::PeekMut
                )
            ) || (std_type == Some(StdType::Pin)
                && arguments
                    .types()
                    .next()
                    .is_some_and(|pinned| deref_is_standard(resolver, pinned)))
        }
        _ => false,
    }
}

impl<'tcx> BodyResolver<'_, 'tcx> {
    /// The proofs `function` takes for the option's type argument in `generic_args`: none for
    /// a value that is what it dereferences to, and its `Deref` for a type of the crate or a
    /// type parameter.
    pub(super) fn option_deref_proofs(
        &self,
        function: OptionResultFunction,
        generic_args: GenericArgsRef<'tcx>,
        span: Span,
    ) -> Vec<Proof> {
        match generic_args.types().next() {
            Some(held) if deref_is_standard(self, held) => Vec::new(),
            // A type of the crate dereferences through its own `Deref`, a type parameter
            // through the record its bound hands it, and a `Cow` through the `ToOwned` of what
            // it borrows, which its `Deref` is bound by.
            Some(held)
                if function == OptionResultFunction::OptionAsDeref
                    && (matches!(held.kind(), TyKind::Adt(adt, _)
                        if self.resolver.is_user(adt.did()) || is_cow(self.resolver.tcx, adt.did()))
                        || matches!(held.kind(), TyKind::Param(_))) =>
            {
                vec![self.prove(StdTrait::Deref, held, &[], span)]
            }
            Some(held) => {
                let trait_id = if function == OptionResultFunction::OptionAsDerefMut {
                    StdTrait::DerefMut
                } else {
                    StdTrait::Deref
                };
                vec![self.prove(trait_id, held, &[], span)]
            }
            None => Vec::new(),
        }
    }
}
