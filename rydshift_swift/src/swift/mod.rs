//! A small Swift syntax tree: what the back end builds, and `print` writes as source.

mod print;
pub mod throws;

pub use print::print_file;

/// A source file of one Swift module.
pub struct File {
    pub imports: Vec<String>,
    pub declarations: Vec<Declaration>,
    pub isolation: Isolation,
}

/// Where what a file declares runs: anywhere, or on the main actor, where each type and
/// extension says so and each conformance of a witness is isolated to it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Isolation {
    Nonisolated,
    MainActor,
}

pub enum Declaration {
    Function(Function),
    /// A caseless enum that holds what is declared in it: a Rust module.
    Namespace {
        name: String,
        members: Vec<Declaration>,
    },
    /// What a file adds to a type another declaration declares: the type at `path`.
    Extension {
        path: Vec<String>,
        members: Vec<Declaration>,
    },
    Struct {
        name: String,
        generics: Vec<String>,
        members: Vec<Declaration>,
    },
    Enum {
        name: String,
        generics: Vec<String>,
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
    Initializer {
        params: Vec<Param>,
        body: Vec<Statement>,
    },
    /// A static property of a namespace, made of `value` the first time it is read, and read and
    /// written by any thread: Rust holds a static to `Sync` and a `static mut` to `unsafe`. On the
    /// main actor it is the main actor's.
    Static {
        name: String,
        ty: Type,
        value: Expression,
    },
    /// A protocol: what a type that conforms to it has.
    Protocol {
        name: String,
        members: Vec<Declaration>,
    },
    /// `associatedtype name` of a protocol.
    AssociatedType {
        name: String,
    },
    TypeAlias {
        name: String,
        ty: Type,
    },
    /// A final class of Objective-C's, `superclass`'s, that conforms to `conforms`: an adapter.
    Class {
        name: String,
        superclass: Type,
        conforms: Vec<Type>,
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
pub struct Generic {
    pub name: String,
    pub conforms: Option<Type>,
}

/// `left == right`, of a `where` clause.
pub struct Requirement {
    pub left: Type,
    pub right: Type,
}

/// A case of an enum: its name and what it holds, each labelled or not.
pub struct Case {
    pub name: String,
    pub fields: Vec<(Option<String>, Type)>,
}

pub struct Function {
    pub name: String,
    pub is_static: bool,
    pub generics: Vec<Generic>,
    pub params: Vec<Param>,
    /// The error the function throws, when it throws.
    pub throws: Option<Type>,
    pub output: Type,
    pub requirements: Vec<Requirement>,
    /// What it runs; none for a protocol's requirement.
    pub body: Option<Vec<Statement>>,
}

pub struct Param {
    /// The name a call gives the argument, `None` for one it gives no name: `_`.
    pub label: Option<String>,
    pub name: String,
    pub ty: Type,
    pub inout: bool,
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
    /// A value of any type that conforms to a protocol: `any Swift.Error`.
    Existential(Box<Type>),
    /// A type declared in another, with its own generic arguments:
    /// `RydshiftMirror.Vec<Swift.Int32>.Debug<..>`.
    Member {
        base: Box<Type>,
        name: String,
        arguments: Vec<Type>,
    },
}

impl Type {
    /// The type `root.members`, which takes no arguments.
    pub fn named(root: &str, members: &[&str]) -> Type {
        Type::Named {
            path: std::iter::once(root)
                .chain(members.iter().copied())
                .map(str::to_owned)
                .collect(),
            arguments: Vec::new(),
        }
    }

    /// The type `name` declared in `self`, with `arguments`.
    pub fn member(self, name: &str, arguments: Vec<Type>) -> Type {
        Type::Member {
            base: Box::new(self),
            name: name.to_owned(),
            arguments,
        }
    }

    /// `()`.
    pub fn unit() -> Type {
        Type::Tuple(Vec::new())
    }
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
            | Statement::Loop { .. }
            | Statement::ForIn { .. }
            | Statement::WhileLet { .. }
            | Statement::Break(_)
            | Statement::Continue(_)
            | Statement::IfCase { .. }
            | Statement::IfAvailable { .. }
            | Statement::Do { .. } => false,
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
    /// `try value`.
    Try(Box<Expression>),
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
        throws: Option<Type>,
        output: Type,
        body: Vec<Statement>,
    },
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

impl Expression {
    pub fn name(name: &str) -> Expression {
        Expression::Name(name.to_owned())
    }

    /// The member `member` of `self`.
    pub fn member(self, member: &str) -> Expression {
        Expression::Member(Box::new(self), member.to_owned())
    }

    /// A call of `self` with `arguments`, none of them labelled.
    /// A call of `self` with `arguments`, each labelled or not.
    pub fn call_with(self, arguments: Vec<Argument>) -> Expression {
        Expression::Call {
            callee: Box::new(self),
            arguments,
        }
    }

    pub fn call(self, arguments: Vec<Expression>) -> Expression {
        Expression::Call {
            callee: Box::new(self),
            arguments: arguments.into_iter().map(Argument::unlabelled).collect(),
        }
    }

    /// A call of `self` with one argument, labelled `label`.
    pub fn call_labelled(self, label: &str, value: Expression) -> Expression {
        Expression::Call {
            callee: Box::new(self),
            arguments: vec![Argument {
                label: Some(label.to_owned()),
                value,
            }],
        }
    }

    pub fn tried(self) -> Expression {
        Expression::Try(Box::new(self))
    }

    /// `index`, a position or a count, as a Swift `Int`. No platform's `usize` is wider than
    /// 128 bits, so its magnitude always fits.
    pub fn index(index: usize) -> Expression {
        Expression::Typed {
            literal: Literal::Integer {
                magnitude: u128::try_from(index).unwrap_or(u128::MAX),
                negative: false,
            },
            ty: Type::named("Swift", &["Int"]),
        }
    }

    /// What `path` names, from its first part: `crate.shapes.describe`. None for an empty path.
    pub fn qualified(path: &[String]) -> Option<Expression> {
        let (root, members) = path.split_first()?;
        Some(
            members
                .iter()
                .fold(Expression::name(root), |expression, member| {
                    expression.member(member)
                }),
        )
    }

    /// `root` and its members `members` as an expression: `RydshiftMirror.Io.print`.
    pub fn path(root: &str, members: &[&str]) -> Expression {
        members
            .iter()
            .fold(Expression::name(root), |expression, member| {
                expression.member(member)
            })
    }
}
