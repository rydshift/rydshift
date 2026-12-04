//! The values of types whose values may stay in the island that items build of fields alone:
//! what cannot run in the island builds one there through a constructor of its variant, and
//! anything else that builds one reaches its representation.

use std::collections::{BTreeMap, BTreeSet};

use rydshift_ir::island::classification::refusals::CannotCross;
use rydshift_ir::island::classification::{Candidate, Owner, Reach};
use rydshift_ir::symbol::SymbolId;

use super::Found;
use super::crossing::Crosser;
use crate::resolve::Resolver;
use crate::resolve::constructors::Constructed;

/// A constructor of a variant, the type it builds and what builds a value with it.
pub(super) struct Made {
    adt: SymbolId,
    candidate: Candidate,
    owners: BTreeSet<Owner>,
}

/// The constructors of the types `crosser` may keep in the island that `found` builds values
/// of: each value built of fields that cross by an item that cannot be an island function
/// itself. Every other value built of such a type is a reach of its representation.
pub(super) fn constructors<'tcx>(
    resolver: &Resolver<'tcx>,
    crosser: &mut Crosser<'_, 'tcx>,
    found: &mut Found<'_, 'tcx>,
) -> BTreeMap<SymbolId, Made> {
    let tcx = resolver.tcx;
    let mut made: BTreeMap<SymbolId, Made> = BTreeMap::new();
    let mut capable: BTreeMap<SymbolId, bool> = BTreeMap::new();
    for (adt, sites) in std::mem::take(&mut found.built) {
        if !crosser.may_keep(adt) {
            continue;
        }
        for (owner, built) in sites {
            let cannot_cross = match owner {
                Owner::Item(item) => !*capable.entry(item).or_insert_with(|| {
                    resolver
                        .def_ids
                        .borrow()
                        .get(&item)
                        .and_then(|def| def.as_local())
                        .is_some_and(|local| crosser.candidate(local).is_ok())
                }),
                Owner::Module(_) => false,
            };
            let constructor = cannot_cross
                .then(|| {
                    let candidate =
                        crosser.constructor(tcx.adt_def(built.adt), built.variant, &built.order)?;
                    let symbol = resolver.constructor(&Constructed {
                        adt: built.adt,
                        variant: built.variant,
                        order: built.order.clone(),
                    })?;
                    Some((symbol, candidate))
                })
                .flatten();
            match constructor {
                Some((symbol, candidate)) => {
                    made.entry(symbol)
                        .or_insert_with(|| Made {
                            adt,
                            candidate,
                            owners: BTreeSet::new(),
                        })
                        .owners
                        .insert(owner);
                }
                None => {
                    found
                        .touched
                        .entry(adt)
                        .or_default()
                        .entry(owner)
                        .or_insert(built.span);
                }
            }
        }
    }
    made
}

/// Makes each of `made` a candidate reached by what builds a value with it, and gives the type
/// each builds.
pub(super) fn add_constructors(
    made: BTreeMap<SymbolId, Made>,
    candidates: &mut BTreeMap<SymbolId, Result<Candidate, CannotCross>>,
    reach: &mut BTreeMap<SymbolId, Reach>,
) -> BTreeMap<SymbolId, SymbolId> {
    made.into_iter()
        .map(|(symbol, made)| {
            candidates.insert(symbol, Ok(made.candidate));
            reach.insert(symbol, Reach::Named(made.owners));
            (symbol, made.adt)
        })
        .collect()
}
