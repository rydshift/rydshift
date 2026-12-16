//! The functions that cross by an adapter (`docs/whitepaper/generic-islands.md`): one that is
//! `async`, or that takes or gives a trait object, an `impl Trait`, a future or a function pointer,
//! alone or in an option, a result, a tuple, a box, a vector or an array. The program is analysed
//! with a body of the driver's, which calls an island function written beside it, of what crosses:
//! an object, a future or a function the program gives is a type parameter's, which the island
//! holds by a host proxy, and one the island gives is the entry of an island value.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use rustc_hir as hir;
use rustc_hir::def::{DefKind, Res};
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::ty::TyCtxt;
use rustc_span::{BytePos, Span};
use rydshift_ir::island::adapters::{Adapter, Adapters};
use rydshift_ir::island::classification::homes::Place;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::manifest::Injection;
use rydshift_ir::island::shim::values::{
    ADAPTED_PREFIX, CONST_ARM, FUNCTION_POINTER, ORIGINAL, ORIGINAL_ASYNC,
};
use rydshift_ir::symbol::SymbolId;

use super::super::super::home::file_of;
use super::printed;
use super::values::is_values_module_of_any;
use crate::resolve::Resolver;
use convert::Unwritten;
use halves::Halves;
pub(in crate::resolve::classify) use shapes::adapts;

mod constant;
mod convert;
mod delegating;
mod edits;
pub(in crate::resolve) mod functions;
mod halves;
pub(in crate::resolve) mod objects;
mod polls;
mod runtime;
mod shapes;
mod signature;

/// What the crate is analysed with for its functions that cross by an adapter, and what this
/// analysis found of them.
#[derive(Default)]
pub(in crate::resolve) struct Adapting {
    /// The adapters the crate is analysed with, and the functions that have none.
    pub(in crate::resolve) analysed: Adapters,
    /// The island's half of each, where its module is written.
    pub(in crate::resolve) injections: Vec<Injection>,
    /// The code of the module of island values the adapters stand on that is of no family, by its
    /// name: the program's, and the island's.
    pub(in crate::resolve) helpers: BTreeMap<String, Helper>,
    /// The families the adapters make island values of, which the program is analysed with
    /// whatever it calls.
    pub(in crate::resolve) families: BTreeSet<String>,
    /// The trait objects whose allocations cross, by their keys (`objects.rs`).
    pub(in crate::resolve) objects: BTreeMap<String, objects::SharedObject>,
}

/// Code of the module of island values an adapter stands on.
#[derive(Clone, Default)]
pub(in crate::resolve) struct Helper {
    pub(in crate::resolve) program: String,
    pub(in crate::resolve) island: String,
    /// The module its code is written in, where it is not the root (`values/homes.rs`).
    pub(in crate::resolve) home: Option<LocalDefId>,
    /// The unstable features of the standard library it uses.
    pub(in crate::resolve) features: BTreeSet<String>,
}

/// The number every analysis of the crate knows `def` by.
pub(in crate::resolve) fn number(tcx: TyCtxt<'_>, def: LocalDefId) -> u64 {
    tcx.def_path_hash(def.to_def_id()).local_hash().as_u64()
}

/// The name of the island function the adapter of the function `number` calls.
pub(in crate::resolve) fn half_name(number: u64) -> String {
    format!("{ADAPTED_PREFIX}{number:016x}")
}

/// Whether `def` is an island function an adapter calls.
pub(in crate::resolve) fn is_half(tcx: TyCtxt<'_>, def: DefId) -> bool {
    tcx.def_kind(def) == DefKind::Fn
        && tcx
            .opt_item_name(def)
            .is_some_and(|name| name.as_str().starts_with(ADAPTED_PREFIX))
}

/// Whether `def` is a function of the module of island values that `named` knows by its name.
fn is_helper(tcx: TyCtxt<'_>, def: DefId, named: impl Fn(&str) -> bool) -> bool {
    tcx.opt_item_name(def)
        .is_some_and(|item| named(item.as_str()))
        && tcx
            .opt_parent(def)
            .is_some_and(|parent| is_values_module_of_any(tcx, parent))
}

/// Whether `def` makes a function pointer of the closure it is handed.
pub(in crate::resolve) fn makes_function_pointer(tcx: TyCtxt<'_>, def: DefId) -> bool {
    is_helper(tcx, def, |name| name.starts_with(FUNCTION_POINTER))
}

/// Whether `def` is `const_eval_select`, which a `const fn` that crosses by an adapter selects
/// between its body and the island function's call with.
pub(in crate::resolve) fn is_const_eval_select(tcx: TyCtxt<'_>, def: DefId) -> bool {
    tcx.intrinsic(def)
        .is_some_and(|intrinsic| intrinsic.name == rustc_span::sym::const_eval_select)
}

/// Whether `def` takes the body an adapted function has in the crate.
pub(in crate::resolve) fn takes_original(tcx: TyCtxt<'_>, def: DefId) -> bool {
    is_helper(tcx, def, |name| name == ORIGINAL || name == ORIGINAL_ASYNC)
}

/// Whether the closure `def` is the body an adapted function has in the crate.
fn is_original(tcx: TyCtxt<'_>, def: LocalDefId) -> bool {
    if tcx.def_kind(def) != DefKind::Closure {
        return false;
    }
    let hir::Node::Expr(hir::Expr {
        kind: hir::ExprKind::Call(callee, _),
        ..
    }) = tcx.parent_hir_node(tcx.local_def_id_to_hir_id(def))
    else {
        return false;
    };
    let hir::ExprKind::Path(hir::QPath::Resolved(_, path)) = callee.kind else {
        return false;
    };
    matches!(path.res, Res::Def(_, taking) if takes_original(tcx, taking))
}

/// The `const fn` whose body in the crate `def` is, where it is one: a function beside it named
/// for it.
fn const_original(tcx: TyCtxt<'_>, def: LocalDefId) -> Option<LocalDefId> {
    if !matches!(tcx.def_kind(def), DefKind::Fn | DefKind::AssocFn) {
        return None;
    }
    let name = tcx.item_name(def.to_def_id());
    let adapted = name.as_str().strip_prefix(CONST_ARM)?;
    let parent = tcx.local_parent(def);
    let beside: Vec<LocalDefId> = match tcx.def_kind(parent) {
        DefKind::Impl { .. } => tcx
            .associated_item_def_ids(parent)
            .iter()
            .filter_map(|item| item.as_local())
            .collect(),
        _ => tcx
            .hir_module_items(tcx.parent_module_from_def_id(def))
            .definitions()
            .collect(),
    };
    beside.into_iter().find(|item| {
        *item != def
            && matches!(tcx.def_kind(*item), DefKind::Fn | DefKind::AssocFn)
            && tcx.is_const_fn(item.to_def_id())
            && tcx.item_name(item.to_def_id()).as_str() == adapted
    })
}

impl Resolver<'_> {
    /// The island function that stands for the body an adapted function has in the crate, where
    /// `def` is one: the closure it is kept in, or the function a `const fn`'s is.
    pub(in crate::resolve) fn original_of(&self, def: LocalDefId) -> Option<SymbolId> {
        let tcx = self.tcx;
        if self.island_values.borrow().adapting.analysed.is_empty() {
            return None;
        }
        if let Some(function) = const_original(tcx, def) {
            return self.half_of(function);
        }
        if self.runtime_of(def).is_some() {
            return self.half_of(def);
        }
        if !is_original(tcx, def) {
            return None;
        }
        let function = tcx.typeck_root_def_id(def.to_def_id()).as_local()?;
        self.half_of(function)
    }

    /// The function the program calls in place of the body of `function`, which a macro writes,
    /// where the crate is analysed with its adapter.
    pub(in crate::resolve) fn runtime_of(&self, function: LocalDefId) -> Option<DefId> {
        let tcx = self.tcx;
        if !matches!(tcx.def_kind(function), DefKind::Fn | DefKind::AssocFn)
            || self.island_values.borrow().adapting.analysed.is_empty()
        {
            return None;
        }
        let name = runtime::runtime_name(number(tcx, function));
        tcx.hir_crate_items(())
            .free_items()
            .map(|item| item.owner_id.def_id.to_def_id())
            .filter(|item| tcx.def_kind(*item) == DefKind::Fn)
            .find(|item| tcx.item_name(*item).as_str() == name)
    }

    /// The island function the adapter of `function` calls, where the crate is analysed with one.
    fn half_of(&self, function: LocalDefId) -> Option<SymbolId> {
        let name = half_name(number(self.tcx, function));
        self.tcx
            .hir_crate_items(())
            .free_items()
            .map(|item| item.owner_id.def_id)
            .filter(|item| is_half(self.tcx, item.to_def_id()))
            .find(|item| self.tcx.item_name(item.to_def_id()).as_str() == name)
            .and_then(|item| self.symbol_of(item.to_def_id()))
    }

    /// The island functions the crate's adapters call.
    pub(in crate::resolve::classify) fn halves(&self) -> BTreeSet<SymbolId> {
        self.tcx
            .hir_crate_items(())
            .free_items()
            .map(|item| item.owner_id.def_id.to_def_id())
            .filter(|item| is_half(self.tcx, *item))
            .filter_map(|item| self.symbol_of(item))
            .collect()
    }

    /// The island's half of each of those.
    pub(in crate::resolve::classify) fn adapter_injections(&self) -> Vec<Injection> {
        self.island_values.borrow().adapting.injections.clone()
    }

    /// The byte of `file` as it is on disk that `offset` is of it as it is analysed.
    pub fn byte_on_disk(&self, file: &Path, offset: u64) -> u64 {
        self.island_values
            .borrow()
            .adapting
            .analysed
            .original(file, offset)
    }

    /// The column of `position` in its file as it is on disk, counted from none. An adapter adds
    /// no line to a file before the last, so the line is the one analysed.
    pub(in crate::resolve::classify) fn column_on_disk(&self, position: BytePos) -> usize {
        let source_map = self.tcx.sess.source_map();
        let place = source_map.lookup_char_pos(position);
        let Some(file) = file_of(self.tcx, Span::with_root_ctxt(position, position)) else {
            return place.col.0;
        };
        let offset =
            |position: BytePos| u64::from(place.file.original_relative_byte_pos(position).0);
        let analysed = offset(position);
        let line = place
            .line
            .checked_sub(1)
            .and_then(|line| place.file.lines().get(line).copied())
            .map_or(0, |start| offset(place.file.absolute_position(start)));
        let on_disk = self
            .byte_on_disk(&file, analysed)
            .saturating_sub(self.byte_on_disk(&file, line));
        let added = analysed.saturating_sub(line).saturating_sub(on_disk);
        place
            .col
            .0
            .saturating_sub(usize::try_from(added).unwrap_or(usize::MAX))
    }

    /// Whether the crate is analysed with an adapter of `def`, or was found to have none: what
    /// its adapter would take or give cannot cross either.
    pub(in crate::resolve::classify) fn written_adapter(&self, def: LocalDefId) -> Option<Adapter> {
        self.island_values
            .borrow()
            .adapting
            .analysed
            .get(number(self.tcx, def))
            .cloned()
    }

    /// Finds again what the adapters the crate is analysed with stand on, `place` saying where
    /// a module is written.
    pub(in crate::resolve::classify) fn adapters_found(
        &self,
        place: &dyn Fn(LocalDefId) -> Result<Place, CannotCross>,
    ) {
        let tcx = self.tcx;
        // A trait object an earlier analysis shared crosses as itself, by no adapter.
        for (shares, object) in objects::shares_functions(tcx) {
            if let Err(reason) = halves::object_found(self, shares, object) {
                self.error_island(
                    tcx.def_span(shares),
                    format!(
                        "rydshift: the trait object `{}` an earlier analysis shared cannot be found again, as {reason}; this is a bug in rydshift",
                        printed(object)
                    ),
                );
            }
        }
        let written: BTreeSet<u64> = self
            .island_values
            .borrow()
            .adapting
            .analysed
            .written()
            .collect();
        if written.is_empty() {
            return;
        }
        let adapted: Vec<LocalDefId> = tcx
            .hir_crate_items(())
            .definitions()
            .filter(|def| matches!(tcx.def_kind(*def), DefKind::Fn | DefKind::AssocFn))
            .filter(|def| written.contains(&number(tcx, *def)))
            .collect();
        for def in adapted {
            // What was written of the function in an earlier analysis is written of it in each.
            let kept = match Halves::of(self, def, place) {
                Ok(halves) => halves.keep(self).map_err(Some),
                Err(Unwritten::Later) => Err(None),
                Err(Unwritten::Refused(reason)) => Err(Some(reason)),
            };
            if let Err(reason) = kept {
                let reason = reason.map_or_else(
                    || "the crate is analysed without what it stands on".to_owned(),
                    |reason| reason.to_string(),
                );
                self.error_island(
                    tcx.def_span(def),
                    format!(
                        "rydshift: the adapter `{}` was analysed with cannot be written again, as {reason}; this is a bug in rydshift",
                        tcx.item_name(def.to_def_id())
                    ),
                );
            }
        }
    }

    /// Writes an adapter of each of `functions`, and has none of those in `refused`, which are
    /// the island functions earlier ones call and why each cannot be one. Whether the crate has
    /// to be analysed again for them.
    pub(in crate::resolve) fn adapt(
        &self,
        functions: &BTreeSet<SymbolId>,
        refused: &BTreeMap<SymbolId, CannotCross>,
        place: &dyn Fn(LocalDefId) -> Result<Place, CannotCross>,
    ) -> bool {
        let tcx = self.tcx;
        let mut found = Vec::new();
        let mut later = false;
        for def in tcx.hir_crate_items(()).definitions() {
            if !matches!(tcx.def_kind(def), DefKind::Fn | DefKind::AssocFn) {
                continue;
            }
            let Some(symbol) = self.symbol_of(def.to_def_id()) else {
                continue;
            };
            // One the crate is analysed with already is written once.
            if functions.contains(&symbol) && self.written_adapter(def).is_none() {
                let adapter = match Halves::of(self, def, place) {
                    Ok(halves) => match halves.edits(self, def) {
                        Ok(edits) => match halves.keep(self) {
                            Ok(()) => Adapter::Written(edits),
                            Err(reason) => Adapter::Refused(reason),
                        },
                        Err(reason) => Adapter::Refused(reason),
                    },
                    Err(Unwritten::Later) => {
                        later = true;
                        continue;
                    }
                    Err(Unwritten::Refused(reason)) => Adapter::Refused(reason),
                };
                found.push((number(tcx, def), adapter));
            } else if let Some(reason) = refused.get(&symbol)
                && let Some(number) = tcx
                    .item_name(def.to_def_id())
                    .as_str()
                    .strip_prefix(ADAPTED_PREFIX)
                    .and_then(|digits| u64::from_str_radix(digits, 16).ok())
            {
                found.push((number, Adapter::Refused(reason.clone())));
            }
        }
        let again = later || !found.is_empty();
        let mut values = self.island_values.borrow_mut();
        for (number, adapter) in found {
            values.adapting.analysed.insert(number, adapter);
        }
        again
    }
}
