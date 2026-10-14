//! What a package's library hands the package's binaries: its IR, so that a binary's translated
//! code reaches the library's items as the library's own generated code has them. The session
//! that analysed the library writes it; the session of each binary reads it.

use serde::{Deserialize, Serialize};

use crate::ir::Crate;
use crate::ir::symbol::SymbolId;

/// An item of the library as the binary's analysis knows it too: rustc's hash of the item's
/// path, the same in every session that reads the library.
#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub struct ItemKey(pub u64, pub u64);

/// The library as its binaries link it.
#[derive(Deserialize, Debug)]
pub struct Library {
    pub krate: Crate,
    /// How many modules the library has, the ones it failed to translate included: their ids
    /// are the library's, and the binary's own modules come after them.
    pub modules: usize,
    /// How many spans the library's IR refers to. Its spans are positions in the library's
    /// session, so the binary has none of them.
    pub spans: usize,
    /// The key of each item of the library.
    pub keys: Vec<(ItemKey, SymbolId)>,
}

/// `Library`, written from the session that holds the library's IR.
#[derive(Serialize, Debug)]
pub struct LibraryRef<'ir> {
    pub krate: &'ir Crate,
    pub modules: usize,
    pub spans: usize,
    pub keys: &'ir [(ItemKey, SymbolId)],
}

/// The file the library of the crate `crate_name` is kept in.
pub fn file_name(crate_name: &str) -> String {
    format!("lib-{crate_name}.json")
}
