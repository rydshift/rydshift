//! # Semantic Intermediate Representation for Patterns
//!
//! This module defines the IR for patterns, which are used in constructs
//! like `let` bindings and `match` arms to inspect and deconstruct values.

use crate::semantic::{ResolvedExpression, ResolvedLiteral, SymbolId};

/// Represents a resolved pattern from a `let` binding or `match` arm.
///
/// The purpose of a pattern is to bind values to new variables. This IR
/// captures the structure of these bindings after they have been fully
/// resolved by the semantic analyzer.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedPattern<'id> {
    /// A simple identifier pattern, which binds a value to a single variable.
    /// Example: `let x = 5;`, where `x` is the identifier pattern.
    Identifier {
        /// The name of the variable being bound.
        name: String,
        /// The unique `SymbolId` assigned to this new variable. This ID links
        /// the pattern to the variable's entry in the central symbol table.
        id: SymbolId,
        /// Indicates if the binding is by reference (`ref`).
        is_ref: bool,
        /// Indicates if the binding is mutable (`mut`).
        is_mut: bool,
    },

    /// A tuple pattern, used for destructuring tuples.
    /// Example: `let (a, b) = (1, 2);`
    Tuple(Vec<ResolvedPattern<'id>>),

    /// A tuple struct pattern, used for destructuring tuple structs.
    /// Example: `let Point(x, y) = point;`
    TupleStruct {
        /// The name of the struct type being destructured.
        struct_name: String,
        /// The patterns for each tuple field.
        patterns: Vec<ResolvedPattern<'id>>,
    },

    /// A struct pattern, used for destructuring structs.
    /// Example: `let MyStruct { field_a, field_b: new_name } = s;`
    Struct {
        /// The unique `SymbolId` of the struct type being destructured.
        struct_id: SymbolId,
        /// A list of fields to destructure. Each tuple contains the
        /// field's name and the pattern to apply to its value.
        fields: Vec<(String, ResolvedPattern<'id>)>,
        /// If `true`, allows non-exhaustiveness (`..`).
        has_rest: bool,
    },

    /// A literal value in a pattern, e.g., `0`, `"hello"`, `true`.
    /// Used in `match` arms: `case 0: ...`
    Literal(ResolvedLiteral),

    /// A wildcard pattern `_` that ignores a value.
    Wildcard,

    /// An "at" pattern, e.g., `name @ Some(_)`. Binds the whole value to `name`
    /// while also matching it against the subpattern.
    At {
        id: SymbolId,
        name: String,
        subpattern: Box<ResolvedPattern<'id>>,
    },

    /// A range pattern, e.g., `'a'..='z'` or `1..5`.
    Range {
        start: Box<ResolvedExpression<'id>>,
        end: Box<ResolvedExpression<'id>>,
        inclusive: bool, // `..=` vs `..`
    },

    /// An or-pattern, e.g., `Some(1) | Some(2)`.
    Or(Vec<ResolvedPattern<'id>>),

    /// A slice pattern, e.g., `[first, .., last]`.
    Slice {
        front: Vec<ResolvedPattern<'id>>,
        /// The optional `..` part, which can bind the rest of the slice to a name.
        middle: Option<SymbolId>,
        back: Vec<ResolvedPattern<'id>>,
    },

    /// An enum variant pattern, e.g., `Some(x)`, `None`, `Message::Move { x, y }`.
    EnumVariant {
        /// The enum type name (e.g., "Option", "Message")
        enum_name: String,
        /// The variant name (e.g., "Some", "None", "Move")
        variant_name: String,
        /// The kind of variant pattern
        variant_pattern: EnumVariantPattern<'id>,
    },
}

/// Represents the pattern inside an enum variant match
#[derive(Debug, Clone, PartialEq)]
pub enum EnumVariantPattern<'id> {
    /// Unit variant: `None`, `Quit`
    Unit,
    /// Tuple variant: `Some(x)`, `Move(x, y)`
    Tuple(Vec<ResolvedPattern<'id>>),
    /// Struct variant: `Move { x, y }`
    Struct(Vec<(String, ResolvedPattern<'id>)>),
}
