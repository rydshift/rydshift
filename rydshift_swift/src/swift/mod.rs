//! A small Swift syntax tree: what the back end builds, and `print` writes as source.

mod print;

pub use print::print_file;

/// A source file of one Swift module.
pub struct File {
    pub imports: Vec<String>,
    pub declarations: Vec<Declaration>,
}

pub enum Declaration {
    Function(Function),
    /// A caseless enum that holds what is declared in it: a Rust module.
    Namespace {
        name: String,
        members: Vec<Declaration>,
    },
    /// What a file adds to a namespace another file declares: the type at `path`.
    Extension {
        path: Vec<String>,
        members: Vec<Declaration>,
    },
}

pub struct Function {
    pub name: String,
    pub is_static: bool,
    pub generics: Vec<String>,
    pub params: Vec<Param>,
    /// The error the function throws, when it throws.
    pub throws: Option<Type>,
    pub output: Type,
    pub body: Vec<Statement>,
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
    Break(Option<String>),
    Continue(Option<String>),
    /// `do { .. }`, labelled where a `break` leaves it, with what a throw in it runs.
    Do {
        label: Option<String>,
        body: Vec<Statement>,
        catch: Option<Catch>,
    },
}

/// What a `do` runs when what it holds throws: the error bound to `name`.
#[derive(Clone, Debug)]
pub struct Catch {
    pub name: String,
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

    /// `root` and its members `members` as an expression: `RydshiftMirror.Io.print`.
    pub fn path(root: &str, members: &[&str]) -> Expression {
        members
            .iter()
            .fold(Expression::name(root), |expression, member| {
                expression.member(member)
            })
    }
}
