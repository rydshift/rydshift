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
    /// Where the place of each borrow of a part of a variable or referent lies in it, by
    /// the borrow's span, as rustc lays it out: what a back end that holds what is borrowed by
    /// value gives the reference's address by.
    #[serde(default)]
    pub placed_borrows: Vec<PlacedBorrow>,
    /// The same of each borrow of a part of a place whose type is generic, by the layouts its
    /// item is handed.
    #[serde(default)]
    pub handed_borrows: Vec<HandedBorrow>,
    /// Where each part a pattern binds by reference lies in what the pattern matches.
    #[serde(default)]
    pub bound_parts: Vec<BoundPart>,
    /// What each call hands the program's members the code it calls reaches (`Framing`).
    #[serde(default)]
    pub framings: Vec<Framing>,
    /// The borrows rustc promotes to a constant of their own, each of which lies in one static
    /// however often it is made.
    #[serde(default)]
    pub promoted_borrows: Vec<PromotedBorrow>,
    /// How the elements lie that each call of a standard getter at a span gives references to,
    /// where their types are known: what a back end that holds them by value places them by.
    #[serde(default)]
    pub element_layouts: Vec<(SpanId, ElementLayout)>,
    /// The same of each whose types are generic.
    pub handed_layouts: Vec<(SpanId, HandedLayout)>,
    /// The positions of each call of the standard library's at a span that hand a shared
    /// reference as a value of one of the callee's own type parameters, which it keeps as it is
    /// handed, where a parameter declared a reference is handed what that refers to.
    #[serde(default)]
    pub generic_operands: Vec<(SpanId, Vec<usize>)>,
}

/// How a collection's elements lie, as rustc lays out what holds them: in `Bytes`, a number where
/// their types are known.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ElementLayout<Bytes = u64> {
    /// In a row, `size` bytes each at `align`: a slice's, a vector's or a deque's. Elements of no
    /// size lie at their alignment.
    Row { size: Bytes, align: Bytes },
    /// In a hash table's entries of `size` bytes at `align`, the key `key` bytes into one and the
    /// value `value`. Entries of no size lie at their alignment, as hashbrown's buckets do.
    Entries {
        size: Bytes,
        align: Bytes,
        key: Bytes,
        value: Bytes,
    },
    /// In a B-tree's nodes of `node` bytes: keys of `key` bytes in a row from `keys`, and values
    /// of `value` bytes from `values`.
    Nodes {
        node: Bytes,
        key: Bytes,
        value: Bytes,
        keys: Bytes,
        values: Bytes,
    },
    /// In what holds one of them, of `size` bytes: an option's payload `first` bytes in, a
    /// result's `Ok` payload `first` and its `Err` payload `second`, and a cell's or a lock's value
    /// `first`, as a linked list's element does in its node.
    /// Where there is one, `second` is `first`.
    Payloads {
        size: Bytes,
        first: Bytes,
        second: Bytes,
    },
}

impl<Bytes> ElementLayout<Bytes> {
    /// The layout with each of its measures as `measure` gives it.
    pub fn measured<Measured>(
        self,
        mut measure: impl FnMut(Bytes) -> Option<Measured>,
    ) -> Option<ElementLayout<Measured>> {
        Some(match self {
            Self::Row { size, align } => ElementLayout::Row {
                size: measure(size)?,
                align: measure(align)?,
            },
            Self::Entries {
                size,
                align,
                key,
                value,
            } => ElementLayout::Entries {
                size: measure(size)?,
                align: measure(align)?,
                key: measure(key)?,
                value: measure(value)?,
            },
            Self::Nodes {
                node,
                key,
                value,
                keys,
                values,
            } => ElementLayout::Nodes {
                node: measure(node)?,
                key: measure(key)?,
                value: measure(value)?,
                keys: measure(keys)?,
                values: measure(values)?,
            },
            Self::Payloads {
                size,
                first,
                second,
            } => ElementLayout::Payloads {
                size: measure(size)?,
                first: measure(first)?,
                second: measure(second)?,
            },
        })
    }
}

/// How the elements lie of a collection of a generic type: as the layouts the item is handed at
/// `site` measure them.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct HandedLayout {
    pub site: crate::layout::LayoutSite,
    pub elements: ElementLayout<HandedBytes>,
}

/// A measure of the layout at `layout` among those a site hands.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum HandedBytes {
    Size {
        layout: usize,
    },
    Align {
        layout: usize,
    },
    /// How far into it `field` of `variant` lies.
    Field {
        layout: usize,
        variant: usize,
        field: usize,
    },
}

/// A borrow at `span` rustc promotes to a constant of its own, of `size` bytes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct PromotedBorrow {
    pub span: SpanId,
    pub size: u64,
}

/// What a call at `span` hands, while it runs, a method of the program's impl of another crate's
/// trait that the code it calls reaches and that keys a value by one of the method's own type
/// parameters, which that code's calls of the method hand none of: the layouts of those
/// parameters, in order, at `site`.
#[derive(serde::Serialize, serde::Deserialize, Clone, PartialEq, Eq, Debug)]
pub struct Framing {
    pub span: SpanId,
    pub member: SymbolId,
    pub site: crate::layout::LayoutSite,
    /// The positions no type of the calling code gives, whose layout fails where it is read.
    #[serde(default)]
    pub absent: Vec<usize>,
}

/// Where the place a borrow at `span` is of lies, `within` what it is a part of.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct PlacedBorrow {
    pub span: SpanId,
    pub within: crate::coercion::PlaceWithin,
}

/// The part of what a pattern matches that it binds to `local` by reference, which lies `within`
/// what is matched is a part of, or, `referred`, what it refers to: that itself, or the `element`
/// of the slice it is.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct BoundPart {
    pub local: LocalId,
    pub referred: bool,
    /// Whether the reference is one the pattern goes through inside what is matched, or the item
    /// or parameter the pattern takes apart: the innermost it goes through to the part.
    pub nested: bool,
    pub element: Option<BoundElement>,
    pub within: BoundWithin,
}

/// How the part a pattern binds lies in what it is measured from.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum BoundWithin {
    Laid(crate::coercion::PlaceWithin),
    /// By the layouts its item is handed for the binding at this span (`Body::handed_within`),
    /// where the types are generic.
    Handed(SpanId),
}

impl BoundWithin {
    /// The size of what the part is measured from, where rustc lays that out.
    pub fn laid_size(self) -> Option<u64> {
        match self {
            Self::Laid(within) => Some(within.size),
            Self::Handed(_) => None,
        }
    }
}

/// An element of a slice a pattern matches, aligned at `align`, where rustc lays it out: the one
/// at `index`, or `index` past the last back from the end. What the part it holds is measured from
/// is the element, whose size that says.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub struct BoundElement {
    pub index: u64,
    pub from_end: bool,
    pub align: Option<u64>,
}

/// A borrow at `span` of a part of a place whose type is generic, which lies `within` it as the
/// layouts its item is handed say.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct HandedBorrow {
    pub span: SpanId,
    pub within: crate::coercion::HandedWithin,
}

impl Body {
    /// The size of what the borrow at `span` borrows, where rustc promotes it to a constant of
    /// its own.
    pub fn promoted(&self, span: SpanId) -> Option<u64> {
        self.promoted_borrows
            .iter()
            .find(|promoted| promoted.span == span)
            .map(|promoted| promoted.size)
    }

    /// Where the part a pattern binds to `local` by reference lies, where every alternative that
    /// binds it binds the same part.
    pub fn bound_part(&self, local: LocalId) -> Option<BoundPart> {
        let mut found = self.bound_parts.iter().filter(|part| part.local == local);
        let first = found.next()?;
        found.all(|other| other == first).then_some(*first)
    }

    /// How the elements lie that the call of a standard getter at `span` gives references to.
    pub fn element_layout(&self, span: SpanId) -> Option<ElementLayout> {
        self.element_layouts
            .iter()
            .find_map(|(at, layout)| (*at == span).then_some(*layout))
    }

    /// The same where their types are generic.
    pub fn handed_layout(&self, span: SpanId) -> Option<&HandedLayout> {
        self.handed_layouts
            .iter()
            .find_map(|(at, layout)| (*at == span).then_some(layout))
    }

    /// Whether what the standard call or the index at `span` gives references to is laid out.
    pub fn lays_out(&self, span: SpanId) -> bool {
        self.element_layout(span).is_some() || self.handed_layout(span).is_some()
    }

    /// Whether the operand at `position` of the standard call at `span` hands a shared reference
    /// as a value of one of the callee's type parameters.
    pub fn generic_operand(&self, span: SpanId, position: usize) -> bool {
        self.generic_operands
            .iter()
            .any(|(at, positions)| *at == span && positions.contains(&position))
    }

    /// What the call at `span` hands the program's members the code it calls reaches.
    pub fn framings(&self, span: SpanId) -> impl Iterator<Item = &Framing> {
        self.framings
            .iter()
            .filter(move |framing| framing.span == span)
    }

    /// Where the place the borrow at `span` is of lies, where every borrow there is of
    /// the same part.
    pub fn borrow_within(&self, span: SpanId) -> Option<crate::coercion::PlaceWithin> {
        let mut found = self
            .placed_borrows
            .iter()
            .filter(|placed| placed.span == span)
            .map(|placed| placed.within);
        let first = found.next()?;
        found.all(|other| other == first).then_some(first)
    }

    /// Where the place the borrow at `span` borrows lies within what it is a part of, where their
    /// types are generic.
    pub fn handed_within(&self, span: SpanId) -> Option<&crate::coercion::HandedWithin> {
        let mut found = self
            .handed_borrows
            .iter()
            .filter(|handed| handed.span == span)
            .map(|handed| &handed.within);
        let first = found.next()?;
        found.all(|other| other == first).then_some(first)
    }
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
            placed_borrows: Vec::new(),
            handed_borrows: Vec::new(),
            bound_parts: Vec::new(),
            framings: Vec::new(),
            promoted_borrows: Vec::new(),
            element_layouts: Vec::new(),
            handed_layouts: Vec::new(),
            generic_operands: Vec::new(),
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
