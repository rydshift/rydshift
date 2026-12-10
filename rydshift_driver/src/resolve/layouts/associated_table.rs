//! The instances of the templates of the proofs of an associated type's bounds in an impl, where
//! the type is generic over parameters of its own. A type there built of the impl's parameters
//! and of the type's own, which neither the impl's record nor a use of the bound knows whole, or
//! of the type's own that another crate's declaration requires of no use, is looked up in the
//! program's table by its parameters' identities (`associated.rs`). Its instances are those of
//! the uses of the type's bounds rustc's monomorphization reaches: each projection of the type a
//! monomorphized function's body names, at the function's arguments, through the impl rustc
//! selects for it.

use std::rc::Rc;

use rustc_data_structures::fx::FxHashSet;
use rustc_hir::def_id::{CRATE_DEF_ID, DefId};
use rustc_middle::mir::visit::{TyContext, Visitor};
use rustc_middle::traits::ImplSource;
use rustc_middle::ty::{
    self, EarlyBinder, GenericArgsRef, Instance, TraitRef, Ty, TypeVisitableExt, TypingEnv,
};
use rydshift_ir::symbol::SymbolId;

use super::identities::{Entries, Tabulated, Template};
use super::portable;
use crate::resolve::Resolver;

/// Every type a body names.
struct Named<'tcx>(Vec<Ty<'tcx>>);

impl<'tcx> Visitor<'tcx> for Named<'tcx> {
    fn visit_ty(&mut self, ty: Ty<'tcx>, _: TyContext) {
        self.0.push(ty);
    }
}

/// Precomputed declaration sets for `tabulate_uses`, built once per crate instead of per mono item.
pub(super) struct TabledDeclarations {
    own: FxHashSet<DefId>,
    linked: FxHashSet<SymbolId>,
}

impl TabledDeclarations {
    pub(super) fn is_empty(&self) -> bool {
        self.own.is_empty() && self.linked.is_empty()
    }
}

impl<'tcx> Resolver<'tcx> {
    pub(super) fn tabled_declarations(&self, own: &[Template<'tcx>]) -> TabledDeclarations {
        TabledDeclarations {
            own: own
                .iter()
                .filter_map(|template| template.associated)
                .collect(),
            linked: self
                .linked_templates
                .iter()
                .filter_map(|template| template.associated)
                .collect(),
        }
    }

    fn mir_projections_of(
        &self,
        def_id: DefId,
        instance_def: ty::InstanceKind<'tcx>,
    ) -> Rc<[(DefId, GenericArgsRef<'tcx>)]> {
        if let Some(cached) = self.caches.mir_projections.borrow().get(&def_id) {
            return Rc::clone(cached);
        }
        let mut named = Named(Vec::new());
        named.visit_body(self.tcx.instance_mir(instance_def));
        let mut seen: FxHashSet<(DefId, GenericArgsRef<'tcx>)> = FxHashSet::default();
        let mut found = Vec::new();
        for ty in named.0 {
            if !ty.has_aliases() {
                continue;
            }
            for part in ty.walk() {
                let Some(part) = part.as_type() else {
                    continue;
                };
                let ty::TyKind::Alias(_, alias) = part.kind() else {
                    continue;
                };
                let Some(declaration) = alias.kind.try_to_projection() else {
                    continue;
                };
                if seen.insert((declaration, alias.args)) {
                    found.push((declaration, alias.args));
                }
            }
        }
        let list: Rc<[(DefId, GenericArgsRef<'tcx>)]> = Rc::from(found);
        self.caches
            .mir_projections
            .borrow_mut()
            .insert(def_id, Rc::clone(&list));
        list
    }

    /// Adds rustc's identity of each instance of a template of the proof of an associated type's
    /// bound that a use of the bound in the body of `instance`, a monomorphized function, reaches,
    /// each use once by what it projects.
    pub(super) fn tabulate_uses(
        &self,
        own: &[Template<'tcx>],
        declarations: &TabledDeclarations,
        instance: Instance<'tcx>,
        tabulated: &mut FxHashSet<(DefId, GenericArgsRef<'tcx>)>,
        entries: &mut Entries,
    ) {
        let tcx = self.tcx;
        let ty::InstanceKind::Item(def_id) = instance.def else {
            return;
        };
        if !tcx.is_mir_available(def_id) {
            return;
        }
        let projections = self.mir_projections_of(def_id, instance.def);
        for &(declaration, alias_args) in projections.iter() {
            let tabled = declarations.own.contains(&declaration)
                || self
                    .symbol_of(declaration)
                    .is_some_and(|symbol| declarations.linked.contains(&symbol));
            if !tabled {
                continue;
            }
            // A projection rustc cannot normalize in the instance names no instance.
            let Ok(arguments) = instance.try_instantiate_mir_and_normalize_erasing_regions(
                tcx,
                TypingEnv::fully_monomorphized(),
                EarlyBinder::bind(tcx, alias_args),
            ) else {
                continue;
            };
            if arguments.has_param() || !tabulated.insert((declaration, arguments)) {
                continue;
            }
            self.tabulate_use(own, declaration, arguments, entries);
        }
    }

    /// Adds rustc's identity of the instance of each template of the impl that a use of a bound of
    /// `declaration` at `arguments`, the trait's and the type's own, selects.
    fn tabulate_use(
        &self,
        own: &[Template<'tcx>],
        declaration: DefId,
        arguments: GenericArgsRef<'tcx>,
        entries: &mut Entries,
    ) {
        let tcx = self.tcx;
        let Some(trait_def) = tcx.trait_of_assoc(declaration) else {
            return;
        };
        let trait_ref = TraitRef::from_assoc(tcx, trait_def, arguments);
        // A use no impl of the program's meets reaches no template.
        let Ok(ImplSource::UserDefined(selected)) = tcx
            .codegen_select_candidate(TypingEnv::fully_monomorphized().as_query_input(trait_ref))
        else {
            return;
        };
        let implementation = selected.impl_def_id;
        // The template is written in the impl's generics, the type's own parameters past them.
        let parent = tcx.generics_of(declaration).parent_count;
        let at = tcx.mk_args_from_iter(selected.args.iter().chain(arguments.iter().skip(parent)));
        for template in own.iter().filter(|template| {
            template.owner == implementation && template.associated == Some(declaration)
        }) {
            self.tabulate_instance(
                implementation,
                Tabulated {
                    template: template.template,
                    ty: template.ty,
                    atoms: &template.atoms,
                    laid_out: template.laid_out,
                    coded: template.coded,
                },
                at,
                entries,
            );
        }
        if implementation.is_local() {
            return;
        }
        let (Some(owner), Some(declared)) =
            (self.symbol_of(implementation), self.symbol_of(declaration))
        else {
            return;
        };
        for template in self
            .linked_templates
            .iter()
            .filter(|template| template.owner == owner && template.associated == Some(declared))
        {
            let rebuilt = portable::rebuilt::rebuild(tcx, &template.ty).and_then(|ty| {
                template
                    .atoms
                    .iter()
                    .map(|atom| portable::rebuilt::rebuild(tcx, atom))
                    .collect::<Result<Vec<_>, _>>()
                    .map(|atoms| (ty, atoms))
            });
            match rebuilt {
                Ok((ty, atoms)) => self.tabulate_instance(
                    implementation,
                    Tabulated {
                        template: template.template,
                        ty,
                        atoms: &atoms,
                        laid_out: template.laid_out,
                        coded: template.coded,
                    },
                    at,
                    entries,
                ),
                Err(written) => self.error(
                    tcx.def_span(CRATE_DEF_ID),
                    format!(
                        "rydshift: the identity of a type with `{written}` in it, which a crate this one links reads in generic code that this one instantiates, cannot be rebuilt here"
                    ),
                ),
            }
        }
    }
}
