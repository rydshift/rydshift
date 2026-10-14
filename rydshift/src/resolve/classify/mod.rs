//! Classification: before any body is resolved, what each item does that an output language
//! may have no exact form for. A need is read off rustc's own types and THIR, so an item
//! that has one never has to be resolved to find it.

mod crossing;
mod home;
pub(crate) mod layout;
mod scan;

use std::collections::BTreeMap;

use rustc_hir::def::DefKind;
use rustc_hir::def_id::LocalDefId;
use rustc_middle::ty::Ty;
use rustc_span::Span;

use super::Resolver;
use super::items::free_items;
use crate::ir::need::{Need, NeedSite};
use crate::ir::symbol::SymbolId;
use crate::island::classification::{Classification, ItemNeeds, Owner, Session};
use crossing::candidate;
use home::{root_file, shared_files};
use layout::layout_facts;
use scan::{scan_body, type_needs};

/// The needs found so far: by owner, each at most once per place.
struct Found<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    sites: BTreeMap<Owner, Vec<(Need, Span)>>,
}

impl<'tcx> Found<'_, 'tcx> {
    /// What a need in `def` is charged to: the nearest item around it that the IR has a
    /// symbol for, which a closure, a nested constant or a foreign block has none of.
    fn owner(&self, def: LocalDefId) -> Owner {
        let mut current = def;
        loop {
            if let Some(symbol) = self.resolver.symbol_of(current.to_def_id()) {
                return Owner::Item(symbol);
            }
            if let Some(module) = self.resolver.module_of(current) {
                return Owner::Module(module);
            }
            current = self.resolver.tcx.local_parent(current);
        }
    }

    /// The item whose body `def` is written in, if it is written in one. An item declared
    /// in a module, an impl or a trait is at item level and has none. A closure, or the body
    /// of an `async fn`, stands between an item and the function around it without being an
    /// item itself, and is passed through.
    fn enclosing(&self, def: LocalDefId) -> Option<SymbolId> {
        let tcx = self.resolver.tcx;
        let mut current = tcx.opt_local_parent(def)?;
        loop {
            if self.resolver.module_of(current).is_some()
                || matches!(tcx.def_kind(current), DefKind::Impl { .. } | DefKind::Trait)
            {
                return None;
            }
            if let Some(symbol) = self.resolver.symbol_of(current.to_def_id()) {
                return Some(symbol);
            }
            current = tcx.opt_local_parent(current)?;
        }
    }

    fn add(&mut self, def: LocalDefId, sites: impl IntoIterator<Item = (Need, Span)>) {
        let mut sites = sites.into_iter().peekable();
        if sites.peek().is_none() {
            return;
        }
        let known = self.sites.entry(self.owner(def)).or_default();
        for site in sites {
            if !known.contains(&site) {
                known.push(site);
            }
        }
    }

    fn ty(&mut self, def: LocalDefId, ty: Ty<'tcx>, span: Span) {
        let mut sites = Vec::new();
        type_needs(ty, span, &mut sites);
        self.add(def, sites);
    }

    /// The type of the constant, static, alias or associated type `def`.
    fn declared_type(&mut self, def: LocalDefId) {
        let tcx = self.resolver.tcx;
        self.ty(
            def,
            tcx.type_of(def).instantiate_identity().skip_normalization(),
            tcx.def_span(def),
        );
    }

    /// The signature of the function `def`. Its parameters are read off its body, where each
    /// has its own place; one without a body has only the place of its declaration.
    fn signature(&mut self, def: LocalDefId, has_body: bool) {
        let tcx = self.resolver.tcx;
        let signature = tcx.instantiate_bound_regions_with_erased(
            tcx.fn_sig(def).instantiate_identity().skip_normalization(),
        );
        let span = tcx.def_span(def);
        self.ty(def, signature.output(), span);
        if !has_body {
            for input in signature.inputs() {
                self.ty(def, *input, span);
            }
        }
    }

    fn associated(&mut self, owner: LocalDefId) {
        let tcx = self.resolver.tcx;
        for associated in tcx.associated_items(owner).in_definition_order() {
            let Some(local) = associated.def_id.as_local() else {
                continue;
            };
            let has_value = associated.defaultness(tcx).has_value();
            match tcx.def_kind(local) {
                DefKind::AssocFn => self.signature(local, has_value),
                DefKind::AssocConst => self.declared_type(local),
                DefKind::AssocTy if has_value => self.declared_type(local),
                _ => {}
            }
        }
    }

    /// What the declaration of `def` says, apart from any body.
    fn declaration(&mut self, def: LocalDefId) {
        let tcx = self.resolver.tcx;
        let span = tcx.def_span(def);
        match tcx.def_kind(def) {
            DefKind::Union => self.add(def, [(Need::Union, span)]),
            DefKind::ForeignMod | DefKind::ForeignTy | DefKind::GlobalAsm => {
                self.add(def, [(Need::ForeignItem, span)]);
            }
            DefKind::Fn => self.signature(def, true),
            DefKind::Const | DefKind::Static { .. } | DefKind::TyAlias => self.declared_type(def),
            DefKind::Struct | DefKind::Enum => {
                for field in tcx.adt_def(def).all_fields() {
                    let Some(local) = field.did.as_local() else {
                        continue;
                    };
                    self.ty(
                        def,
                        tcx.type_of(local)
                            .instantiate_identity()
                            .skip_normalization(),
                        tcx.def_span(local),
                    );
                }
            }
            DefKind::Trait => self.associated(def),
            DefKind::Impl { .. } => {
                self.declared_type(def);
                if let Some(trait_ref) = tcx.impl_opt_trait_ref(def) {
                    let trait_ref = trait_ref.instantiate_identity().skip_normalization();
                    for argument in trait_ref.args.types() {
                        self.ty(def, argument, span);
                    }
                }
                self.associated(def);
            }
            _ => {}
        }
    }
}

/// Finds the needs of every item of the crate. Symbols must already be declared.
pub fn classify(resolver: &Resolver<'_>, modules: &[LocalDefId]) -> Classification {
    let tcx = resolver.tcx;
    let mut found = Found {
        resolver,
        sites: BTreeMap::new(),
    };
    for module in modules {
        for def in free_items(resolver, *module) {
            found.declaration(def);
        }
    }
    for def in tcx.hir_body_owners() {
        let mut sites = Vec::new();
        scan_body(tcx, def, &mut sites);
        found.add(def, sites);
    }
    let enclosing: BTreeMap<SymbolId, SymbolId> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter_map(|(def, symbol)| Some((*symbol, found.enclosing(def.as_local()?)?)))
        .collect();
    // Every item that has a need, and every item one of those is written in.
    let mut concerned: Vec<SymbolId> = found
        .sites
        .keys()
        .filter_map(|owner| match owner {
            Owner::Item(symbol) => Some(*symbol),
            Owner::Module(_) => None,
        })
        .collect();
    let mut next = 0;
    while let Some(symbol) = concerned.get(next).copied() {
        next += 1;
        if let Some(outer) = enclosing.get(&symbol)
            && !concerned.contains(outer)
        {
            concerned.push(*outer);
        }
    }
    let shared = shared_files(tcx, modules);
    let candidates = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(_, symbol)| concerned.contains(symbol))
        .filter_map(|(def, symbol)| Some((*symbol, candidate(tcx, def.as_local()?, &shared))))
        .collect();
    let needs = found
        .sites
        .into_iter()
        .filter_map(|(owner, sites)| {
            let module = match owner {
                Owner::Item(symbol) => resolver.symbols.borrow().get(symbol)?.module,
                Owner::Module(module) => module,
            };
            Some(ItemNeeds {
                owner,
                module,
                sites: sites
                    .into_iter()
                    .map(|(need, span)| NeedSite {
                        need,
                        span: resolver.span(span),
                    })
                    .collect(),
            })
        })
        .collect();
    Classification {
        needs,
        enclosing,
        candidates,
        layouts: layout_facts(tcx)
            .into_iter()
            .map(|(fact, _)| fact)
            .collect(),
        session: Session {
            root: root_file(tcx),
            pointer_width: u32::try_from(tcx.data_layout.pointer_size().bits()).unwrap_or(u32::MAX),
            overflow_checks: tcx.sess.overflow_checks(),
            debug_assertions: tcx.sess.opts.debug_assertions,
        },
    }
}
