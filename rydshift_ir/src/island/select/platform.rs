//! What an island cannot run because only the platform does.

use std::collections::BTreeSet;

use super::super::classification::{Classification, Owner};
use super::Rejection;
use crate::symbol::{SymbolId, SymbolTable};

/// Island code that calls the platform. An island is Rust compiled by rustc, which no
/// platform's bindings reach: a binding there would run what it runs in a native build, where
/// there is no platform either.
pub(super) fn platform_calls(
    classification: &Classification,
    set_aside: &BTreeSet<SymbolId>,
    symbols: &SymbolTable,
) -> Vec<Rejection> {
    classification
        .platform
        .iter()
        .filter(|(item, _)| set_aside.contains(item))
        .filter_map(|(item, call)| {
            let symbol = symbols.get(*item)?;
            Some(Rejection {
                owner: Owner::Item(*item),
                span: call.span,
                module: symbol.module,
                message: format!(
                    "rydshift: `{}` is compiled into the island, which no platform's bindings reach, and it calls `{}`",
                    symbol.name, call.binding
                ),
                help: None,
                note: None,
            })
        })
        .collect()
}
