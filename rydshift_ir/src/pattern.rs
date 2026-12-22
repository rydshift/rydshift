//! Patterns.

use super::call::Proof;
use super::constructor::StdConstructor;
use super::expression::{Expression, Literal};
use super::places::Storage;
use super::symbol::{LocalId, SpanId, SymbolId};

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReferenceMutability {
    Shared,
    Mutable,
}

/// How a binding takes what it matches.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum BindingRead {
    /// Moves it out of the value matched.
    Move,
    /// Moves it out of a place that keeps the objects it holds (`CoercionKind::Relocated`).
    Relocated(Box<Storage>),
    /// Copies it, leaving the value matched whole.
    Copy {
        bound_parts: Vec<Proof>,
        span: SpanId,
    },
    /// Borrows it, leaving the value matched whole.
    Shared,
    /// Borrows it to change it, leaving the value matched whole.
    Mutable,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct SliceRest {
    pub pattern: Box<Pattern>,
    pub view: SliceRestView,
    pub span: SpanId,
}

/// An or-pattern, among those of the crate.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub struct AlternativesId(pub usize);

/// Whether a slice pattern matches an array, whose length is in its type, or a slice.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum SliceKind {
    Array { length: usize },
    Slice,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum SliceRestView {
    Shared(super::types::Type),
    Mutable(super::types::Type),
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Pattern {
    /// `_`: matches anything and binds nothing.
    Wildcard,
    /// `!`: matches no value of the uninhabited type.
    Never,
    Binding {
        local: LocalId,
        read: BindingRead,
    },
    BindingAt {
        local: LocalId,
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
        span: super::symbol::SpanId,
    },
    Range {
        low: Option<Literal>,
        high: Option<Literal>,
        inclusive: bool,
        ty: super::types::Type,
        span: super::symbol::SpanId,
    },
    /// Alternatives, the first that matches binding the names all of them bind. The id is
    /// what a part one of them moves out says it moved through.
    Or {
        id: AlternativesId,
        alternatives: Vec<Pattern>,
    },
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
    /// A deref pattern on a type that is not a box: `pattern` matches what `Deref::deref`, or
    /// `DerefMut::deref_mut`, gives a reference to. The value matched is borrowed into
    /// `operand`, which `call` is handed. A deref pattern on a box is the pattern on what the
    /// box holds, which the box is.
    DerefCall {
        operand: LocalId,
        call: Box<Expression>,
        mutability: ReferenceMutability,
        target: super::types::Type,
        pattern: Box<Pattern>,
    },
}

impl Pattern {
    /// Each local the pattern binds, with how it binds it, in the order the pattern writes them.
    pub fn bound_locals(&self) -> Vec<(LocalId, &BindingRead)> {
        match self {
            Pattern::Wildcard
            | Pattern::Never
            | Pattern::Literal { .. }
            | Pattern::Range { .. } => Vec::new(),
            Pattern::Binding { local, read } => vec![(*local, read)],
            Pattern::BindingAt {
                local,
                read,
                pattern,
            } => std::iter::once((*local, read))
                .chain(pattern.bound_locals())
                .collect(),
            Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => {
                pattern.bound_locals()
            }
            // Every alternative binds the same locals.
            Pattern::Or { alternatives, .. } => alternatives
                .first()
                .map(Self::bound_locals)
                .unwrap_or_default(),
            Pattern::Tuple(fields)
            | Pattern::Adt { fields, .. }
            | Pattern::StdAdt { fields, .. } => fields
                .iter()
                .flat_map(|(_, field)| field.bound_locals())
                .collect(),
            Pattern::Slice {
                prefix,
                rest,
                suffix,
                ..
            } => prefix
                .iter()
                .chain(rest.iter().map(|rest| rest.pattern.as_ref()))
                .chain(suffix)
                .flat_map(Self::bound_locals)
                .collect(),
        }
    }
}
