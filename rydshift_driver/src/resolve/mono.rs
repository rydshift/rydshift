//! The instances rustc monomorphizes of the crate's generic code.

use rustc_hir::def_id::DefId;
use rustc_middle::mono::MonoItem;
use rustc_middle::ty::{GenericArgsRef, TyCtxt};

/// The arguments of each instance rustc makes of `root`, an item a body is checked in: its own
/// arguments of those of each function it monomorphizes that is written in it, closures among
/// them.
pub(in crate::resolve) fn root_instances<'tcx>(
    tcx: TyCtxt<'tcx>,
    root: DefId,
) -> Vec<GenericArgsRef<'tcx>> {
    // rustc's monomorphization stops the session at an error already reported, which the build
    // fails of anyway.
    if tcx.dcx().has_errors().is_some() {
        return Vec::new();
    }
    let count = tcx.generics_of(root).count();
    let mut found: Vec<GenericArgsRef<'tcx>> = Vec::new();
    for unit in tcx.collect_and_partition_mono_items(()).codegen_units {
        for item in unit.items().keys() {
            let MonoItem::Fn(instance) = item else {
                continue;
            };
            if tcx.typeck_root_def_id(instance.def_id()) != root {
                continue;
            }
            let Some(own) = instance.args.get(..count) else {
                continue;
            };
            let own = tcx.mk_args(own);
            if !found.contains(&own) {
                found.push(own);
            }
        }
    }
    found
}
