//! What selection asks of the functions that cross by an adapter (`adapters`).

use std::collections::{BTreeMap, BTreeSet};

use super::super::classification::Classification;
use super::super::classification::refusals::CannotCross;
use crate::symbol::SymbolId;

/// Of what is `refused`, the functions that cross by an adapter the crate was not analysed with,
/// and each island function an adapter calls, with why it cannot be one.
pub(super) fn adapting(
    classification: &Classification,
    refused: &BTreeMap<SymbolId, CannotCross>,
) -> (BTreeSet<SymbolId>, BTreeMap<SymbolId, CannotCross>) {
    let adapts = refused
        .iter()
        .filter(|(_, reason)| **reason == CannotCross::Adapts)
        .map(|(symbol, _)| *symbol)
        .collect();
    let unadapted = refused
        .iter()
        .filter(|(symbol, _)| classification.adapting.contains(symbol))
        .map(|(symbol, reason)| (*symbol, reason.clone()))
        .collect();
    (adapts, unadapted)
}
