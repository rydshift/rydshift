//! Expressions.

use super::body::{Block, PartStep};
use super::call::{Call, Proof};
use super::format::Piece;
use super::generics::GenericParamId;
use super::item::{ConstantRead, Param};
use super::operator::{BinaryOp, LogicalOp, UnaryOp};
use super::pattern::Pattern;
use super::std_item::StdType;
use super::symbol::{LocalId, ScopeId, SpanId, SymbolId, TargetId};
use super::types::Type;

/// An expression, with the type of the value it produces.
#[derive(Clone, Debug)]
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
            | ExpressionKind::Function(_)
            | ExpressionKind::Constructor { .. }
            | ExpressionKind::Constant { .. }
            | ExpressionKind::StdFunction(_)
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
            | ExpressionKind::FormatArguments { .. } => None,
        }
    }
}

/// Where a temporary is dropped.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum TemporaryScope {
    /// When the scope with this id ends.
    Scope(ScopeId),
    /// With the locals of the enclosing block that are declared from this statement on.
    Block,
}

#[derive(Clone, Debug, PartialEq)]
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
    Float(f64),
    /// A constant of the standard library that is a value of one of its types.
    Std(super::std_item::constant::StdConstant),
    /// A const parameter of the item, read as the value it stands for.
    ConstParameter(GenericParamId),
}

#[derive(Clone, Debug)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Expression>,
    pub body: Expression,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StdConstructor {
    OptionNone,
    OptionSome,
    ResultOk,
    ResultErr,
    OrderingLess,
    OrderingEqual,
    OrderingGreater,
    /// A variant of `fmt::Alignment`.
    Alignment(super::format::Align),
    AssertEq,
    AssertNe,
    AssertMatch,
    Reverse,
    RangeFull,
    PhantomData,
    PollReady,
    PollPending,
}

impl Expression {
    /// The local this place is a part of, and the fields that lead from the local to it. A
    /// box is the value it holds, so what it holds is reached with no step. None when the
    /// place is reached through anything else: a dereference of a reference, an index.
    pub fn part_of_local(&self) -> Option<(LocalId, Vec<PartStep>)> {
        if let ExpressionKind::Local(local) = &self.kind {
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
        } else {
            return None;
        };
        let (local, mut path) = base.part_of_local()?;
        path.push(step);
        Some((local, path))
    }
}

impl StdConstructor {
    pub fn parse(ty: super::std_item::StdType, variant: &str) -> Option<Self> {
        use super::std_item::StdType;

        if ty == StdType::Option {
            return match variant {
                "None" => Some(Self::OptionNone),
                "Some" => Some(Self::OptionSome),
                _ => None,
            };
        }
        if ty == StdType::Result {
            return match variant {
                "Ok" => Some(Self::ResultOk),
                "Err" => Some(Self::ResultErr),
                _ => None,
            };
        }
        if ty == StdType::Ordering {
            return match variant {
                "Less" => Some(Self::OrderingLess),
                "Equal" => Some(Self::OrderingEqual),
                "Greater" => Some(Self::OrderingGreater),
                _ => None,
            };
        }
        if ty == StdType::Alignment {
            return match variant {
                "Left" => Some(Self::Alignment(super::format::Align::Left)),
                "Right" => Some(Self::Alignment(super::format::Align::Right)),
                "Center" => Some(Self::Alignment(super::format::Align::Center)),
                _ => None,
            };
        }
        if ty == StdType::AssertKind {
            return match variant {
                "Eq" => Some(Self::AssertEq),
                "Ne" => Some(Self::AssertNe),
                "Match" => Some(Self::AssertMatch),
                _ => None,
            };
        }
        if ty == StdType::Reverse && variant == "Reverse" {
            return Some(Self::Reverse);
        }
        if ty == StdType::RangeFull && variant == "RangeFull" {
            return Some(Self::RangeFull);
        }
        if ty == StdType::PhantomData && variant == "PhantomData" {
            return Some(Self::PhantomData);
        }
        if ty == StdType::Poll {
            return match variant {
                "Ready" => Some(Self::PollReady),
                "Pending" => Some(Self::PollPending),
                _ => None,
            };
        }
        None
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StdField {
    RangeStart,
    RangeEnd,
}

#[derive(Clone, Debug)]
pub enum ExpressionKind {
    Literal(Literal),
    Local(LocalId),
    Item(SymbolId),
    /// The place a static is.
    Static(SymbolId),
    /// A generic function of the crate as a value, with the arguments and proofs that choose
    /// what it is handed.
    Function(Call),
    Constructor {
        symbol: SymbolId,
        variant: usize,
    },
    Constant {
        symbol: SymbolId,
        read: ConstantRead,
        /// The implementation that defines this associated constant.
        proof: Option<super::call::Proof>,
        /// Parts of a copied constant that are `Copy` through a bound in scope.
        bound_parts: Vec<super::call::Proof>,
    },
    StdFunction(super::std_item::StdItem),
    /// A trait method named as a value: the method of the impl `proof` selects.
    TraitFunction {
        method: super::call::TraitMethodId,
        proof: super::call::Proof,
        /// What the method is handed for the generics it declares itself.
        own: super::call::MethodArguments,
    },
    Unary {
        op: UnaryOp,
        operand: Box<Expression>,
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
    },
    Closure {
        kind: ClosureKind,
        params: Vec<Param>,
        body: Box<Expression>,
        /// The locals the closure takes by value, in the order it captures them.
        captures: Vec<LocalId>,
    },
    Yield(Box<Expression>),
    Try {
        operand: Box<Expression>,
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
        pattern: Pattern,
        iterable: Box<Expression>,
        body: Box<Expression>,
        /// How the iterator yields its items, when it is not one of the standard library: a
        /// type of this crate, or a type parameter. `iterable` is then that iterator.
        iterator: Option<Proof>,
    },
    Loop {
        id: TargetId,
        body: Box<Expression>,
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
    },
    /// A local struct or enum variant literal. Fields remain in evaluation order.
    Adt {
        symbol: SymbolId,
        variant: usize,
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
}

/// How a call of a value takes the value it calls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CallReceiver {
    /// `Fn::call`, `FnMut::call_mut` and a call of a function pointer leave it where it is.
    Borrowed,
    /// `FnOnce::call_once` consumes it: what it still owns is dropped when the call ends.
    Consumed,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum ClosureKind {
    Function,
    Coroutine,
}

#[derive(Clone, Debug)]
pub enum CoercionKind {
    Unsize,
    ReifyFunctionPointer,
    ClosureFunctionPointer,
    UnsafeFunctionPointer,
    FunctionTraitObject,
    TraitObject {
        trait_id: super::call::TraitId,
        proof: Box<Proof>,
        /// The concrete type, when the trait object owns its value and so drops it.
        owned: Option<Type>,
    },
    TraitObjectUpcast {
        proof: Box<Proof>,
    },
}
