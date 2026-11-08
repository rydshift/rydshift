//! Classification: before any body is resolved, what each item does that an output language
//! may have no exact form for. A need is read off rustc's own types and THIR, so an item
//! that has one never has to be resolved to find it.

mod crossing;
mod forced;
mod foreign;
mod handles;
mod home;
pub(crate) mod layout;
pub(in crate::resolve) mod scan;

use std::collections::{BTreeMap, BTreeSet};

use rustc_hir::def::DefKind;
use rustc_hir::def_id::{LOCAL_CRATE, LocalDefId};
use rustc_middle::ty::{Ty, TyKind, TypingEnv};
use rustc_span::Span;
use rydshift_ir::backend::IslandMemory;
use rydshift_ir::island::classification::{
    Classification, ItemNeeds, Owner, PlatformCall, Reach, Session,
};
use rydshift_ir::island::manifest::Unit;
use rydshift_ir::island::path::Forced;
use rydshift_ir::need::{Need, NeedSite};
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::Resolver;
use super::items::free_items;
use super::thread_local::ThreadLocalPart;
use crossing::Crosser;
use forced::forced_items;
use foreign::foreign_imports;
use handles::{destructors, handle_types, implemented_types, trait_impls};
use home::{root_file, shared_files};
use layout::layout_facts;
use scan::{scan_body, type_needs};

/// The needs found so far: by owner, each at most once per place.
struct Found<'r, 'tcx> {
    resolver: &'r Resolver<'tcx>,
    sites: BTreeMap<Owner, Vec<(Need, Span)>>,
    /// For each function, constant and static of the crate, what names it.
    named: BTreeMap<SymbolId, BTreeSet<Owner>>,
    /// For each struct, enum and union of the crate, what reaches its representation, and
    /// where it first does.
    touched: BTreeMap<SymbolId, BTreeMap<Owner, Span>>,
    /// For each struct, enum and union of the crate, what has a value of it.
    mentioned: BTreeMap<SymbolId, BTreeSet<Owner>>,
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

    /// Whether `implementation` is an impl of a type declared in a body. Nothing outside
    /// that body can name the type, so nothing outside it can reach a method of the impl.
    fn is_of_a_type_in_a_body(&self, implementation: LocalDefId) -> bool {
        let tcx = self.resolver.tcx;
        let implemented = tcx
            .type_of(implementation)
            .instantiate_identity()
            .skip_normalization();
        implemented
            .ty_adt_def()
            .and_then(|adt| adt.did().as_local())
            .is_some_and(|adt| tcx.def_kind(tcx.local_parent(adt)) != DefKind::Mod)
    }

    /// The item whose body `def` is written in, if it is written in one. An item declared
    /// in a module or a trait is at item level and has none, and so has a method of an impl,
    /// unless the impl is of a type that is itself declared in a body. A closure, or the
    /// body of an `async fn`, stands between an item and the function around it without
    /// being an item itself, and is passed through.
    fn enclosing(&self, def: LocalDefId) -> Option<SymbolId> {
        let tcx = self.resolver.tcx;
        let mut current = tcx.opt_local_parent(def)?;
        loop {
            let at_item_level = match tcx.def_kind(current) {
                DefKind::Trait => true,
                DefKind::Impl { .. } => !self.is_of_a_type_in_a_body(current),
                _ => self.resolver.module_of(current).is_some(),
            };
            if at_item_level {
                return None;
            }
            if let Some(symbol) = self.resolver.symbol_of(current.to_def_id()) {
                return Some(symbol);
            }
            current = tcx.opt_local_parent(current)?;
        }
    }

    /// What reaches `def`, which `named` names. A function, a constant or a static that
    /// code outside the crate cannot name is reached only by what names it; a method of a
    /// trait's impl is also reached through the trait, by whatever is generic over it.
    fn reach(&self, def: LocalDefId, named: BTreeSet<Owner>) -> Reach {
        let tcx = self.resolver.tcx;
        let only_by_name = match tcx.def_kind(def) {
            DefKind::Fn | DefKind::Const | DefKind::Static { .. } => true,
            DefKind::AssocFn | DefKind::AssocConst => matches!(
                tcx.def_kind(tcx.local_parent(def)),
                DefKind::Impl { of_trait: false }
            ),
            _ => false,
        };
        if only_by_name && !tcx.effective_visibilities(()).is_reachable(def) {
            Reach::Named(named)
        } else {
            Reach::Everywhere
        }
    }

    /// Whether `def` is the key of a `thread_local!` whose value has a destructor.
    fn drops_thread_local(&self, def: LocalDefId) -> bool {
        let tcx = self.resolver.tcx;
        if !matches!(
            self.resolver.thread_local_part(def),
            Some(ThreadLocalPart::Key { .. })
        ) {
            return false;
        }
        let key = tcx.type_of(def).instantiate_identity().skip_normalization();
        let TyKind::Adt(_, arguments) = key.kind() else {
            return false;
        };
        arguments
            .types()
            .next()
            .is_some_and(|value| value.needs_drop(tcx, TypingEnv::post_analysis(tcx, def)))
    }

    /// Whether `def` is a static that holds state: one that is `mut`, one of each thread, the
    /// key of a `thread_local!`, or one whose value can change behind a shared reference.
    fn holds_state(&self, def: LocalDefId) -> bool {
        let tcx = self.resolver.tcx;
        if matches!(
            self.resolver.thread_local_part(def),
            Some(ThreadLocalPart::Key { .. })
        ) {
            return true;
        }
        let DefKind::Static { mutability, .. } = tcx.def_kind(def) else {
            return false;
        };
        let ty = tcx.type_of(def).instantiate_identity().skip_normalization();
        mutability.is_mut()
            || tcx.is_thread_local_static(def.to_def_id())
            || !ty.is_freeze(tcx, TypingEnv::fully_monomorphized())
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
        type_needs(self.resolver.tcx, ty, span, &mut sites);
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
            // A type of the platform's is its own, and none of its fields is translated.
            DefKind::Struct if self.resolver.is_host_type(def.to_def_id()) => {}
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

/// Finds the needs of every item of the crate, and what `forced` sets aside by name. Symbols
/// must already be declared. `memory` is whether the build's islands share the program's
/// memory, where it has them.
pub fn classify(
    resolver: &Resolver<'_>,
    modules: &[LocalDefId],
    forced: &Forced,
    memory: Option<IslandMemory>,
) -> Classification {
    let tcx = resolver.tcx;
    let forced = forced_items(resolver, forced);
    for error in &forced.errors {
        resolver.error_unplaced(error);
    }
    let mut found = Found {
        resolver,
        sites: BTreeMap::new(),
        named: BTreeMap::new(),
        touched: BTreeMap::new(),
        mentioned: BTreeMap::new(),
    };
    for module in modules {
        for def in free_items(resolver, *module) {
            found.declaration(def);
        }
    }
    let mut platform = BTreeMap::new();
    for def in tcx.hir_body_owners() {
        // A binding's body is the platform's operation, and the poll and the drop of a future of
        // what Swift awaits are the runtime's: nothing of them is translated.
        let root = tcx.typeck_root_def_id(def.to_def_id());
        if resolver.is_binding(root)
            || tcx
                .opt_parent(root)
                .is_some_and(|parent| resolver.is_pending_impl(parent))
        {
            continue;
        }
        // Of a `thread_local!`, only the initializer is the program's: the rest is the standard
        // library's storage of each thread's value.
        if matches!(
            resolver.thread_local_part(def),
            Some(ThreadLocalPart::Key { .. } | ThreadLocalPart::Expansion)
        ) {
            continue;
        }
        let scanned = scan_body(tcx, def);
        found.add(def, scanned.sites);
        let by = found.owner(def);
        if let (Owner::Item(item), Some((binding, span))) = (by, scanned.platform.first()) {
            platform.entry(item).or_insert_with(|| PlatformCall {
                binding: tcx.def_path_str(*binding),
                span: resolver.span(*span),
            });
        }
        for symbol in scanned
            .named
            .into_iter()
            .filter_map(|item| resolver.symbol_of(item))
        {
            found.named.entry(symbol).or_default().insert(by);
        }
        for (symbol, span) in scanned
            .touched
            .into_iter()
            .filter_map(|(adt, span)| Some((resolver.symbol_of(adt)?, span)))
        {
            found
                .touched
                .entry(symbol)
                .or_default()
                .entry(by)
                .or_insert(span);
        }
        for symbol in scanned
            .mentioned
            .into_iter()
            .filter_map(|adt| resolver.symbol_of(adt))
        {
            found.mentioned.entry(symbol).or_default().insert(by);
        }
    }
    // A static that holds state is one value of the program, and what names it is kept.
    let stateful: BTreeMap<SymbolId, BTreeSet<Owner>> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(def, _)| def.as_local().is_some_and(|local| found.holds_state(local)))
        .map(|(_, symbol)| {
            (
                *symbol,
                found.named.get(symbol).cloned().unwrap_or_default(),
            )
        })
        .collect();
    // Each key of a `thread_local!` whose value has a destructor.
    let thread_local_drops: BTreeSet<SymbolId> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(def, _)| {
            def.as_local()
                .is_some_and(|local| found.drops_thread_local(local))
        })
        .map(|(_, symbol)| *symbol)
        .collect();
    // Every item that names one of those, which runs in the island once island code names it.
    let sharing: BTreeSet<SymbolId> = stateful
        .values()
        .flatten()
        .filter_map(|by| match by {
            Owner::Item(item) => Some(*item),
            Owner::Module(_) => None,
        })
        .collect();
    let shared = shared_files(tcx, modules);
    // A type that has a need, and one whose trait impl names a static that holds state: its
    // values stay in the island that holds the static where that impl runs there.
    let needy: BTreeSet<Owner> = found
        .sites
        .keys()
        .copied()
        .chain(
            implemented_types(resolver, &sharing)
                .into_iter()
                .map(Owner::Item),
        )
        .collect();
    let handles = handle_types(resolver, &needy, &shared);
    // What reaches the representation of a type whose values may stay in an island, and what
    // has a value of one.
    let representations: BTreeMap<SymbolId, BTreeMap<Owner, SpanId>> = found
        .touched
        .iter()
        .filter(|(adt, _)| handles.contains_key(adt))
        .map(|(adt, owners)| {
            let owners = owners
                .iter()
                .map(|(owner, span)| (*owner, resolver.span(*span)))
                .collect();
            (*adt, owners)
        })
        .collect();
    let mentions: BTreeMap<SymbolId, BTreeSet<Owner>> = found
        .mentioned
        .iter()
        .filter(|(adt, _)| handles.contains_key(adt))
        .map(|(adt, owners)| (*adt, owners.clone()))
        .collect();
    let enclosing: BTreeMap<SymbolId, SymbolId> = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter_map(|(def, symbol)| Some((*symbol, found.enclosing(def.as_local()?)?)))
        .collect();
    // Every item that has a need, reaches the representation of a type that has one, or names
    // a static that holds state, and every item one of those is written in.
    let mut concerned: Vec<SymbolId> = found
        .sites
        .keys()
        .chain(representations.values().flat_map(BTreeMap::keys))
        .filter_map(|owner| match owner {
            Owner::Item(symbol) => Some(*symbol),
            Owner::Module(_) => None,
        })
        .chain(forced.symbols.iter().copied())
        .chain(sharing.iter().copied())
        .collect::<BTreeSet<SymbolId>>()
        .into_iter()
        .collect();
    let mut next = 0;
    while let Some(symbol) = concerned.get(next).copied() {
        // A cursor into a vector, below its length.
        next = next.saturating_add(1);
        if let Some(outer) = enclosing.get(&symbol)
            && !concerned.contains(outer)
        {
            concerned.push(*outer);
        }
    }
    let reach = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter_map(|(def, symbol)| {
            let named = found.named.remove(symbol).unwrap_or_default();
            Some((*symbol, found.reach(def.as_local()?, named)))
        })
        .collect();
    let mut crosser = Crosser::new(resolver, &shared, &handles, memory);
    let candidates = resolver
        .symbol_ids
        .borrow()
        .iter()
        .filter(|(_, symbol)| concerned.contains(symbol))
        .filter_map(|(def, symbol)| Some((*symbol, crosser.candidate(def.as_local()?))))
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
        reach,
        stateful,
        thread_local_drops,
        records: crosser.records,
        trait_impls: trait_impls(resolver, &handles),
        destructors: destructors(resolver, &handles),
        handles,
        representations,
        mentions,
        forced: forced.symbols,
        foreign: foreign_imports(tcx),
        platform,
        layouts: layout_facts(tcx)
            .into_iter()
            .map(|(fact, _)| fact)
            .collect(),
        session: Session {
            crate_name: tcx.crate_name(LOCAL_CRATE).to_string(),
            unit: if tcx.entry_fn(()).is_some() {
                Unit::Binary
            } else {
                Unit::Library
            },
            root: root_file(tcx),
            pointer_width: u32::try_from(tcx.data_layout.pointer_size().bits()).unwrap_or(u32::MAX),
            overflow_checks: tcx.sess.overflow_checks(),
            debug_assertions: tcx.sess.opts.debug_assertions,
            panics: resolver.program().panics,
            hosts: resolver.hosting(),
        },
    }
}
