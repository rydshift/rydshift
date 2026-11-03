//! Expressions.

use super::body::{Block, PartStep};
use super::call::{Call, Proof};
use super::coercion::CoercionKind;
use super::constructor::StdConstructor;
use super::format::Piece;
use super::generics::GenericParamId;
use super::item::{ConstantRead, Param};
use super::operator::{BinaryOp, LogicalOp, UnaryOp};
use super::pattern::Pattern;
use super::std_item::StdType;
use super::symbol::{CallerLocation, LocalId, ScopeId, SpanId, SymbolId, TargetId};
use super::types::{CallerTracking, Type};

/// An expression, with the type of the value it produces.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Expression {
    pub kind: ExpressionKind,
    pub ty: Type,
    pub span: SpanId,
}

/// One step of an expression that names a place.
#[derive(Clone, Copy, Debug)]
pub enum PlaceStep<'ir> {
    Local(LocalId),
    /// A field of a struct, of an enum variant or of a tuple.
    Field(&'ir Expression),
    /// A field of a std type.
    StdField(&'ir Expression),
    Index {
        base: &'ir Expression,
        index: &'ir Expression,
    },
    Deref(&'ir Expression),
    /// A by-value read that copies the place it reads.
    Copy(&'ir Expression),
}

impl Expression {
    /// The place this expression names, one step at a time; `None` for a value.
    pub fn place_step(&self) -> Option<PlaceStep<'_>> {
        match &self.kind {
            ExpressionKind::Local(local) => Some(PlaceStep::Local(*local)),
            ExpressionKind::TupleField { base, .. } | ExpressionKind::Field { base, .. } => {
                Some(PlaceStep::Field(base))
            }
            ExpressionKind::StdField { base, .. } => Some(PlaceStep::StdField(base)),
            ExpressionKind::Index { base, index, .. } => Some(PlaceStep::Index { base, index }),
            ExpressionKind::Deref(inner) => Some(PlaceStep::Deref(inner)),
            ExpressionKind::Copy { operand, .. } => Some(PlaceStep::Copy(operand)),
            ExpressionKind::Literal(_)
            | ExpressionKind::Item(_)
            | ExpressionKind::Static(_)
            | ExpressionKind::StaticMut(_)
            | ExpressionKind::Function(_)
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Constant { .. }
            | ExpressionKind::TraitFunction { .. }
            | ExpressionKind::Unary { .. }
            | ExpressionKind::Cast(_)
            | ExpressionKind::Coerce { .. }
            | ExpressionKind::Binary { .. }
            | ExpressionKind::Logical { .. }
            | ExpressionKind::Let { .. }
            | ExpressionKind::Call { .. }
            | ExpressionKind::CallValue { .. }
            | ExpressionKind::Closure { .. }
            | ExpressionKind::Yield(_)
            | ExpressionKind::Scope { .. }
            | ExpressionKind::Temporary { .. }
            | ExpressionKind::Try { .. }
            | ExpressionKind::If { .. }
            | ExpressionKind::Match { .. }
            | ExpressionKind::For { .. }
            | ExpressionKind::Loop { .. }
            | ExpressionKind::Labelled { .. }
            | ExpressionKind::Break { .. }
            | ExpressionKind::Continue { .. }
            | ExpressionKind::Block(_)
            | ExpressionKind::Assign { .. }
            | ExpressionKind::AssignOp { .. }
            | ExpressionKind::Return(_)
            | ExpressionKind::Borrow { .. }
            | ExpressionKind::Tuple(_)
            | ExpressionKind::Array(_)
            | ExpressionKind::Repeat { .. }
            | ExpressionKind::Adt { .. }
            | ExpressionKind::StdAdt { .. }
            | ExpressionKind::Range { .. }
            | ExpressionKind::FormatArguments { .. }
            | ExpressionKind::IntegerCrossing { .. } => None,
        }
    }
}

/// Where a temporary is dropped.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TemporaryScope {
    /// When the scope with this id ends.
    Scope(ScopeId),
    /// With the locals of the enclosing block that are declared from this statement on.
    Block,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq)]
pub enum Literal {
    Unit,
    Bool(bool),
    Char(char),
    Str(String),
    Bytes(Vec<u8>),
    /// An integer by magnitude and sign; its type says how wide it is.
    Int {
        magnitude: u128,
        negative: bool,
    },
    /// Kept as its bits, which every float has, NaN and the infinities among them.
    Float(#[serde(with = "float_bits")] f64),
    /// A constant of the standard library that is a value of one of its types.
    Std(super::std_item::constant::StdConstant),
    /// A const parameter of the item, read as the value it stands for.
    ConstParameter(GenericParamId),
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Expression>,
    pub body: Expression,
}

impl Expression {
    /// The local this place is a part of, and the fields that lead from the local to it. A
    /// box is the value it holds, so what it holds is reached with no step. None when the
    /// place is reached through anything else: a dereference of a reference, an index.
    pub fn part_of_local(&self) -> Option<(LocalId, Vec<PartStep>)> {
        if let ExpressionKind::Local(local) | ExpressionKind::Temporary { local, .. } = &self.kind {
            return Some((*local, Vec::new()));
        }
        if let ExpressionKind::Deref(boxed) = &self.kind
            && matches!(boxed.ty, Type::Std(StdType::Box, _))
        {
            return boxed.part_of_local();
        }
        let (base, step) = if let ExpressionKind::TupleField { base, index } = &self.kind {
            (
                base,
                PartStep::Field {
                    variant: 0,
                    field: *index,
                },
            )
        } else if let ExpressionKind::Field {
            base,
            variant,
            field,
            ..
        } = &self.kind
        {
            (
                base,
                PartStep::Field {
                    variant: *variant,
                    field: *field,
                },
            )
        } else if let ExpressionKind::StdField { base, field } = &self.kind {
            (base, PartStep::StdField(*field))
        } else {
            return None;
        };
        let (local, mut path) = base.part_of_local()?;
        path.push(step);
        Some((local, path))
    }
}

#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub enum StdField {
    RangeStart,
    RangeEnd,
    /// `cmp::Reverse`'s one field.
    ReverseValue,
    /// `panic::AssertUnwindSafe`'s one field.
    AssertUnwindSafeValue,
}

/// How an array repeat makes each element.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RepeatedValue {
    /// A copy of the value, made once.
    Copied,
    /// The value evaluated again: a constant, which Rust repeats whether it is `Copy` or not.
    Evaluated,
}

/// What `?` is applied to, or what the function it returns from gives: the types whose `Try`
/// the translation makes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TryType {
    Option,
    Result,
    /// `Poll<Result<T, E>>`.
    PollResult,
    /// `Poll<Option<Result<T, E>>>`.
    PollOptionResult,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum ExpressionKind {
    Literal(Literal),
    Local(LocalId),
    Item(SymbolId),
    /// The place a static is.
    Static(SymbolId),
    /// The place a `static mut` is, which is read and written in place.
    StaticMut(SymbolId),
    /// A generic function of the crate as a value, with the arguments and proofs that choose
    /// what it is handed.
    Function(Call),
    Constructor {
        symbol: SymbolId,
        variant: usize,
        /// What a value it builds keeps for its destructor, as `Adt`'s.
        destructor: Vec<super::call::Proof>,
    },
    Constant {
        symbol: SymbolId,
        read: ConstantRead,
        /// The implementation that defines this associated constant.
        proof: Option<super::call::Proof>,
        /// Parts of a copied constant that are `Copy` through a bound in scope.
        bound_parts: Vec<super::call::Proof>,
    },
    /// A method of a trait of the crate's, named as a value: the method of the impl `proof`
    /// selects.
    TraitFunction {
        method: SymbolId,
        proof: Box<super::call::Proof>,
        /// What the method is handed for the generics it declares itself.
        own: super::call::MethodArguments,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expression>,
        caller: Option<CallerLocation>,
    },
    Cast(Box<Expression>),
    Coerce {
        kind: CoercionKind,
        operand: Box<Expression>,
    },
    /// A by-value read that Rust's `Copy` semantics duplicate.
    Copy {
        operand: Box<Expression>,
        /// Parts that are `Copy` through a bound in scope, one proof per distinct type.
        bound_parts: Vec<super::call::Proof>,
    },
    Binary {
        op: BinaryOp,
        lhs: Box<Expression>,
        rhs: Box<Expression>,
        /// The implementation of this operator, when the operator is a trait.
        proof: Option<super::call::Proof>,
        caller: Option<CallerLocation>,
    },
    Logical {
        op: LogicalOp,
        lhs: Box<Expression>,
        rhs: Box<Expression>,
    },
    Let {
        scrutinee: Box<Expression>,
        pattern: Pattern,
    },
    Call {
        call: Call,
        arguments: Vec<Expression>,
    },
    CallValue {
        callee: Box<Expression>,
        arguments: Vec<Expression>,
        /// How the call takes what it calls.
        receiver: CallReceiver,
        /// The location it hands a `#[track_caller]` closure it calls.
        caller: Option<CallerLocation>,
    },
    Closure {
        kind: ClosureKind,
        params: Vec<Param>,
        body: Box<Expression>,
        /// What the closure takes by value, in the order it captures it.
        captures: Vec<Capture>,
        /// How a clone of the closure copies what it took: the proof of `Clone` of each
        /// capture's value, in order. None where a clone may share it: the closure is not
        /// `Clone`, takes nothing, or takes only `Copy` values it never changes.
        clone: Option<Vec<Proof>>,
    },
    Yield(Box<Expression>),
    /// `operand?`, which returns a failure as what the function or block it is in gives.
    Try {
        operand: Box<Expression>,
        returns: TryType,
        error_conversion: Option<Proof>,
    },
    /// Temporaries that name `scope` are dropped when `value` has been computed, however that
    /// ends.
    Scope {
        scope: ScopeId,
        value: Box<Expression>,
    },
    /// A value used as a place. It lives in a temporary, which is dropped where `scope` says
    /// unless it is moved out first.
    Temporary {
        value: Box<Expression>,
        scope: TemporaryScope,
        /// The local that holds it where a part of it moves out on its own, which the rest of
        /// it is dropped through.
        local: LocalId,
    },
    If {
        /// The scope of the temporaries of an `if let` condition: the condition and `then`.
        scope: Option<ScopeId>,
        condition: Box<Expression>,
        then: Box<Expression>,
        otherwise: Option<Box<Expression>>,
    },
    Match {
        scrutinee: Box<Expression>,
        arms: Vec<MatchArm>,
    },
    For {
        id: TargetId,
        /// What each iteration binds: the item the iterator yields, held as a parameter of
        /// the loop's body is, and the pattern that takes it apart.
        item: Box<Param>,
        iterable: Box<Expression>,
        body: Box<Expression>,
        /// How the iterator yields its items, when it is not one of the standard library: a
        /// type of this crate, or a type parameter. `iterable` is then that iterator.
        iterator: Option<Proof>,
    },
    Loop {
        id: TargetId,
        body: Box<Expression>,
        source: LoopSource,
    },
    /// A block that a `break` leaves with its value.
    Labelled {
        id: TargetId,
        body: Box<Expression>,
    },
    Break {
        target: TargetId,
        value: Option<Box<Expression>>,
    },
    Continue {
        target: TargetId,
    },
    Block(Block),
    Assign {
        target: Box<Expression>,
        value: Box<Expression>,
    },
    /// `target op= value`.
    AssignOp {
        op: BinaryOp,
        target: Box<Expression>,
        value: Box<Expression>,
        caller: Option<CallerLocation>,
    },
    Return(Option<Box<Expression>>),
    Borrow {
        mutable: bool,
        place: Box<Expression>,
    },
    Deref(Box<Expression>),
    Tuple(Vec<Expression>),
    Array(Vec<Expression>),
    /// `[value; length]`; `value` is evaluated once and copied into each element.
    Repeat {
        value: Box<Expression>,
        length: super::types::ArrayLength,
        /// Parts of the element that are `Copy` through a bound in scope.
        bound_parts: Vec<super::call::Proof>,
        each: RepeatedValue,
    },
    /// A local struct or enum variant literal. Fields remain in evaluation order.
    Adt {
        symbol: SymbolId,
        variant: usize,
        /// What the value keeps for its destructor: the proofs of the bounds of its type's
        /// `Drop` impl, at the type's arguments. Empty where the type has no destructor.
        destructor: Vec<super::call::Proof>,
        fields: Vec<(usize, Expression)>,
        base: Option<Box<Expression>>,
        copied_base_fields: Vec<usize>,
        /// Parts of the copied base fields that are `Copy` through a bound in scope.
        bound_parts: Vec<super::call::Proof>,
    },
    StdAdt {
        constructor: StdConstructor,
        fields: Vec<Expression>,
    },
    Range {
        start: Box<Expression>,
        end: Box<Expression>,
    },
    Index {
        base: Box<Expression>,
        index: Box<Expression>,
        proof: super::call::Proof,
        /// The `IndexMut` implementation, when the base type has one.
        mutable: Option<Box<super::call::Proof>>,
        caller: Option<CallerLocation>,
    },
    /// `base.index` on a tuple.
    TupleField {
        base: Box<Expression>,
        index: usize,
    },
    Field {
        base: Box<Expression>,
        symbol: SymbolId,
        variant: usize,
        field: usize,
    },
    StdField {
        base: Box<Expression>,
        field: StdField,
    },
    /// `format_args!`: the decoded template and the array of its arguments.
    FormatArguments {
        template: Vec<Piece>,
        arguments: Box<Expression>,
    },
    /// `value`, handed to the standard function `callee` or given by it, with where the integers
    /// its signature has of its own are in it (`sites`): a back end whose program holds one of
    /// them otherwise than its runtime does converts it there.
    IntegerCrossing {
        value: Box<Expression>,
        sites: Vec<super::crossing::IntegerSite>,
        crossing: super::crossing::Crossing,
        callee: super::crossing::StdCallee,
    },
}

/// How a call of a value takes the value it calls.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum CallReceiver {
    /// `Fn::call`, `FnMut::call_mut` and a call of a function pointer leave it where it is.
    Borrowed,
    /// `FnOnce::call_once` consumes it: what it still owns is dropped when the call ends.
    Consumed,
}

/// A value a closure takes for its own when it is made: the local its body reads it through,
/// and the value that local starts as, read where the closure is made.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Capture {
    pub local: LocalId,
    pub value: Expression,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClosureKind {
    Function,
    /// An async body. A `#[track_caller]` one reports, at each step, the location the poll that
    /// resumed it was handed.
    Coroutine {
        caller: CallerTracking,
    },
}

/// A float as the bits of its value.
mod float_bits {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S: Serializer>(value: &f64, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_u64(value.to_bits())
    }

    pub fn deserialize<'de, D: Deserializer<'de>>(deserializer: D) -> Result<f64, D::Error> {
        u64::deserialize(deserializer).map(f64::from_bits)
    }
}

/// What wrote a `loop`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoopSource {
    Loop,
    /// rustc's `.await`: the future polled until it is ready, yielding while it is not.
    Await,
}
