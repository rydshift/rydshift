//! How generic code measures a value of an unsized type it is handed that ends in a trait object,
//! a slice or text inside structs: the layout of what the value holds there, laid after the part
//! of each struct before it, as `size_of_val` lays it.

use super::recipe::MemoryLayout;
use crate::expression::StdField;
use crate::symbol::SymbolId;

/// The unsized part of a value reached by `steps`, outermost first, and laid after each of
/// `prefixes`, outermost first: one for each struct, tuple or standard holder around it.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct UnsizedMeasure {
    pub steps: Vec<TailStep>,
    pub prefixes: Vec<TailPrefix>,
    pub tail: UnsizedTail,
}

/// How a value reaches the unsized part inward of it.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum TailStep {
    /// The last field of a struct of the program's.
    Field { symbol: SymbolId, field: usize },
    /// The last field of a tuple.
    Tuple(usize),
    /// What a standard type holds: a cell's, a lock's, a buffered stream's.
    Std(StdField),
}

/// What lies before the unsized part in a type around it: where the part starts before its
/// alignment is applied, the type's alignment without it, and the alignment a `repr(packed)`
/// caps the part's at, 0 where none does.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct TailPrefix {
    pub offset: u64,
    pub align: u64,
    pub packed: u64,
}

/// The unsized part itself.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub enum UnsizedTail {
    /// A trait object, which keeps the layout of what it was made of.
    Object,
    /// A slice of elements of this layout.
    Slice(MemoryLayout),
    /// Text: its UTF-8 bytes.
    Text,
    /// A path, operating-system text or a C string, nul and all: its bytes.
    Bytes,
}
