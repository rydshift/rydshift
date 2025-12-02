//! # Semantic Intermediate Representation for Blocks and Expressions (Exhaustive)
//!
//! This module defines the IR for executable code constructs like blocks,
//! statements, and expressions. These structures are created by the
//! `SemanticAnalyzer` after it has resolved symbols and types.

use crate::semantic::{
    ResolvedMatchArm, ResolvedPattern, ResolvedStatement, ResolvedType, SymbolId,
};

/// Represents a literal value in the code.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedLiteral {
    String(String),
    Char(char),
    Number(String), // Stored as string to preserve format and precision
    BigInt(String), // Stored as string for the same reason
    Bool(bool),
    Unit,
}

/// Represents a binary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedBinaryOp {
    Add,
    Sub,
    Mul,
    Div,
    Rem,
    And,
    Or,
    BitXor,
    BitAnd,
    BitOr,
    Shl,
    Shr,
    Eq,
    Lt,
    Le,
    Ne,
    Ge,
    Gt,
}

/// Represents a unary operator.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedUnaryOp {
    Not,
    Neg, // Negation (e.g., `-x`)
}

/// Represents a block of code, like `{ ... }`.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedBlock<'id> {
    /// The list of statements within the block.
    pub statements: Vec<ResolvedStatement<'id>>,
    /// The optional final expression that the block evaluates to.
    /// If `None`, the block's value is the unit type `()`.
    pub tail_expression: Option<Box<ResolvedExpression<'id>>>,
}

/// Represents a fully resolved expression.
/// All identifiers have been resolved to `SymbolId`s, and the expression
/// has an associated `ResolvedType`.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedExpression<'id> {
    /// The kind of expression.
    pub kind: ResolvedExpressionKind<'id>,
    /// The resolved type of the value this expression produces.
    pub resolved_type: ResolvedType<'id>,
}

/// The different kinds of expressions that can exist.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedExpressionKind<'id> {
    Literal(ResolvedLiteral),
    Variable(SymbolId),
    FunctionCall {
        function_id: SymbolId,
        args: Vec<ResolvedExpression<'id>>,
        type_args: Vec<ResolvedType<'id>>,
    },
    MethodCall {
        receiver: Box<ResolvedExpression<'id>>,
        method_name: String,
        args: Vec<ResolvedExpression<'id>>,
        type_args: Vec<ResolvedType<'id>>,
    },
    BinaryOp {
        op: ResolvedBinaryOp,
        left: Box<ResolvedExpression<'id>>,
        right: Box<ResolvedExpression<'id>>,
    },
    UnaryOp {
        op: ResolvedUnaryOp,
        operand: Box<ResolvedExpression<'id>>,
    },
    StructLiteral {
        struct_id: SymbolId,
        fields: Vec<(String, ResolvedExpression<'id>)>,
        base: Option<Box<ResolvedExpression<'id>>>, // For `..base` syntax
    },
    TupleLiteral(Vec<ResolvedExpression<'id>>),
    ArrayLiteral(Vec<ResolvedExpression<'id>>),
    FieldAccess {
        base: Box<ResolvedExpression<'id>>,
        field: String,
    },
    IndexAccess {
        base: Box<ResolvedExpression<'id>>,
        index: Box<ResolvedExpression<'id>>,
    },
    If {
        condition: Box<ResolvedExpression<'id>>,
        then_block: ResolvedBlock<'id>,
        else_block: Option<ResolvedBlock<'id>>,
    },
    Match {
        expression: Box<ResolvedExpression<'id>>,
        arms: Vec<ResolvedMatchArm<'id>>,
    },
    Loop {
        block: ResolvedBlock<'id>,
        label: Option<String>,
    },
    While {
        condition: Box<ResolvedExpression<'id>>,
        block: ResolvedBlock<'id>,
        label: Option<String>,
    },
    For {
        pattern: ResolvedPattern<'id>,
        iterator: Box<ResolvedExpression<'id>>,
        block: ResolvedBlock<'id>,
        label: Option<String>,
    },
    Closure {
        params: Vec<ResolvedPattern<'id>>,
        body: Box<ResolvedExpression<'id>>,
        return_type: ResolvedType<'id>,
    },
    Block(ResolvedBlock<'id>),
    Reference {
        expression: Box<ResolvedExpression<'id>>,
        is_mutable: bool,
    },
    Dereference(Box<ResolvedExpression<'id>>),
    Cast {
        expression: Box<ResolvedExpression<'id>>,
        target_type: ResolvedType<'id>,
    },
    Return(Option<Box<ResolvedExpression<'id>>>),
    Break(Option<Box<ResolvedExpression<'id>>>),
    Continue,
    /// Assignment expression (e.g., `x = 5`, `x += 1`)
    Assign {
        target: Box<ResolvedExpression<'id>>,
        op: ResolvedAssignOp,
        value: Box<ResolvedExpression<'id>>,
    },
    /// Macro call (e.g., `format!()`, `vec![]`, `println!()`)
    MacroCall {
        name: String,
        /// For format-like macros: the format string
        format_string: Option<String>,
        /// The arguments to the macro
        args: Vec<ResolvedExpression<'id>>,
    },
}

/// Assignment operators for compound assignment expressions
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedAssignOp {
    /// Simple assignment `=`
    Assign,
    /// Addition assignment `+=`
    AddAssign,
    /// Subtraction assignment `-=`
    SubAssign,
    /// Multiplication assignment `*=`
    MulAssign,
    /// Division assignment `/=`
    DivAssign,
    /// Remainder assignment `%=`
    RemAssign,
    /// Bitwise AND assignment `&=`
    BitAndAssign,
    /// Bitwise OR assignment `|=`
    BitOrAssign,
    /// Bitwise XOR assignment `^=`
    BitXorAssign,
    /// Left shift assignment `<<=`
    ShlAssign,
    /// Right shift assignment `>>=`
    ShrAssign,
}
