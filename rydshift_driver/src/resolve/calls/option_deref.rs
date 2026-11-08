//! What `Option::as_deref` and `as_deref_mut` dereference the value they hold through.

use rustc_middle::ty::{GenericArgsRef, Ty, TyKind};
use rustc_span::Span;
use rydshift_ir::call::Proof;
use rydshift_ir::std_item::option_result::OptionResultFunction;
use rydshift_ir::std_item::{StdTrait, StdType};

use super::super::body::BodyResolver;
use super::super::paths::{is_text_cow, std_path};

/// Whether a reference to `ty` is what it dereferences to in the IR, so a dereference changes
/// nothing.
fn deref_is_erased<'tcx>(resolver: &BodyResolver<'_, 'tcx>, ty: Ty<'tcx>) -> bool {
    match ty.kind() {
        TyKind::Ref(..) => true,
        // `Cow<str>` is a `String` in the IR.
        TyKind::Adt(adt, _) => {
            is_text_cow(resolver.resolver.tcx, ty)
                || matches!(
                    StdType::parse(&std_path(resolver.resolver.tcx, adt.did())),
                    Some(StdType::String | StdType::Vec | StdType::Box | StdType::Rc)
                )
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
            Some(held) if deref_is_erased(self, held) => Vec::new(),
            // Every other payload reaches the impl method resolution selected. The standard
            // method's own bound guarantees the proof exists.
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
