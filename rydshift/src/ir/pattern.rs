//! Patterns.

use super::call::Proof;
use super::expression::{Literal, StdConstructor};
use super::symbol::{LocalId, SpanId, SymbolId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BindingMode {
    ByValue,
    BySharedReference,
    ByMutableReference,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceMutability {
    Shared,
    Mutable,
}

#[derive(Clone, Debug)]
pub enum BindingRead {
    Move,
    Copy {
        bound_parts: Vec<Proof>,
        span: SpanId,
    },
}

#[derive(Clone, Debug)]
pub struct SliceRest {
    pub pattern: Box<Pattern>,
    pub view: SliceRestView,
    pub span: SpanId,
}

/// Whether a slice pattern matches an array, whose length is in its type, or a slice.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliceKind {
    Array,
    Slice,
}

#[derive(Clone, Debug)]
pub enum SliceRestView {
    Shared(super::types::Type),
    Mutable(super::types::Type),
}

#[derive(Clone, Debug)]
pub enum Pattern {
    /// `_`: matches anything and binds nothing.
    Wildcard,
    Binding {
        local: LocalId,
        mode: BindingMode,
        read: BindingRead,
    },
    BindingAt {
        local: LocalId,
        mode: BindingMode,
        read: BindingRead,
        pattern: Box<Pattern>,
    },
    Deref {
        pattern: Box<Pattern>,
        mutability: ReferenceMutability,
        pointee: super::types::Type,
    },
    Literal {
        value: Literal,
        ty: super::types::Type,
    },
    Range {
        low: Option<Literal>,
        high: Option<Literal>,
        inclusive: bool,
        ty: super::types::Type,
    },
    Or(Vec<Pattern>),
    /// A tuple pattern's explicitly matched fields, by tuple index.
    Tuple(Vec<(usize, Pattern)>),
    Slice {
        kind: SliceKind,
        prefix: Vec<Pattern>,
        rest: Option<SliceRest>,
        suffix: Vec<Pattern>,
    },
    Adt {
        symbol: SymbolId,
        variant: usize,
        fields: Vec<(usize, Pattern)>,
        /// The type of the value this pattern matches, arguments included.
        ty: super::types::Type,
    },
    StdAdt {
        constructor: StdConstructor,
        fields: Vec<(usize, Pattern)>,
        ty: super::types::Type,
    },
}
