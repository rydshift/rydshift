//! A protocol of a framework that a trait of the crate stands for, which an impl conforms to
//! through an adapter.

use super::{Conversion, Operand, SwiftPath};
use crate::symbol::SymbolId;

/// A protocol of a framework a trait stands for: an impl of the trait conforms to it through an
/// adapter, an object that holds the impl's value and runs on the main actor.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct SwiftAdapter {
    pub protocol: SwiftPath,
    /// Each method of the trait, a requirement of the protocol.
    pub requirements: Vec<SwiftRequirement>,
}

/// A requirement of a protocol, a method of the trait that stands for it: how the platform calls
/// it, and how what it hands and what it is given back cross.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct SwiftRequirement {
    /// The trait's method.
    pub method: SymbolId,
    /// Its name without its labels, which its operands have.
    pub name: String,
    /// One for each parameter of the method, in its order: the conformer first.
    pub operands: Vec<Operand>,
    pub output: Conversion,
}
