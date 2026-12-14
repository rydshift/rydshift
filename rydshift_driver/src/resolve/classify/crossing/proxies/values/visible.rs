//! The paths the code the driver writes at the crate's root names items by. rustc prints an
//! item of the crate by where it is defined, which a module private to its parent hides from
//! the root even where the item is re-exported past it, as `serde`'s `private::Content` is.

use std::collections::VecDeque;

use rustc_data_structures::fx::{FxHashMap, FxHashSet};
use rustc_hir::def::{DefKind, Res};
use rustc_hir::def_id::{CRATE_DEF_ID, CRATE_DEF_INDEX, DefId, LocalDefId};
use rustc_middle::ty::{self, Ty, TyCtxt, TypeSuperVisitable, TypeVisitable};
use rustc_span::kw;
use rydshift_ir::island::renamed::Renamed;

use super::super::path_named;

/// The items of the crate a module reaches, each by the first path it reaches it by from the root.
pub(in crate::resolve) struct Visible {
    paths: FxHashMap<DefId, String>,
    /// Each item whose definition's path the root cannot follow, and the path it can.
    renamed: Renamed,
}

impl Visible {
    pub(in crate::resolve) fn of(tcx: TyCtxt<'_>) -> Visible {
        Visible::from_module(tcx, CRATE_DEF_ID)
    }

    /// What `module` reaches, which sees more of the modules it is inside than the root does.
    pub(in crate::resolve) fn from_module(tcx: TyCtxt<'_>, module: LocalDefId) -> Visible {
        let from = module.to_def_id();
        // The root is `crate`, however else it is reached: `extern crate self as name;` makes
        // it a child of its own, by a path no shorter.
        let mut paths = FxHashMap::from_iter([(CRATE_DEF_ID.to_def_id(), "crate".to_owned())]);
        let mut seen: FxHashSet<LocalDefId> = FxHashSet::from_iter([CRATE_DEF_ID]);
        let mut modules = VecDeque::from([(CRATE_DEF_ID, "crate".to_owned())]);
        while let Some((module, path)) = modules.pop_front() {
            for child in tcx.module_children_local(module) {
                let Res::Def(kind, def) = child.res else {
                    continue;
                };
                // A macro is named by no written path, and an exported one is at the root under
                // its module's path, which an item of that module named the same shares.
                if matches!(kind, DefKind::Macro(_)) {
                    continue;
                }
                if child.ident.name == kw::Underscore || !child.vis.is_accessible_from(from, tcx) {
                    continue;
                }
                let reached = format!("{path}::{}", child.ident.name);
                if kind == DefKind::Mod
                    && let Some(local) = def.as_local()
                    && seen.insert(local)
                {
                    modules.push_back((local, reached.clone()));
                }
                paths.entry(def).or_insert(reached);
            }
        }
        let renamed = Renamed::new(
            paths
                .iter()
                .filter(|(def, _)| def.is_local())
                .map(|(def, path)| (path_named(tcx, *def), path.clone()))
                .filter(|(defined, path)| defined != path)
                .collect(),
        );
        Visible { paths, renamed }
    }

    /// Whether the root can name `def`: an item of the crate it reaches, or of another crate
    /// that crate's root reaches.
    pub(in crate::resolve) fn nameable(&self, tcx: TyCtxt<'_>, def: DefId) -> bool {
        if def.is_local() {
            return self.paths.contains_key(&def);
        }
        let parents = tcx.visible_parent_map(());
        let mut current = def;
        loop {
            if current.index == CRATE_DEF_INDEX {
                return true;
            }
            match parents.get(&current) {
                Some(parent) => current = *parent,
                None => return false,
            }
        }
    }

    /// The first item `value` names that the root cannot name.
    pub(in crate::resolve) fn unnameable<'tcx>(
        &self,
        tcx: TyCtxt<'tcx>,
        value: impl TypeVisitable<TyCtxt<'tcx>>,
    ) -> Option<DefId> {
        let mut found = None;
        let mut visitor = Named {
            tcx,
            visible: self,
            found: &mut found,
        };
        let _ = value.visit_with(&mut visitor).is_break();
        found
    }

    /// `text` with each item of the crate written by a path the root can follow.
    pub(in crate::resolve) fn renamed(&self, text: &str) -> String {
        self.renamed.applied(text)
    }

    /// The paths it renames, for the code the island's build writes.
    pub(in crate::resolve) fn renaming(&self) -> Renamed {
        self.renamed.clone()
    }
}

/// Finds the first item a value names that the root cannot.
struct Named<'visible, 'tcx> {
    tcx: TyCtxt<'tcx>,
    visible: &'visible Visible,
    found: &'visible mut Option<DefId>,
}

impl<'tcx> ty::TypeVisitor<TyCtxt<'tcx>> for Named<'_, 'tcx> {
    type Result = std::ops::ControlFlow<()>;

    fn visit_ty(&mut self, ty: Ty<'tcx>) -> Self::Result {
        let named = match ty.kind() {
            ty::Adt(adt, _) => Some(adt.did()),
            ty::Foreign(def) => Some(*def),
            ty::Dynamic(predicates, ..) => predicates.principal_def_id(),
            _ => None,
        };
        if let Some(def) = named
            && !self.visible.nameable(self.tcx, def)
        {
            *self.found = Some(def);
            return std::ops::ControlFlow::Break(());
        }
        ty.super_visit_with(self)
    }
}
