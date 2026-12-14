//! Function bodies: locals, blocks and statements.

use super::call::Proof;
use super::expression::{Expression, ExpressionKind, Literal, TemporaryScope};
use super::pattern::{AlternativesId, Pattern};
use super::places::{Storage, stored_at};
use super::symbol::{LocalId, SpanId, SymbolId};
use super::types::{TraitObject, Type};

/// A variable or parameter of a body.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Local {
    /// The Rust name; several locals of one body may share it through shadowing.
    pub name: String,
    pub ty: Type,
    pub mutable: bool,
    pub span: SpanId,
    pub usage: LocalUsage,
    /// Where a local declared by `super let` is dropped: with the temporaries of the statement
    /// around its block. None for every other local, which is dropped with its own block.
    pub extended: Option<TemporaryScope>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocalInitialization {
    Initialized,
    Uninitialized,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct LocalUsage {
    pub initialization: LocalInitialization,
    pub moves: Vec<SpanId>,
    pub capture: Option<SpanId>,
    /// What of it raw pointers point at while it is assigned, if any.
    pub storage: Option<Box<Storage>>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum UnsupportedMoveKind {
    Partial(LocalId),
    Place,
    /// A temporary that is read in place and not moved, so it is dropped where its scope ends.
    Temporary,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub struct UnsupportedMove {
    pub span: SpanId,
    pub kind: UnsupportedMoveKind,
}

/// The payload of a variant of a standard enum.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub enum StdPayload {
    Some,
    Ok,
    Err,
    /// What a variant of a tagged standard enum holds: a `Poll` that is ready, a `Bound` that
    /// is not unbounded.
    Tagged,
    /// The entry an `Entry::Occupied` or an `Entry::Vacant` holds, which is the entry itself.
    Occupied,
    Vacant,
}

/// One step from a value to a part of it that can move out on its own.
#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub enum PartStep {
    /// A field of a variant of a struct or an enum, or of a tuple, whose variant is 0.
    Field {
        variant: usize,
        field: usize,
    },
    Payload(StdPayload),
    /// A field of a struct of the standard library's: `Reverse`'s value, a range's ends.
    StdField(super::expression::StdField),
    /// An element of an array, by its index: a pattern matches only an array of a length it
    /// knows.
    Element(usize),
}

/// When a part of a local moves out.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq)]
pub enum MoveSite {
    /// When the expression with this span is evaluated.
    Evaluated(SpanId),
    /// When a pattern has matched and the code it guards, which has this span, is entered.
    /// For a `let` with an `else`, the span is the initializer's.
    Matched(SpanId),
}

/// A part of a local that is moved out on its own, leaving the rest of the local in place.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PartialMove {
    pub site: MoveSite,
    /// The alternatives of or-patterns the part moves through: it moves when each of them
    /// matched through that one. Empty where it moves whichever matched.
    pub through: Vec<(AlternativesId, usize)>,
    pub local: LocalId,
    pub path: Vec<PartStep>,
}

/// The code of a function, with the locals it declares indexed by `LocalId`.
#[derive(serde::Serialize, serde::Deserialize, Debug)]
pub struct Body {
    pub locals: Vec<Local>,
    pub unsupported_moves: Vec<UnsupportedMove>,
    pub partial_moves: Vec<PartialMove>,
    pub value: Expression,
    /// The trait objects of the crate's traits its values hold, each once.
    pub objects: Vec<ObjectProofs>,
    /// The proof of each bound of an associated type generic over parameters of its own whose
    /// own associated type its values are of, as `<C::Span<V> as Described>::Part`, each once:
    /// the witness of the bound, which a back end that holds such a value as that witness gives
    /// it drops it through.
    pub erased: Vec<Proof>,
}

/// A trait object of a trait of the crate's that a value of a body holds, or that a part of one
/// or a method of its trait reaches, with the proofs of the bounds each method of the trait and
/// of its supertraits of the crate's declares of its own, at the object: what code that hands the
/// object to code holding the trait's parameters otherwise hands the methods the object is of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct ObjectProofs {
    pub object: TraitObject,
    /// Each method with bounds of its own.
    pub methods: Vec<MethodProofs>,
}

/// The proof of each bound a method of a trait object's trait declares of its own, as a call of
/// the method hands them, or none where one does not hold at the object: the method's entry in
/// the object's vtable is vacant, and nothing calls it.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct MethodProofs {
    pub method: SymbolId,
    pub proofs: Option<Vec<Proof>>,
}

impl Body {
    /// A body of no locals that evaluates to `()`: what code a back end generates around a
    /// function with no body of its own, an island's, is lowered in.
    pub fn empty(span: SpanId) -> Body {
        Body {
            locals: Vec::new(),
            unsupported_moves: Vec::new(),
            partial_moves: Vec::new(),
            objects: Vec::new(),
            erased: Vec::new(),
            value: Expression {
                kind: ExpressionKind::Literal(Literal::Unit),
                ty: Type::Unit,
                span,
            },
        }
    }

    pub fn local(&self, id: LocalId) -> Option<&Local> {
        self.locals.get(id.0)
    }

    /// What raw pointers point at of the place `target`, an assignment's, while it is assigned.
    pub fn storage_at(&self, target: &Expression) -> Option<&Storage> {
        stored_at(&self.locals, target)
    }

    pub fn moves_local_at(&self, id: LocalId, span: SpanId) -> bool {
        self.local(id)
            .is_some_and(|local| local.usage.moves.contains(&span))
    }

    /// The parts of locals that move at `site`.
    pub fn partial_moves_at(&self, site: MoveSite) -> impl Iterator<Item = &PartialMove> {
        self.partial_moves
            .iter()
            .filter(move |moved| moved.site == site)
    }

    /// The parts of `local` that move on their own somewhere in the body, each once.
    pub fn moved_parts(&self, local: LocalId) -> Vec<&[PartStep]> {
        let mut parts: Vec<&[PartStep]> = Vec::new();
        for moved in self
            .partial_moves
            .iter()
            .filter(|moved| moved.local == local)
        {
            if !parts.contains(&moved.path.as_slice()) {
                parts.push(&moved.path);
            }
        }
        parts
    }

    pub fn unsupported_move_at(&self, span: SpanId) -> Option<UnsupportedMoveKind> {
        self.unsupported_moves
            .iter()
            .find(|unsupported| unsupported.span == span)
            .map(|unsupported| unsupported.kind)
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Block {
    pub statements: Vec<Statement>,
    /// The expression the block evaluates to; without one its value is `()`.
    pub tail: Option<Box<Expression>>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum Statement {
    Let {
        pattern: Pattern,
        initializer: Option<Box<Expression>>,
        otherwise: Option<Block>,
    },
    /// An expression evaluated for its effects; its value is dropped.
    Expression(Expression),
}
