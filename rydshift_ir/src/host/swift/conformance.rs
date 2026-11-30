//! A protocol of a framework that a trait of the crate stands for, which an impl of the trait
//! conforms to: through an adapter, an object of Objective-C's, or directly, as Swift's own types
//! conform.

use super::{Conversion, Operand, SwiftPath};
use crate::symbol::SymbolId;

/// A protocol of a framework a trait stands for, and how an impl of the trait conforms to it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct SwiftConformance {
    pub protocol: SwiftPath,
    pub kind: ConformanceKind,
    /// What the protocol's builders make of Rust's tuples and `()`, where it has builders.
    pub builder: Option<BuilderTypes>,
    /// Each method of the trait, a requirement of the protocol.
    pub requirements: Vec<SwiftRequirement>,
}

/// How an impl of a trait that stands for a protocol conforms to it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum ConformanceKind {
    /// Through an adapter: an object of the main actor's that holds the impl's value and has a
    /// method for each requirement the impl writes, as an Objective-C protocol asks.
    Adapter,
    /// The type itself, as a Swift protocol asks: Swift holds and copies values of it as it
    /// likes, and generic code is bounded by the protocol, handed no witness of it.
    Direct,
}

/// A requirement of a protocol, a method of the trait that stands for it: how the platform calls
/// it, and how what it hands and what it is given back cross.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct SwiftRequirement {
    /// The trait's method.
    pub method: SymbolId,
    /// Its name without its labels, which its operands have.
    pub name: String,
    pub access: RequirementAccess,
    /// One for each parameter of the method, in its order: the conformer first.
    pub operands: Vec<Operand>,
    pub output: Conversion,
}

/// What a requirement is to the protocol.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Hash, Debug)]
pub enum RequirementAccess {
    /// A method, called with its arguments.
    Method,
    /// A property the protocol reads, which takes no argument.
    Property,
    /// An initializer, which makes a value of the conformer: SwiftUI's `App` is made by the
    /// platform as it launches.
    Initializer,
}

/// What a protocol's result builder makes of the values Rust holds content in, which conform to
/// the protocol only so made: a tuple is SwiftUI's `TupleView` of it and `()` its `EmptyView`, and
/// an optional is Swift's own. A value of the crate's that does not conform itself is the box that
/// conforms for it.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Hash, Debug)]
pub struct BuilderTypes {
    /// The protocol, which what is built conforms to.
    pub protocol: SwiftPath,
    pub tuple: SwiftPath,
    pub empty: SwiftPath,
}
