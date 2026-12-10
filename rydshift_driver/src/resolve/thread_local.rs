//! `thread_local!`: a constant of the `LocalKey` it declares, whose body is the standard
//! library's expansion around the initializer. The IR has the key, as one item, and the
//! initializer, as its body; nothing else of the expansion is translated.

use rustc_data_structures::fx::FxHashMap;
use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::TyKind;
use rustc_span::sym;
use rydshift_ir::std_item::StdType;

use super::Resolver;
use super::paths::std_path;

/// Where an item or a body is in a `thread_local!`. What is written in the initializer is the
/// program's, as what is written in any body is, and is none of these.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(in crate::resolve) enum ThreadLocalPart {
    /// The key's constant, whose value each thread makes with `initializer`.
    Key { initializer: LocalDefId },
    /// The item whose body is a key's initializer.
    Initializer,
    /// The rest of the expansion around the initializer: the standard library's storage of
    /// each thread's value, which is no part of the program.
    Expansion,
}

impl Resolver<'_> {
    /// Where `def` is in a `thread_local!`, when it is a part of one.
    pub(in crate::resolve) fn thread_local_part(&self, def: LocalDefId) -> Option<ThreadLocalPart> {
        if let Some(initializer) = self.thread_local_initializer(def) {
            return Some(ThreadLocalPart::Key { initializer });
        }
        let mut current = def;
        while let Some(parent) = self.tcx.opt_local_parent(current) {
            if let Some(initializer) = self.thread_local_initializer(parent) {
                return if current == initializer {
                    (current == def).then_some(ThreadLocalPart::Initializer)
                } else {
                    Some(ThreadLocalPart::Expansion)
                };
            }
            current = parent;
        }
        None
    }

    /// The item whose body is the initializer of `key`, when `key` is the constant of a
    /// `thread_local!`: one of a `LocalKey`, which only the macro makes, whose body declares the
    /// constant or the function the standard library's expansion writes the initializer into.
    fn thread_local_initializer(&self, key: LocalDefId) -> Option<LocalDefId> {
        let index = self
            .caches
            .thread_local_initializers
            .get_or_init(|| self.index_thread_locals());
        index.get(&key).copied()
    }

    fn index_thread_locals(&self) -> FxHashMap<LocalDefId, LocalDefId> {
        let tcx = self.tcx;
        let mut by_parent: FxHashMap<LocalDefId, LocalDefId> = FxHashMap::default();
        for item in tcx.hir_crate_items(()).free_items() {
            let def = item.owner_id.def_id;
            if !matches!(tcx.def_kind(def), DefKind::Const | DefKind::Fn) {
                continue;
            }
            let Some(parent) = tcx.opt_local_parent(def) else {
                continue;
            };
            if tcx.def_kind(parent) != DefKind::Const || by_parent.contains_key(&parent) {
                continue;
            }
            let from_std = tcx
                .def_span(def)
                .ctxt()
                .outer_expn_data()
                .macro_def_id
                .is_some_and(|expanded| tcx.crate_name(expanded.krate) == sym::std);
            if !from_std {
                continue;
            }
            let TyKind::Adt(adt, _) = tcx
                .type_of(parent)
                .instantiate_identity()
                .skip_normalization()
                .kind()
            else {
                continue;
            };
            if StdType::parse(&std_path(tcx, adt.did())) == Some(StdType::LocalKey) {
                by_parent.insert(parent, def);
            }
        }
        by_parent
    }
}
