//! # Semantic Intermediate Representation for Statements and Items
//!
//! This module defines the IR for individual statements and items that can
//! appear within a block (like nested functions or structs). These structures
//! are the building blocks that form the body of a `ResolvedBlock`.

use crate::semantic::{ResolvedBlock, ResolvedExpression, ResolvedPattern, ResolvedType, SymbolId};

/// Represents a single arm of a `match` expression.
/// e.g., `Message::Quit => "quit".to_string(),`
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedMatchArm {
    /// The pattern to match against, e.g., `Message::Quit`.
    pub pattern: ResolvedPattern,
    /// An optional guard condition, e.g., `if x == 0`.
    pub guard: Option<Box<ResolvedExpression>>,
    /// The expression to execute if the pattern and guard match.
    pub body: Box<ResolvedExpression>,
}

/// Represents an item that can be declared within a function or block.
/// This enum is exhaustive, covering all major item types in Rust.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedItem {
    /// A `const` item.
    Const {
        id: SymbolId,
        /// The name of the const
        name: String,
        /// The value expression
        value: crate::semantic::ResolvedExpression,
    },
    /// An `enum` definition.
    Enum { id: SymbolId },
    /// An `extern crate` declaration.
    ExternCrate { id: SymbolId },
    /// A function definition.
    Function {
        id: SymbolId,
        body: ResolvedBlock,
    },
    /// A trait implementation block.
    Impl {
        trait_id: Option<SymbolId>,
        type_id: SymbolId,
        items: Vec<ResolvedItem>,
    },
    /// A module declaration (`mod`).
    Module {
        id: SymbolId,
        items: Vec<ResolvedItem>,
    },
    /// A `static` item.
    Static { id: SymbolId },
    /// A `struct` definition.
    Struct { id: SymbolId },
    /// A `trait` definition.
    Trait { id: SymbolId },
    /// A `trait alias` definition.
    TraitAlias { id: SymbolId },
    /// A `type` alias definition.
    TypeAlias { id: SymbolId },
    /// A `union` definition.
    Union { id: SymbolId },
    /// A `use` declaration.
    Use { id: SymbolId },
    /// A foreign module (`extern "C" { ... }`).
    ForeignModule { id: SymbolId },
    /// A wasm-bindgen annotated module.
    WasmBindgenModule { id: SymbolId },
    /// An unknown/unsupported item type that couldn't be analyzed.
    /// Contains a description of the item for diagnostic purposes.
    Unknown { description: String },
}

/// Represents a single, fully resolved statement.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedStatement {
    /// A `let` binding, e.g., `let x: i32 = 5;`.
    Let {
        pattern: ResolvedPattern,
        resolved_type: ResolvedType,
        initializer: Option<Box<ResolvedExpression>>,
    },
    /// An expression used in a statement context (e.g., followed by a semicolon).
    Expression(Box<ResolvedExpression>),
    /// An item declaration within a block.
    Item(ResolvedItem),
}
