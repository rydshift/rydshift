//! A small Swift syntax tree: what the back end builds, and `print` writes as source.

mod abort;
pub(crate) mod apart;
mod bodies;
mod build;
mod held;
pub mod names;
mod print;
pub mod throws;

pub use abort::{aborting, removing_unread};
pub use held::holding_closures;
pub use print::print_file;

/// A source file of one Swift module.
pub struct File {
    pub imports: Vec<String>,
    pub declarations: Vec<Declaration>,
}

pub enum Declaration {
    Function(Function),
    /// A declaration of the main actor's: what it declares runs there, a local function in it
    /// too, and a witness's conformances are isolated to it.
    MainActor(Box<Declaration>),
    /// The program's entry, `@main`, a caseless enum of the function `main`.
    Entry(Function),
    /// A caseless enum that holds what is declared in it: a Rust module.
    Namespace {
        name: String,
        members: Vec<Declaration>,
    },
    /// What a file adds to a type another declaration declares: the type at `path`.
    Extension {
        path: Vec<String>,
        requirements: Vec<Requirement>,
        members: Vec<Declaration>,
    },
    /// The type at `path` made to conform to `protocol`, where `requirements` hold: a type of
    /// the crate's that conforms to a protocol of Swift's itself.
    Conformance {
        path: Vec<String>,
        protocol: Type,
        requirements: Vec<Requirement>,
        members: Vec<Declaration>,
    },
    Struct {
        name: String,
        generics: Vec<String>,
        conforms: Vec<Type>,
        requirements: Vec<Requirement>,
        members: Vec<Declaration>,
    },
    /// A struct whose generic parameters may conform to protocols.
    GenericStruct {
        name: String,
        generics: Vec<Generic>,
        conforms: Vec<Type>,
        requirements: Vec<Requirement>,
        members: Vec<Declaration>,
    },
    Enum {
        name: String,
        generics: Vec<String>,
        requirements: Vec<Requirement>,
        cases: Vec<Case>,
        members: Vec<Declaration>,
    },
    /// A stored property of a value of the type.
    Stored {
        name: String,
        ty: Type,
    },
    /// A computed property: what reading it runs, and what writing it runs with `newValue`.
    Computed {
        name: String,
        ty: Type,
        get: Vec<Statement>,
        set: Option<Vec<Statement>>,
    },
    /// A computed property of the type itself: what reading it runs.
    StaticComputed {
        name: String,
        ty: Type,
        get: Vec<Statement>,
    },
    Initializer {
        params: Vec<Param>,
        body: Vec<Statement>,
    },
    /// An initializer that overrides its superclass's of the same parameters.
    OverridingInitializer {
        params: Vec<Param>,
        body: Vec<Statement>,
    },
    Override(Function),
    Private(Function),
    /// A static property of a namespace, made of `value` the first time it is read, and read and
    /// written by any thread: Rust holds a static to `Sync` and a `static mut` to `unsafe`.
    Static {
        name: String,
        ty: Type,
        value: Expression,
    },
    /// A protocol: what a type that conforms to it has.
    Protocol {
        name: String,
        primary_associated: Vec<String>,
        conforms: Vec<Type>,
        /// What its `where` clause asks of the associated types of what it refines.
        requirements: Vec<Requirement>,
        members: Vec<Declaration>,
    },
    /// `associatedtype name: conforms where ..` of a protocol.
    AssociatedType {
        name: String,
        conforms: Option<Type>,
        default: Option<Type>,
        requirements: Vec<Requirement>,
    },
    TypeAlias {
        name: String,
        ty: Type,
    },
    /// A final class of Objective-C's, `superclass`'s, that conforms to `conforms`: an adapter,
    /// which is the main actor's.
    Class {
        name: String,
        superclass: Type,
        conforms: Vec<Type>,
        members: Vec<Declaration>,
    },
    /// A generated async state machine.
    FinalClass {
        name: String,
        generics: Vec<Generic>,
        superclass: Type,
        requirements: Vec<Requirement>,
        members: Vec<Declaration>,
    },
    /// What an object runs as it is freed, on the actor it is isolated to.
    Deinit(Vec<Statement>),
    /// A caseless enum that conforms to `conforms`: the witness of an impl.
    Witness {
        name: String,
        generics: Vec<Generic>,
        conforms: Vec<Type>,
        requirements: Vec<Requirement>,
        members: Vec<Declaration>,
    },
}

/// A generic parameter, with the protocol it conforms to.
#[derive(Clone, Debug)]
pub struct Generic {
    pub name: String,
    pub conforms: Option<Type>,
}

/// `left == right` or `left: right`, of a `where` clause.
#[derive(Clone, Debug)]
pub struct Requirement {
    pub left: Type,
    pub relation: Relation,
    pub right: Type,
}

/// What a `where` clause requires of its left type.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Relation {
    /// That it is the right one: `==`.
    Same,
    /// That it conforms to the right one, a protocol: `:`.
    Conforms,
}

/// A case of an enum: its name and what it holds, each labelled or not.
pub struct Case {
    pub name: String,
    pub fields: Vec<(Option<String>, Type)>,
}

#[derive(Clone, Debug)]
pub struct Function {
    pub name: String,
    pub is_static: bool,
    pub generics: Vec<Generic>,
    pub params: Vec<Param>,
    /// What the function throws, when it throws.
    pub throws: Option<Throws>,
    pub output: Type,
    pub requirements: Vec<Requirement>,
    /// What it runs; none for a protocol's requirement.
    pub body: Option<Vec<Statement>>,
}

#[derive(Clone, Debug)]
pub struct Param {
    /// The name a call gives the argument, `None` for one it gives no name: `_`.
    pub label: Option<String>,
    pub name: String,
    pub ty: Type,
    pub inout: bool,
    /// Whether a function parameter may escape the call.
    pub escaping: bool,
}

#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Type {
    /// A type by its path, with its generic arguments: `Swift.Int32`, `RydshiftMirror.Panic`.
    Named {
        path: Vec<String>,
        arguments: Vec<Type>,
    },
    Tuple(Vec<Type>),
    /// The metatype of a type: `W.Type`.
    Metatype(Box<Type>),
    /// A function or a closure: `(A, B) throws(E) -> R`.
    Function {
        params: Vec<Type>,
        throws: Option<Box<Type>>,
        output: Box<Type>,
    },
    /// The type that conforms to the protocol an extension is of: `Self`.
    Conforming,
    /// A value of any type at all: `Any`, which a name of the program's never is.
    Any,
    /// A value of any type that conforms to a protocol: `any Swift.Error`.
    Existential(Box<Type>),
    /// A value of one type only the code that made it knows, which conforms to each protocol:
    /// `some SwiftUI.View`.
    Opaque(Vec<Type>),
    /// A type declared in another, with its own generic arguments:
    /// `RydshiftMirror.Vec<Swift.Int32>.Debug<..>`.
    Member {
        base: Box<Type>,
        name: String,
        arguments: Vec<Type>,
    },
}

#[derive(Clone, Debug)]
pub enum Statement {
    Let {
        name: String,
        ty: Option<Type>,
        value: Option<Expression>,
    },
    Var {
        name: String,
        ty: Option<Type>,
        value: Option<Expression>,
    },
    Expression(Expression),
    /// `target = value`, or `target op= value`.
    Assign {
        target: Expression,
        value: Expression,
    },
    Return(Option<Expression>),
    /// `throw value`.
    Throw(Expression),
    If {
        condition: Expression,
        then: Vec<Statement>,
        otherwise: Option<Vec<Statement>>,
    },
    Switch {
        value: Expression,
        cases: Vec<(Literal, Vec<Statement>)>,
        default: Vec<Statement>,
    },
    /// `while true`, which only a `break` leaves.
    Loop {
        label: Option<String>,
        body: Vec<Statement>,
    },
    /// `for name: ty in sequence { .. }`.
    ForIn {
        label: Option<String>,
        name: String,
        ty: Type,
        sequence: Expression,
        body: Vec<Statement>,
    },
    /// `while let name: ty = value { .. }`: until `value`, an optional, is `nil`.
    WhileLet {
        label: Option<String>,
        name: String,
        ty: Type,
        value: Expression,
        body: Vec<Statement>,
    },
    Break(Option<String>),
    Continue(Option<String>),
    /// `if case .name(let a, _) = value { .. }`: a binding of each field named, `_` for each
    /// other; no fields at all matches the case whatever it holds.
    IfCase {
        case: String,
        bindings: Vec<Option<String>>,
        value: Expression,
        then: Vec<Statement>,
    },
    /// `if #available(platform version, *) { then } else { otherwise }`.
    IfAvailable {
        platform: &'static str,
        version: String,
        then: Vec<Statement>,
        otherwise: Vec<Statement>,
    },
    /// `do { .. }`, labelled where a `break` leaves it, with what a throw in it runs.
    Do {
        label: Option<String>,
        body: Vec<Statement>,
        catch: Option<Catch>,
    },
    /// A function of the scope it is declared in, which reads and writes what the scope has.
    Local(Function),
    /// `defer { .. }`: what runs as the scope it is in ends, however it ends.
    Defer(Vec<Statement>),
    /// Where an async body suspends, until the poll after: `into` is set to that poll's context.
    /// The lowering of the body splits it here into steps, so none is printed.
    Suspend {
        into: String,
    },
}

impl Statement {
    /// Whether the statement declares a name in the scope it is in.
    pub fn declares(&self) -> bool {
        match self {
            Statement::Let { .. } | Statement::Var { .. } => true,
            Statement::Expression(_)
            | Statement::Assign { .. }
            | Statement::Return(_)
            | Statement::Throw(_)
            | Statement::If { .. }
            | Statement::Switch { .. }
            | Statement::Loop { .. }
            | Statement::ForIn { .. }
            | Statement::WhileLet { .. }
            | Statement::Break(_)
            | Statement::Continue(_)
            | Statement::IfCase { .. }
            | Statement::IfAvailable { .. }
            | Statement::Do { .. }
            | Statement::Defer(_)
            | Statement::Suspend { .. } => false,
            Statement::Local(_) => true,
        }
    }
}

/// What a `do` runs when what it holds throws: the error bound to `name`.
#[derive(Clone, Debug)]
pub struct Catch {
    pub name: String,
    /// What the `do` throws, which the error is: `do throws(T)`.
    pub thrown: Type,
    pub body: Vec<Statement>,
}

#[derive(Clone, Debug)]
pub enum Expression {
    Name(String),
    Member(Box<Expression>, String),
    Call {
        callee: Box<Expression>,
        arguments: Vec<Argument>,
    },
    /// `try value`, of what throws as `thrown` says.
    Try {
        thrown: Thrown,
        value: Box<Expression>,
    },
    /// `await value`.
    Await(Box<Expression>),
    Literal(Literal),
    Binary {
        operator: &'static str,
        lhs: Box<Expression>,
        rhs: Box<Expression>,
    },
    Prefix {
        operator: &'static str,
        operand: Box<Expression>,
    },
    Tuple(Vec<Expression>),
    Array(Vec<Expression>),
    /// A type as what is called or reached through: `Swift.Int32` of `Swift.Int32(value)`.
    TypeName(Type),
    /// A member of the type the context expects: `.left`.
    Implicit(String),
    /// The value a member is of: `self`.
    SelfValue,
    /// `super.init()`: a class's initializer calling its superclass's.
    SuperInit,
    /// What an optional holds, which it is known to hold: `value!`.
    Forced(Box<Expression>),
    /// The place an `inout` parameter is handed: `&place`.
    InOut(Box<Expression>),
    /// Every element of `base`, as a slice: `base[...]`.
    Whole(Box<Expression>),
    /// `base[index]`.
    Subscript {
        base: Box<Expression>,
        index: Box<Expression>,
    },
    /// `base[label: argument, ..]`: a subscript a type declares, called with its labels.
    Indexed {
        base: Box<Expression>,
        arguments: Vec<Argument>,
    },
    /// `(value as T)`, or `(value as? T)`: a class as one it inherits from, or as one that
    /// inherits from it where it is one.
    Cast {
        value: Box<Expression>,
        ty: Type,
        cast: Cast,
    },
    /// A function of the program named as a value, at its function type `ty`: written as `value`
    /// is, and held in a constant of `ty` before a call is handed it (`held.rs`).
    FunctionValue {
        value: Box<Expression>,
        ty: Type,
    },
    /// A type as a value: `Swift.Int32.self`.
    Metatype(Type),
    /// A literal read as `ty`: `(5 as Swift.Int32)`. Swift gives a literal the type of its
    /// context, which this makes the one Rust gave it.
    Typed {
        literal: Literal,
        ty: Type,
    },
    Closure {
        params: Vec<(String, Type)>,
        throws: Option<Throws>,
        output: Type,
        body: Vec<Statement>,
    },
    /// A closure of no parameters that awaits what it calls: `{ () async throws(T) -> O in .. }`.
    Asynchronous {
        throws: Option<Throws>,
        output: Type,
        body: Vec<Statement>,
    },
}

/// What a `try` covers a throw of: what decides whether a program that aborts on a panic keeps
/// it, as only a panic stops throwing there.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Thrown {
    /// A panic, which unwinds.
    Panic,
    /// The cancellation of a future dropped while its body is suspended, which unwinds the body
    /// whatever the program does with a panic: a resumption's reads.
    Cancellation,
    /// An error of the platform's, which a binding gives as a `Result`.
    Platform,
}

/// What a function or a closure throws: `ty`, as `thrown` says why.
#[derive(Clone, Debug)]
pub struct Throws {
    pub ty: Type,
    pub thrown: Thrown,
}

/// Which way a cast goes.
#[derive(Clone, Copy, Debug)]
pub enum Cast {
    Up,
    Down,
}

#[derive(Clone, Debug)]
pub struct Argument {
    pub label: Option<String>,
    pub value: Expression,
}

impl Argument {
    pub fn unlabelled(value: Expression) -> Argument {
        Argument { label: None, value }
    }
}

#[derive(Clone, Debug)]
pub enum Literal {
    Bool(bool),
    /// An integer by its decimal digits and sign, as wide as the type it is read as.
    Integer {
        magnitude: u128,
        negative: bool,
    },
    /// A finite float as the shortest decimal that reads back as it, which Swift reads exactly.
    Float(String),
    /// Text, which Swift holds as Unicode scalars.
    String(String),
    /// A Unicode scalar.
    Scalar(char),
    Nil,
}
