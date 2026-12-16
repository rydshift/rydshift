//! How many functions of each signature the program may hand an island as function pointers,
//! which is how many trampolines the island makes of that signature: each pointer is made of a
//! function or a closure where code reifies one, at each instance of the code that does
//! (`rydshift_ir::island::shim::trampolines`).

use std::collections::BTreeMap;

use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::mir::{CastKind, Rvalue, StatementKind};
use rustc_middle::ty::adjustment::PointerCoercion;
use rustc_middle::ty::{EarlyBinder, InstanceKind, Ty, TypeVisitableExt, TypingEnv, Unnormalized};

use super::crossing::proxies::adapters::functions::pointer_key;
use crate::resolve::Resolver;

/// The number of functions of each signature, by its key, that the program may make pointers of:
/// those `reified` makes in the crate's bodies, and those the instances the crate makes of a
/// linked crate's generic code make.
pub(super) fn trampoline_counts<'tcx>(
    resolver: &Resolver<'tcx>,
    reified: &[(LocalDefId, Ty<'tcx>)],
) -> BTreeMap<String, u64> {
    let tcx = resolver.tcx;
    let mut counts: BTreeMap<String, u64> = BTreeMap::new();
    let mut count = |ty: Ty<'tcx>| {
        let entry = counts.entry(pointer_key(tcx, ty)).or_default();
        *entry = entry.saturating_add(1);
    };
    for (def, ty) in reified {
        if !ty.has_param() {
            count(*ty);
            continue;
        }
        // Generic code makes one of each instance of it.
        let root = tcx.typeck_root_def_id(def.to_def_id());
        for made in resolver.made_instances(root) {
            count(at_instance(resolver, *ty, made.arguments));
        }
    }
    for (root, made) in resolver.linked_generic_instances() {
        for ty in linked_reified(resolver, root) {
            for arguments in &made {
                count(at_instance(resolver, ty, arguments));
            }
        }
    }
    counts
}

/// `ty`, of a function's own parameters, at an instance's `arguments`.
fn at_instance<'tcx>(
    resolver: &Resolver<'tcx>,
    ty: Ty<'tcx>,
    arguments: rustc_middle::ty::GenericArgsRef<'tcx>,
) -> Ty<'tcx> {
    let tcx = resolver.tcx;
    let made = EarlyBinder::bind(tcx, ty)
        .instantiate(tcx, arguments)
        .skip_normalization();
    tcx.try_normalize_erasing_regions(
        TypingEnv::fully_monomorphized(),
        Unnormalized::new_wip(made),
    )
    .unwrap_or(made)
}

/// The type of each function pointer the generic code of a linked crate's `root` makes, which
/// names the function's parameters: read of its MIR, as its THIR is the linked crate's.
fn linked_reified<'tcx>(resolver: &Resolver<'tcx>, root: DefId) -> Vec<Ty<'tcx>> {
    let tcx = resolver.tcx;
    if !tcx.is_mir_available(root) {
        return Vec::new();
    }
    let body = tcx.instance_mir(InstanceKind::Item(root));
    body.basic_blocks
        .iter()
        .flat_map(|block| &block.statements)
        .filter_map(|statement| match &statement.kind {
            StatementKind::Assign(assigned) => match &assigned.1 {
                Rvalue::Cast(
                    CastKind::PointerCoercion(
                        PointerCoercion::ReifyFnPointer(_) | PointerCoercion::ClosureFnPointer(_),
                        _,
                    ),
                    _,
                    target,
                ) if target.has_param() => Some(*target),
                _ => None,
            },
            _ => None,
        })
        .collect()
}
