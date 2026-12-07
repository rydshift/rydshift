//! The payloads of `io::Error` that cross to a crate's own island as their values.

use crate::call::{Proof, TypeIdentity};
use crate::symbol::{SpanId, SymbolId};

/// A struct or an enum of the crate an `io::Error` that crosses to its island holds as its
/// payload, which crosses as its value. The program makes the error object of one the island
/// gives back as the standard library's `From` boxes it, so it registers how before any crosses:
/// the island gives one as its value only where the program can make that object.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct IslandPayload {
    pub symbol: SymbolId,
    /// rustc's identity of the type.
    pub identity: TypeIdentity,
    /// The proof of `From<T> for Box<dyn Error + Send + Sync>`, which carries that of the type's
    /// `Error` and the layout the object keeps.
    pub boxed: Proof,
    pub span: SpanId,
}
