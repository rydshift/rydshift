//! Whether the Swift conformer of an impl that conforms to a protocol itself needs reference
//! identity.

use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::{GenericArgs, Ty, TyKind, TypingEnv};
use rydshift_ir::call::ConstArgument;
use rydshift_ir::host::swift::conformance::ConformanceKind;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::Type;

use crate::resolve::Resolver;
use crate::resolve::paths::std_path;

impl<'tcx> Resolver<'tcx> {
    /// Whether the direct Swift conformer of `impl_id` needs reference identity because its Rust
    /// value has drop glue or can change behind a shared reference.
    pub(in crate::resolve) fn boxed_conformer(&self, impl_id: LocalDefId) -> bool {
        let tcx = self.tcx;
        let direct = tcx.impl_opt_trait_ref(impl_id).is_some_and(|trait_ref| {
            matches!(
                self.conformance_of(trait_ref.skip_binder().def_id),
                Some((_, ConformanceKind::Direct))
            )
        });
        if !direct || self.is_platform_conformance(impl_id) {
            return false;
        }
        let typing_env = TypingEnv::post_analysis(tcx, impl_id);
        let self_ty = self.with_conformers_met(impl_id);
        // The impl's type and generics are its own, whichever item asks.
        let _declaration = self.declaring(impl_id.to_def_id());
        let generics = self.generics(impl_id.to_def_id());
        let resolved = self.resolve_type(
            tcx.type_of(impl_id)
                .instantiate_identity()
                .skip_normalization(),
            tcx.def_span(impl_id),
        );
        // The type itself, for every value of each of its parameters: its type arguments are the
        // impl's own in order, and its const arguments distinct parameters.
        let own = matches!(&resolved, Type::Adt(_, arguments, constants)
            if arguments.len() == generics.params.len()
                && generics.params.iter().zip(arguments).all(|(declared, given)| {
                    matches!(given, Type::Parameter(id) if *id == declared.id)
                })
                && ConstArgument::distinct_parameters(constants));
        let implemented = tcx
            .impl_opt_trait_ref(impl_id)
            .map(|trait_ref| trait_ref.skip_binder().def_id);
        let boxed_for_bound = tcx
            .param_env(impl_id)
            .caller_bounds()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause))
            .any(|clause| {
                if Some(clause.def_id()) == implemented
                    || matches!(
                        self.conformance_of(clause.def_id()),
                        Some((_, ConformanceKind::Direct))
                    )
                {
                    return false;
                }
                !StdTrait::parse(&std_path(tcx, clause.def_id()))
                    .is_some_and(|std_trait| std_trait.is_marker())
            });
        self_ty.needs_drop(tcx, typing_env)
            || !self_ty.is_freeze(tcx, typing_env)
            || !own
            || boxed_for_bound
    }

    /// The type of the impl `impl_id`, with each of the impl's type parameters that a protocol a
    /// type conforms to itself bounds made `()`: what that bound already holds to having no drop
    /// glue and changing behind no shared reference.
    fn with_conformers_met(&self, impl_id: LocalDefId) -> Ty<'tcx> {
        let tcx = self.tcx;
        let bounded: Vec<u32> = tcx
            .param_env(impl_id)
            .caller_bounds()
            .filter_map(|clause| clause.as_trait_clause())
            .map(|clause| tcx.instantiate_bound_regions_with_erased(clause))
            .filter(|clause| {
                matches!(
                    self.conformance_of(clause.def_id()),
                    Some((_, ConformanceKind::Direct))
                )
            })
            .filter_map(|clause| match clause.self_ty().kind() {
                TyKind::Param(param) => Some(param.index),
                _ => None,
            })
            .collect();
        let identity = GenericArgs::identity_for_item(tcx, impl_id);
        let args = tcx.mk_args_from_iter(identity.iter().map(|argument| {
            match argument.as_type().map(|ty| *ty.kind()) {
                Some(TyKind::Param(param)) if bounded.contains(&param.index) => {
                    tcx.types.unit.into()
                }
                _ => argument,
            }
        }));
        tcx.type_of(impl_id)
            .instantiate(tcx, args)
            .skip_normalization()
    }
}
