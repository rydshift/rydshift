//! What each module of the crate re-exports, as `pub use` and `pub extern crate` write it. A
//! module re-exported is a module of its own at its path here, which gives what the module it
//! stands for does: one of the crate's whole, and one of a linked crate item by item, since only
//! what is reached of that crate is generated.

use rustc_hir::def::{DefKind, Res};
use rustc_hir::def_id::{DefId, LocalDefId};
use rustc_middle::middle::resolve::{ModChild, Reexport as Through};
use rustc_span::{Span, kw};
use rydshift_ir::reexport::{Reexport, Reexports};
use rydshift_ir::symbol::{ModuleId, SymbolId};
use rydshift_ir::{Module, Origin};

use super::classify::crossing::proxies::values::is_values_module_of_any;
use super::declared::module_path;
use super::{Resolver, local_crate_key};

/// How a module names what it re-exports: what cannot be translated is an error where it is
/// named, and left out where a module is re-exported with all it holds.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Named {
    Itself,
    WithOthers,
}

/// The modules made for those re-exported.
struct Standing<'resolver, 'tcx> {
    resolver: &'resolver Resolver<'tcx>,
    made: Vec<Module>,
    /// The index of the next module made.
    next: usize,
    /// The modules whose contents are being read, outermost first: one re-exported inside
    /// itself is another path of itself.
    above: Vec<(DefId, ModuleId)>,
}

impl<'tcx> Resolver<'tcx> {
    /// Gives each of `modules`, resolved of `module_defs`, what it re-exports, and adds the
    /// modules that stand for those re-exported. Only a library that others import by its own
    /// paths has any: a dependency's items are imported from where they are, and a binary's by
    /// nothing.
    pub(super) fn resolve_reexports(
        &self,
        module_defs: &[LocalDefId],
        modules: &mut Vec<Module>,
        origin: &Origin,
    ) {
        if matches!(origin, Origin::Dependency { .. }) || self.tcx.entry_fn(()).is_some() {
            return;
        }
        let mut standing = Standing {
            resolver: self,
            made: Vec::new(),
            next: module_defs.len(),
            above: Vec::new(),
        };
        let visibilities = self.tcx.effective_visibilities(());
        for def in module_defs {
            let Some(id) = self.module_of(*def) else {
                continue;
            };
            if !visibilities.is_exported(*def) {
                continue;
            }
            let Some(module) = modules.iter_mut().find(|module| module.id == id) else {
                continue;
            };
            standing.above =
                std::iter::successors(Some(*def), |current| self.tcx.opt_local_parent(*current))
                    .filter_map(|ancestor| Some((ancestor.to_def_id(), self.module_of(ancestor)?)))
                    .collect();
            standing.above.reverse();
            module.reexports = Reexports::Items(standing.items_of(
                def.to_def_id(),
                &module_path(self.tcx, *def),
                None,
            ));
        }
        modules.append(&mut standing.made);
    }

    /// What a module gives under its own path, of this crate or of one it links.
    fn children(&self, module: DefId) -> &'tcx [ModChild] {
        match module.as_local() {
            Some(local) => self.tcx.module_children_local(local),
            None => self.tcx.module_children(module),
        }
    }

    /// The public functions and constants of the own impls of `ty`, a type of a linked crate,
    /// that are translated.
    fn public_members(&self, ty: DefId) -> Vec<SymbolId> {
        if !matches!(
            self.tcx.def_kind(ty),
            DefKind::Struct | DefKind::Enum | DefKind::Union
        ) {
            return Vec::new();
        }
        self.tcx
            .inherent_impls(ty)
            .iter()
            .flat_map(|implementation| {
                self.tcx
                    .associated_items(*implementation)
                    .in_definition_order()
            })
            .filter(|member| self.tcx.visibility(member.def_id).is_public())
            .filter_map(|member| self.symbol_of(member.def_id))
            .filter(|symbol| {
                !self.is_linked_failure(*symbol) && !self.is_linked_island_only(*symbol)
            })
            .collect()
    }
}

impl<'tcx> Standing<'_, 'tcx> {
    /// The items `module`, whose path here is `path`, re-exports, with a module made for each
    /// module it does. `within` is the `pub use` that gives `module` itself, where the module is
    /// one re-exported: everything of a linked crate's is then a re-export.
    fn items_of(&mut self, module: DefId, path: &[String], within: Option<Span>) -> Vec<Reexport> {
        let mut items = Vec::new();
        for child in self.resolver.children(module) {
            let declared_here = within.is_none() && child.reexport_chain.is_empty();
            if declared_here || !child.vis.is_public() || child.ident.name == kw::Underscore {
                continue;
            }
            let Res::Def(kind, target) = child.res else {
                continue;
            };
            let span = within.unwrap_or_else(|| self.written(child));
            let name = child.ident.name.to_string();
            match kind {
                // The island values of a linked crate are the driver's, not what it declares.
                DefKind::Mod if is_values_module_of_any(self.resolver.tcx, target) => {}
                DefKind::Mod => {
                    let path: Vec<String> = path.iter().cloned().chain([name]).collect();
                    self.stand_for(target, path, span);
                }
                DefKind::Struct
                | DefKind::Enum
                | DefKind::Union
                | DefKind::Trait
                | DefKind::TyAlias
                | DefKind::Fn
                | DefKind::Const
                | DefKind::Static { .. } => {
                    let named = match (within, child.reexport_chain.first()) {
                        (Some(_), _) | (None, Some(Through::Glob(_))) => Named::WithOthers,
                        (None, _) => Named::Itself,
                    };
                    items.extend(self.item(target, name, named, span));
                }
                // A variant is a value of its type, a constructor the type's, and a macro is
                // expanded where it is named.
                _ => {}
            }
        }
        items
    }

    /// The item `target` under `name`: none where no crate of the program's declares it, as the
    /// standard library's, which the runtime gives.
    fn item(&self, target: DefId, name: String, named: Named, span: Span) -> Option<Reexport> {
        let resolver = self.resolver;
        let item = resolver.symbol_of(target)?;
        if resolver.is_linked_failure(item) || resolver.is_linked_island_only(item) {
            if named == Named::Itself {
                resolver.reject_reexport(item, target, span);
            }
            return None;
        }
        // An item of the crate's set aside, and no island, is refused where it is declared.
        if resolver.is_set_aside(target) && resolver.island(target).is_none() {
            return None;
        }
        Some(Reexport {
            name,
            item,
            members: resolver.public_members(target),
            span: resolver.span(span),
        })
    }

    /// Makes the module at `path` that stands for `target`, and those for the modules in it.
    fn stand_for(&mut self, target: DefId, path: Vec<String>, span: Span) {
        let above = self.above.iter().find(|(module, _)| *module == target);
        if let Some((_, whole)) = above {
            let whole = *whole;
            self.make(path, Reexports::Whole(whole));
            return;
        }
        let Some(local) = target.as_local() else {
            let id = self.reserve();
            let before = self.made.len();
            self.above.push((target, id));
            let items = self.items_of(target, &path, Some(span));
            self.above.pop();
            // One that gives nothing of the program's, as a module of macros, has no module.
            if !items.is_empty() || self.made.len() > before {
                self.made.push(empty(id, path, Reexports::Items(items)));
            }
            return;
        };
        let Some(whole) = self.resolver.module_of(local) else {
            return;
        };
        self.make(path.clone(), Reexports::Whole(whole));
        self.above.push((target, whole));
        for child in self.resolver.tcx.module_children_local(local) {
            if child.vis.is_public()
                && let Res::Def(DefKind::Mod, inner) = child.res
            {
                let path = path.iter().cloned().chain([child.ident.name.to_string()]);
                self.stand_for(inner, path.collect(), span);
            }
        }
        self.above.pop();
    }

    fn reserve(&mut self) -> ModuleId {
        let index = self.next;
        self.next = self.next.saturating_add(1);
        ModuleId {
            krate: local_crate_key(self.resolver.tcx),
            index,
        }
    }

    fn make(&mut self, path: Vec<String>, reexports: Reexports) {
        let id = self.reserve();
        self.made.push(empty(id, path, reexports));
    }

    /// Where the `pub use` that gives `child` is.
    fn written(&self, child: &ModChild) -> Span {
        child
            .reexport_chain
            .first()
            .and_then(|through| through.id())
            .map_or(child.ident.span, |id| self.resolver.tcx.def_span(id))
    }
}

/// The module at `path` that declares nothing of its own.
fn empty(id: ModuleId, path: Vec<String>, reexports: Reexports) -> Module {
    Module {
        id,
        path,
        items: Vec::new(),
        computed: Vec::new(),
        reexports,
    }
}
