//! The names of the exports of an island.

use super::super::classification::Session;
use super::super::manifest::{crate_key, export_name};
use crate::symbol::SymbolId;

/// The export an island function is reached through.
pub(super) fn island_export(session: &Session, symbol: SymbolId) -> String {
    export_name(
        &crate_key(session.unit, &session.crate_name),
        &format!("island:{}", symbol.index),
    )
}

/// The export the instance at `place` of an island function is reached through.
pub(super) fn instance_export(session: &Session, symbol: SymbolId, place: usize) -> String {
    export_name(
        &crate_key(session.unit, &session.crate_name),
        &format!("island:{}:{place}", symbol.index),
    )
}

/// The export that drops a value of the type `symbol` whose values stay in the island.
pub(super) fn release_export(session: &Session, symbol: SymbolId) -> String {
    export_name(
        &crate_key(session.unit, &session.crate_name),
        &format!("drop:{}", symbol.index),
    )
}

/// The export that copies a value of the type `symbol`, which is `Copy`.
pub(super) fn copy_export(session: &Session, symbol: SymbolId) -> String {
    export_name(
        &crate_key(session.unit, &session.crate_name),
        &format!("copy:{}", symbol.index),
    )
}
