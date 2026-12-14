//! Expressions.

use super::body::Block;
use super::call::{Call, ConstArgument, Proof};
use super::coercion::CoercionKind;
use super::constructor::StdConstructor;
use super::format::Piece;
use super::generics::GenericParamId;
use super::item::{ConstantRead, Param};
use super::layout::LayoutSite;
use super::operator::{BinaryOp, LogicalOp, UnaryOp};
use super::pattern::Pattern;
use super::std_item::StdType;
use super::std_item::process::ProcessType;
use super::symbol::{CallerLocation, LocalId, ScopeId, SpanId, SymbolId, TargetId};
use super::types::{CallerTracking, IntType, Type, Tys};

mod literal;
mod places;
mod structural;

pub use literal::Literal;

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

/// Where a temporary is dropped.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TemporaryScope {
    /// When the scope with this id ends.
    Scope(ScopeId),
    /// With the locals of the enclosing block that are declared from this statement on.
    Block,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct MatchArm {
    pub pattern: Pattern,
    pub guard: Option<Expression>,
    pub body: Expression,
}

#[derive(
    serde::Serialize, serde::Deserialize, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash,
)]
pub enum StdField {
    RangeStart,
    RangeEnd,
    /// `cmp::Reverse`'s one field.
    ReverseValue,
    /// `num::Wrapping`'s one field.
    WrappingValue,
    /// `num::Saturating`'s one field.
    SaturatingValue,
    /// What a `MaybeUninit` holds, once it is written.
    MaybeUninitValue,
    /// `panic::AssertUnwindSafe`'s one field.
    AssertUnwindSafeValue,
    /// `mpsc::SendError`'s one field, what the failed send was handed.
    SendErrorValue,
    /// `process::Output`'s fields: the status, then what the child wrote to each stream.
    OutputStatus,
    OutputStdout,
    OutputStderr,
    /// `process::Child`'s public fields: the pipe to its standard input, and those from its
    /// standard output and error.
    ChildStdin,
    ChildStdout,
    ChildStderr,
}

impl StdField {
    /// The public field of the struct `held` of `std::process` at `index`, in the order it
    /// declares them: a `Child` holds its process first.
    pub const fn of_process(held: ProcessType, index: usize) -> Option<Self> {
        match (held, index) {
            (ProcessType::Output, 0) => Some(Self::OutputStatus),
            (ProcessType::Output, 1) => Some(Self::OutputStdout),
            (ProcessType::Output, 2) => Some(Self::OutputStderr),
            (ProcessType::Child, 1) => Some(Self::ChildStdin),
            (ProcessType::Child, 2) => Some(Self::ChildStdout),
            (ProcessType::Child, 3) => Some(Self::ChildStderr),
            (
                ProcessType::Output
                | ProcessType::Child
                | ProcessType::Command
                | ProcessType::Stdio
                | ProcessType::ExitStatus
                | ProcessType::ChildStdin
                | ProcessType::ChildStdout
                | ProcessType::ChildStderr,
                _,
            ) => None,
        }
    }

    /// The public fields of the struct `held` of `std::process`.
    pub const fn process_fields(held: ProcessType) -> &'static [Self] {
        match held {
            ProcessType::Output => &[Self::OutputStatus, Self::OutputStdout, Self::OutputStderr],
            ProcessType::Child => &[Self::ChildStdin, Self::ChildStdout, Self::ChildStderr],
            ProcessType::Command
            | ProcessType::Stdio
            | ProcessType::ExitStatus
            | ProcessType::ChildStdin
            | ProcessType::ChildStdout
            | ProcessType::ChildStderr => &[],
        }
    }

    /// The type of a field of a struct of `std::process`, which no argument says; none for a
    /// field of another struct.
    pub fn process_type(self) -> Option<Type> {
        let process = |held| Type::Std(StdType::Process(held), Tys::new(Vec::new()));
        let piped = |held| Some(Type::Std(StdType::Option, Tys::new(vec![process(held)])));
        match self {
            Self::OutputStatus => Some(process(ProcessType::ExitStatus)),
            Self::OutputStdout | Self::OutputStderr => Some(Type::Std(
                StdType::Vec,
                Tys::new(vec![Type::Int(IntType::U8)]),
            )),
            Self::ChildStdin => piped(ProcessType::ChildStdin),
            Self::ChildStdout => piped(ProcessType::ChildStdout),
            Self::ChildStderr => piped(ProcessType::ChildStderr),
            Self::RangeStart
            | Self::RangeEnd
            | Self::ReverseValue
            | Self::WrappingValue
            | Self::MaybeUninitValue
            | Self::SaturatingValue
            | Self::AssertUnwindSafeValue
            | Self::SendErrorValue => None,
        }
    }
}

/// How an array repeat makes each element.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum RepeatedValue {
    /// A copy of the value, made once.
    Copied,
    /// The value evaluated again: a constant, which Rust repeats whether it is `Copy` or not.
    Evaluated,
}

/// What a value made here keeps for its destructor.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct Destructor {
    /// Proofs of the bounds of the type's `Drop` impl, at the type's arguments.
    pub proofs: Vec<Proof>,
    /// Layouts the impl's record hands `Drop::drop`, captured where the value is built.
    pub layouts: LayoutSite,
}

/// What `?` is applied to, or what the function it returns from gives: the types whose `Try`
/// the translation makes.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum TryType {
    Option,
    Result,
    /// `ControlFlow<B, C>`, whose residual carries `B`.
    ControlFlow,
    /// `Poll<Result<T, E>>`.
    PollResult,
    /// `Poll<Option<Result<T, E>>>`.
    PollOptionResult,
    /// The result of a short-circuiting fold an impl writes its own of, which the runtime holds
    /// as its flow: `?` returns what stops it as what the fold gives.
    Flow,
}

/// What code that names a constant computed in another item gives a const parameter of that item.
#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub struct GivenConstant {
    pub param: GenericParamId,
    pub ty: Type,
    pub argument: ConstArgument,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug)]
pub enum ExpressionKind {
    Literal(Literal),
    /// The constant of this `key` (`Crate::computed_constant`), where each const parameter of the item
    /// it is written in is what `constants` gives it.
    Computed {
        key: String,
        constants: Vec<GivenConstant>,
    },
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
        destructor: Option<Destructor>,
    },
    Constant {
        symbol: SymbolId,
        read: ConstantRead,
        /// The implementation that defines this associated constant.
        proof: Option<Box<super::call::Proof>>,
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
        /// Where a method that tracks its caller reports a panic, as the value's use says.
        caller: Option<CallerLocation>,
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
        proof: Option<Box<super::call::Proof>>,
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
        /// The location a tracked function item reports when called through an `Fn` trait.
        trait_caller: Option<CallerLocation>,
    },
    Closure {
        kind: ClosureKind,
        params: Vec<Param>,
        body: Box<Expression>,
        /// What the closure takes by value, in the order it captures it.
        captures: Vec<Capture>,
        /// The parts of locals it borrows shared, each read through a local of its own that its
        /// body names: what borrows it is what the closure holds.
        lent: Vec<Capture>,
        /// The whole locals it borrows shared, which its body names as they are.
        borrowed: Vec<LocalId>,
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
        error_conversion: Option<Box<Proof>>,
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
        iterator: Option<Box<Proof>>,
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
        /// What the value keeps for its destructor. None where the type has no destructor.
        destructor: Option<Destructor>,
        fields: Vec<(usize, Expression)>,
        base: Option<Box<Expression>>,
        copied_base_fields: Vec<usize>,
        /// Parts of the copied base fields that are `Copy` through a bound in scope.
        bound_parts: Vec<super::call::Proof>,
        /// The proof of each bound the type declares, at the arguments it is built at: what a
        /// type that holds a parameter in the form its bounds erase it to builds that form by.
        proofs: Vec<super::call::Proof>,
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
        proof: Box<super::call::Proof>,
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
    /// A function of the standard library made a value: it captures nothing, and is the same
    /// function wherever a program evaluates it, which a worker's message can name.
    StandardFunction,
    /// An async closure: a function that gives the future its body makes. What a call that consumes
    /// it leaves it holding goes to that future, which may borrow it.
    AsyncFunction,
    /// An async body. A `#[track_caller]` one reports, at each step, the location the poll that
    /// resumed it was handed.
    Coroutine {
        caller: CallerTracking,
    },
}

/// What wrote a `loop`.
#[derive(serde::Serialize, serde::Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum LoopSource {
    Loop,
    /// rustc's `.await`: the future polled until it is ready, yielding while it is not.
    Await,
}
