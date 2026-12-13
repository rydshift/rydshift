//! What an island exports. The crates the islands of a build share are compiled once, with the
//! island functions of every crate any of them holds, so an island made of them exports those of
//! the crates it holds, and its linker drops the rest.

use std::collections::BTreeSet;
use std::sync::OnceLock;

use rustc_hir::def_id::CrateNum;
use rustc_interface::DEFAULT_QUERY_PROVIDERS;
use rustc_interface::interface::Config;
use rustc_middle::middle::exported_symbols::{ExportedSymbol, SymbolExportInfo};
use rustc_middle::ty::{Instance, TyCtxt};
use rydshift_ir::island::manifest::export_name;

use super::coherence::take_codecs;

/// The keys of the crates the island holds, as JSON; set for the cargo run that builds it.
pub(super) const HELD_ENV: &str = "RYDSHIFT_ISLAND_HELD";

/// What each export of a crate the island holds begins with, as `HELD_ENV` says when the session
/// starts: a query's provider takes nothing of the session's.
static HELD: OnceLock<BTreeSet<String>> = OnceLock::new();

/// Has the session of `config` take the codecs written into its crates, and export what the island
/// holds.
pub(super) fn provide(config: &mut Config) {
    config.override_queries = Some(|_, providers| {
        take_codecs(providers);
        if HELD.get().is_some() {
            providers.extern_queries.exported_non_generic_symbols = exported;
        }
    });
}

/// Reads what the island holds, for the sessions of this process.
pub(super) fn read_held() -> Result<(), String> {
    let Some(written) = std::env::var_os(HELD_ENV) else {
        return Ok(());
    };
    let keys: Vec<String> = serde_json::from_str(&written.to_string_lossy())
        .map_err(|error| format!("cannot read what an island holds: {error}"))?;
    HELD.get_or_init(|| keys.iter().map(|key| export_name(key, "")).collect());
    Ok(())
}

/// The symbols a linked crate exports, without the island functions of one the island does not
/// hold.
fn exported(tcx: TyCtxt<'_>, krate: CrateNum) -> &[(ExportedSymbol<'_>, SymbolExportInfo)] {
    let provided = (DEFAULT_QUERY_PROVIDERS
        .extern_queries
        .exported_non_generic_symbols)(tcx, krate);
    let left_out = |symbol: &ExportedSymbol<'_>| match symbol {
        ExportedSymbol::NonGeneric(function) => {
            let name = tcx.symbol_name(Instance::mono(tcx, *function)).name;
            HELD.get().is_some_and(|held| is_left_out(name, held))
        }
        ExportedSymbol::Generic(..)
        | ExportedSymbol::DropGlue(_)
        | ExportedSymbol::AsyncDropGlueCtorShim(_)
        | ExportedSymbol::AsyncDropGlue(..)
        | ExportedSymbol::ThreadLocalShim(_)
        | ExportedSymbol::NoDefId(_) => false,
    };
    if !provided.iter().any(|(symbol, _)| left_out(symbol)) {
        return provided;
    }
    tcx.arena.alloc_from_iter(
        provided
            .iter()
            .filter(|(symbol, _)| !left_out(symbol))
            .copied(),
    )
}

/// Whether `name` is the export of an island function of a crate other than those whose exports
/// begin as one of `held` does.
fn is_left_out(name: &str, held: &BTreeSet<String>) -> bool {
    name.starts_with("rydshift:lib:") && !held.iter().any(|prefix| name.starts_with(prefix))
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use rydshift_ir::island::manifest::export_name;

    use super::is_left_out;

    #[test]
    fn an_island_exports_the_functions_of_the_crates_it_holds() {
        let held = BTreeSet::from([export_name("lib:codec", ""), export_name("bin:tool", "")]);
        assert!(!is_left_out(&export_name("lib:codec", "decode"), &held));
        assert!(is_left_out(&export_name("lib:codecs", "decode"), &held));
        assert!(!is_left_out("malloc", &held));
    }
}
