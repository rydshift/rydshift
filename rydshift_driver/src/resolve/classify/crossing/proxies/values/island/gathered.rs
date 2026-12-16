//! Where the island's module of island values gathers what it is written from: the functions the
//! program's has, and the text written into each module.

use std::collections::BTreeMap;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::TyCtxt;

use super::super::super::path_named;
use super::super::is_values_module;

/// The functions of the module of island values, by their names.
pub(super) fn functions(tcx: TyCtxt<'_>) -> BTreeMap<String, LocalDefId> {
    tcx.hir_crate_items(())
        .definitions()
        .filter(|def| tcx.def_kind(*def) == DefKind::Fn)
        .filter(|def| {
            tcx.opt_local_parent(*def)
                .is_some_and(|parent| is_values_module(tcx, parent))
        })
        .map(|def| (tcx.item_name(def.to_def_id()).to_string(), def))
        .collect()
}

/// The text what is written in `home` is gathered in: `root`'s where it is none.
pub(super) fn written_in<'text>(
    tcx: TyCtxt<'_>,
    root: &'text mut String,
    homed: &'text mut BTreeMap<String, (LocalDefId, String)>,
    home: Option<LocalDefId>,
) -> &'text mut String {
    match home {
        None => root,
        Some(home) => {
            &mut homed
                .entry(path_named(tcx, home.to_def_id()))
                .or_insert_with(|| (home, String::new()))
                .1
        }
    }
}
