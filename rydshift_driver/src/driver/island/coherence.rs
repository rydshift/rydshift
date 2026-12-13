//! The impls of the byte codec an island's crate writes for a type of one linked crate and the
//! codec of another, where neither links the other. Rust gives such an impl no crate to be in,
//! so that no two crates write it differently. Every crate writes the codec of a type the same
//! way, so each may write it, and one of those a program holds is the one it uses.

use rustc_hir::def_id::{CrateNum, DefId, LocalDefId};
use rustc_interface::DEFAULT_QUERY_PROVIDERS;
use rustc_interface::interface::Config;
use rustc_middle::ty::TyCtxt;
use rustc_middle::ty::fast_reject::{SimplifiedType, TreatParams, simplify_type};
use rustc_span::ErrorGuaranteed;
use rydshift_ir::island::shim::WIRE_MODULE;

/// Has the session of `config` take such impls.
pub(super) fn take_codecs(config: &mut Config) {
    config.override_queries = Some(|_, providers| {
        providers.queries.orphan_check_impl = orphan_check_impl;
        providers.extern_queries.implementations_of_trait = implementations_of_trait;
    });
}

fn orphan_check_impl(tcx: TyCtxt<'_>, implementation: LocalDefId) -> Result<(), ErrorGuaranteed> {
    let of = tcx.impl_trait_header(implementation).trait_ref;
    if is_codec(tcx, of.skip_binder().def_id) {
        return Ok(());
    }
    (DEFAULT_QUERY_PROVIDERS.queries.orphan_check_impl)(tcx, implementation)
}

/// The impls of a trait in a linked crate, without the codecs another crate of the session has
/// of the same type: the crate compiled, or a linked one before it in their order.
fn implementations_of_trait<'tcx>(
    tcx: TyCtxt<'tcx>,
    (krate, of): (CrateNum, DefId),
) -> &'tcx [(DefId, Option<SimplifiedType>)] {
    let provided = DEFAULT_QUERY_PROVIDERS
        .extern_queries
        .implementations_of_trait;
    let found = provided(tcx, (krate, of));
    if of.krate == krate || found.is_empty() || !is_codec(tcx, of) {
        return found;
    }
    let repeated = |ty: SimplifiedType| {
        // The crate of the type writes its codec once.
        ty.def().is_some_and(|ty| ty.krate != krate)
            && (written_here(tcx, of, ty)
                || tcx
                    .crates(())
                    .iter()
                    .take_while(|earlier| **earlier != krate)
                    .any(|earlier| {
                        provided(tcx, (*earlier, of))
                            .iter()
                            .any(|(_, other)| *other == Some(ty))
                    }))
    };
    tcx.arena.alloc_from_iter(
        found
            .iter()
            .filter(|(_, ty)| !ty.is_some_and(repeated))
            .copied(),
    )
}

/// Whether the crate compiled implements the trait `of` for `ty`.
fn written_here(tcx: TyCtxt<'_>, of: DefId, ty: SimplifiedType) -> bool {
    tcx.local_trait_impls(of).iter().any(|implementation| {
        let implemented = tcx
            .type_of(*implementation)
            .instantiate_identity()
            .skip_normalization();
        simplify_type(tcx, implemented, TreatParams::InstantiateWithInfer) == Some(ty)
    })
}

/// Whether `of` is a trait of the byte codec written into a crate.
fn is_codec(tcx: TyCtxt<'_>, of: DefId) -> bool {
    let mut module = of;
    while let Some(parent) = tcx.opt_parent(module) {
        if parent.is_crate_root() {
            return tcx.item_name(module).as_str() == WIRE_MODULE;
        }
        module = parent;
    }
    false
}
