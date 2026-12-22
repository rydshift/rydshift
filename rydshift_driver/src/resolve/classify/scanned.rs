//! Cached crate scan for classification, so seeded island selection iterations reuse the
//! one-time HIR/THIR scan without re-walking every body.

use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

use rustc_data_structures::fx::FxHashSet;
use rustc_span::Span;
use rydshift_ir::backend::IslandCrossing;
use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::classification::{
    Audience, Candidate, Classification, ItemNeeds, Owner, PlatformCall, Reach, Session,
};
use rydshift_ir::island::manifest::{ForeignImport, LayoutFact};
use rydshift_ir::island::renamed::Renamed;
use rydshift_ir::need::{Need, NeedSite};
use rydshift_ir::symbol::{SpanId, SymbolId};

use super::bounds::Required;
use super::built::{add_constructors, constructors};
use super::crossing::Crosser;
use super::crossing::proxies::values::anchored;
use super::found::Found;
use super::handles::{dependency_kept, destructors, handle_types, holding_types, trait_impls};
use super::home::place::place;
use super::island_run::{Known, find_island_run};
use super::scan::Built;
use crate::resolve::Resolver;

/// The mutable tables filled by walking declarations and bodies once per crate.
#[derive(Clone)]
pub(super) struct FoundData<'tcx> {
    pub(super) sites: BTreeMap<Owner, Vec<(Need, Span)>>,
    pub(super) named: BTreeMap<SymbolId, BTreeSet<Owner>>,
    pub(super) touched: BTreeMap<SymbolId, BTreeMap<Owner, Span>>,
    pub(super) mentioned: BTreeMap<SymbolId, BTreeSet<Owner>>,
    pub(super) addressed: BTreeSet<SymbolId>,
    pub(super) reads_addresses: BTreeSet<Owner>,
    pub(super) gives_lent: BTreeSet<SymbolId>,
    pub(super) required: Required<'tcx>,
    pub(super) built: BTreeMap<SymbolId, Vec<(Owner, Built)>>,
}

/// Island-only invariant facts computed once per crate when `crossing` is enabled.
pub(super) struct IslandScan {
    pub(super) crossing: IslandCrossing,
    pub(super) stateful: BTreeMap<SymbolId, BTreeSet<Owner>>,
    pub(super) thread_local_drops: BTreeSet<SymbolId>,
    pub(super) sharing: BTreeSet<SymbolId>,
    pub(super) shared: BTreeSet<PathBuf>,
    pub(super) implemented: BTreeMap<SymbolId, SymbolId>,
    pub(super) destroyed: BTreeSet<SymbolId>,
    pub(super) sealed: BTreeSet<SymbolId>,
    pub(super) foreign: Vec<ForeignImport>,
    pub(super) platform: BTreeMap<SymbolId, PlatformCall>,
    pub(super) renamed: Renamed,
    /// How many functions of each signature the program may hand the island as pointers.
    pub(super) trampolines: BTreeMap<String, u64>,
    pub(super) layouts: Vec<LayoutFact>,
}

/// The result of scanning a crate's declarations and THIR bodies once, ready to finalize
/// against any `seeded` set of kept island types.
pub struct ScannedCrate<'tcx> {
    pub(super) found: FoundData<'tcx>,
    pub(super) enclosing: BTreeMap<SymbolId, SymbolId>,
    pub(super) forced: BTreeSet<SymbolId>,
    pub(super) island_callers: BTreeMap<Owner, (SymbolId, SpanId)>,
    pub(super) linked_threads: bool,
    /// Whether code of the crate makes a raw pointer or writes one with `{:p}`.
    pub(super) makes_pointers: bool,
    pub(super) session: Session,
    /// The needs the back end's language expresses itself.
    pub(super) expresses: BTreeSet<Need>,
    pub(super) island: Option<IslandScan>,
}

fn collect_needs(
    resolver: &Resolver<'_>,
    sites: BTreeMap<Owner, Vec<(Need, Span)>>,
) -> Vec<ItemNeeds> {
    sites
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
        .collect()
}

impl<'tcx> ScannedCrate<'tcx> {
    /// Whether code of the crate makes a raw pointer or writes one with `{:p}`.
    pub fn makes_pointers(&self) -> bool {
        self.makes_pointers
    }

    /// Writes an adapter of each function among `adapts` that the crate is analysed without one
    /// of, and has none of those whose island function is among `unadapted`. Whether the crate has
    /// to be analysed again for them.
    pub fn adapt(
        &self,
        resolver: &Resolver<'tcx>,
        adapts: &BTreeSet<SymbolId>,
        unadapted: &BTreeMap<SymbolId, CannotCross>,
    ) -> bool {
        let Some(island) = &self.island else {
            return false;
        };
        resolver.adapt(adapts, unadapted, &|module| {
            place(resolver.tcx, module, &island.shared)
        })
    }

    /// Builds a `Classification` from this scan for `seeded`.
    pub fn finalize(
        &self,
        resolver: &Resolver<'tcx>,
        seeded: &BTreeSet<SymbolId>,
    ) -> Classification {
        let Some(island) = &self.island else {
            return Classification {
                needs: collect_needs(resolver, self.found.sites.clone()),
                enclosing: self.enclosing.clone(),
                candidates: BTreeMap::new(),
                proxied: BTreeMap::new(),
                instances: BTreeMap::new(),
                reach: BTreeMap::new(),
                stateful: BTreeMap::new(),
                thread_local_drops: BTreeSet::new(),
                records: BTreeMap::new(),
                tuples: BTreeSet::new(),
                payloads: BTreeMap::new(),
                trait_impls: BTreeMap::new(),
                seeded: seeded.clone(),
                sealed: BTreeSet::new(),
                destructors: BTreeMap::new(),
                handles: BTreeMap::new(),
                representations: BTreeMap::new(),
                mentions: BTreeMap::new(),
                forced: self.forced.clone(),
                anchored: BTreeSet::new(),
                island_callers: self.island_callers.clone(),
                linked_threads: self.linked_threads,
                reads_addresses: BTreeSet::new(),
                gives_lent: BTreeSet::new(),
                constructors: BTreeMap::new(),
                foreign: Vec::new(),
                platform: BTreeMap::new(),
                island_values: None,
                adapting: BTreeSet::new(),
                adapters: Vec::new(),
                renamed: Default::default(),
                trampolines: BTreeMap::new(),
                layouts: Vec::new(),
                session: self.session.clone(),
            };
        };
        let mut found = Found {
            resolver,
            sites: self.found.sites.clone(),
            named: self.found.named.clone(),
            touched: self.found.touched.clone(),
            mentioned: self.found.mentioned.clone(),
            addressed: self.found.addressed.clone(),
            reads_addresses: self.found.reads_addresses.clone(),
            gives_lent: self.found.gives_lent.clone(),
            required: self.found.required.clone(),
            built: self.found.built.clone(),
        };
        // A type that has a need, and one whose destructor names a static that holds state: its
        // values stay in the island that holds the static, where the destructor runs.
        let mut needy: BTreeSet<Owner> = found
            .sites
            .keys()
            .copied()
            .chain(island.destroyed.iter().copied().map(Owner::Item))
            .chain(seeded.iter().copied().map(Owner::Item))
            .collect();
        // For crates that link this one, a type they can name that holds a kept value is kept
        // too, so that they can lend it to their islands.
        let mut seeded = seeded.clone();
        if resolver.audience() == Audience::Crates {
            let kept: BTreeSet<SymbolId> = needy
                .iter()
                .filter_map(|owner| match owner {
                    Owner::Item(symbol) => Some(*symbol),
                    Owner::Module(_) => None,
                })
                .chain(dependency_kept(resolver))
                .collect();
            let holding = holding_types(resolver, &kept);
            needy.extend(holding.iter().copied().map(Owner::Item));
            seeded.extend(holding);
        }
        let handles = handle_types(resolver, &needy, &island.shared);
        let mut crosser = Crosser::new(
            resolver,
            &island.shared,
            &handles,
            &self.found.addressed,
            Some(island.crossing),
        );
        let constructors = constructors(resolver, &mut crosser, &mut found);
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
        let mut concerned_set: FxHashSet<SymbolId> = found
            .sites
            .keys()
            .chain(representations.values().flat_map(BTreeMap::keys))
            .filter_map(|owner| match owner {
                Owner::Item(symbol) => Some(*symbol),
                Owner::Module(_) => None,
            })
            .chain(self.forced.iter().copied())
            .chain(island.sharing.iter().copied())
            .chain(self.island_callers.keys().filter_map(|owner| match owner {
                Owner::Item(symbol) => Some(*symbol),
                Owner::Module(_) => None,
            }))
            .collect();
        let mut concerned: Vec<SymbolId> = concerned_set.iter().copied().collect();
        // Read before the reaches below take what names each item.
        let reads_addresses = reading_addresses(&found.reads_addresses, &found.named);
        let mut reach: BTreeMap<SymbolId, Reach> = resolver
            .symbol_ids
            .borrow()
            .iter()
            .filter_map(|(def, symbol)| {
                let named = found.named.remove(symbol).unwrap_or_default();
                Some((*symbol, found.reach(def.as_local()?, named)))
            })
            .collect();
        let mut next = 0;
        while let Some(symbol) = concerned.get(next).copied() {
            next = next.saturating_add(1);
            let callers = match reach.get(&symbol) {
                Some(Reach::Named(owners) | Reach::Public(owners)) => owners
                    .iter()
                    .filter_map(|owner| match owner {
                        Owner::Item(caller) => Some(*caller),
                        Owner::Module(_) => None,
                    })
                    .collect(),
                Some(Reach::Everywhere) | None => Vec::new(),
            };
            for wider in self
                .enclosing
                .get(&symbol)
                .copied()
                .into_iter()
                .chain(callers)
            {
                if concerned_set.insert(wider) {
                    concerned.push(wider);
                }
            }
        }
        let mut candidates: BTreeMap<SymbolId, Result<Candidate, CannotCross>> = resolver
            .symbol_ids
            .borrow()
            .iter()
            .filter(|(_, symbol)| concerned_set.contains(symbol))
            .filter_map(|(def, symbol)| Some((*symbol, crosser.candidate(def.as_local()?))))
            .collect();
        // A generic function the program calls is an export at host proxies where nothing in the
        // island stands in its place, which selection decides.
        let generic: BTreeMap<SymbolId, rustc_hir::def_id::LocalDefId> = resolver
            .symbol_ids
            .borrow()
            .iter()
            .filter(|(_, symbol)| {
                matches!(candidates.get(*symbol), Some(Err(CannotCross::Generic)))
            })
            .filter_map(|(def, symbol)| Some((*symbol, def.as_local()?)))
            .collect();
        // Those only an island runs are found first: a proxy forwards no method whose bound only
        // one of them meets.
        let anchored = anchored(resolver);
        let needy = found
            .sites
            .iter()
            .filter(|(_, sites)| sites.iter().any(|(need, _)| !self.expresses.contains(need)))
            .map(|(owner, _)| owner)
            .chain(self.island_callers.keys())
            .filter_map(|owner| match owner {
                Owner::Item(symbol) => Some(*symbol),
                Owner::Module(_) => None,
            });
        resolver.island_run.borrow_mut().clear();
        let mut generics = find_island_run(
            resolver,
            &mut crosser,
            needy,
            &Known {
                candidates: &candidates,
                generic: &generic,
                reach: &reach,
                anchored: &anchored,
            },
        );
        for (symbol, def) in generic {
            generics.find(resolver, &mut crosser, symbol, def);
        }
        let constructors = add_constructors(constructors, &mut candidates, &mut reach);
        let needs = collect_needs(resolver, found.sites);
        Classification {
            needs,
            enclosing: self.enclosing.clone(),
            candidates,
            proxied: generics.proxied,
            instances: generics.instances,
            reach,
            stateful: island.stateful.clone(),
            thread_local_drops: island.thread_local_drops.clone(),
            records: crosser.records,
            tuples: crosser.tuples,
            payloads: crosser.payloads,
            trait_impls: trait_impls(&island.implemented, &handles),
            seeded,
            sealed: island.sealed.clone(),
            destructors: destructors(resolver, &handles),
            handles,
            representations,
            mentions,
            forced: self.forced.clone(),
            anchored,
            island_callers: self.island_callers.clone(),
            linked_threads: self.linked_threads,
            reads_addresses,
            gives_lent: found.gives_lent,
            constructors,
            foreign: island.foreign.clone(),
            platform: island.platform.clone(),
            island_values: super::crossing::proxies::values::island::island_module(resolver),
            adapting: resolver.halves(),
            adapters: resolver.adapter_injections(),
            renamed: island.renamed.clone(),
            trampolines: island.trampolines.clone(),
            layouts: island.layouts.clone(),
            session: self.session.clone(),
        }
    }
}

/// The items whose code may read an address, `reading` of them, or names one that does: what
/// a function calls of the crate reads in its call.
fn reading_addresses(
    reading: &BTreeSet<Owner>,
    named: &BTreeMap<SymbolId, BTreeSet<Owner>>,
) -> BTreeSet<SymbolId> {
    let mut found: BTreeSet<SymbolId> = reading
        .iter()
        .filter_map(|owner| match owner {
            Owner::Item(symbol) => Some(*symbol),
            Owner::Module(_) => None,
        })
        .collect();
    let mut pending: Vec<SymbolId> = found.iter().copied().collect();
    while let Some(symbol) = pending.pop() {
        for owner in named.get(&symbol).into_iter().flatten() {
            if let Owner::Item(caller) = owner
                && found.insert(*caller)
            {
                pending.push(*caller);
            }
        }
    }
    found
}
