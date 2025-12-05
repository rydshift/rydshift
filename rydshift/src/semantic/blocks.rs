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
    Null, // JavaScript null literal (for Option::None representation)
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
    Dereference {
        inner: Box<ResolvedExpression<'id>>,
        semantics: crate::semantic::DereferenceSemantics,
    },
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
    /// Tuple struct construction (e.g., `Cents(100)`, `Point(1.0, 2.0)`)
    TupleStructLiteral {
        struct_id: SymbolId,
        /// The name of the struct (for codegen)
        struct_name: String,
        /// The tuple fields in order
        fields: Vec<ResolvedExpression<'id>>,
    },
    /// Enum variant construction (e.g., `Message::Move { x, y }`, `Option::Some(value)`)
    EnumVariantLiteral {
        enum_id: SymbolId,
        /// The name of the enum (for codegen)
        enum_name: String,
        /// The name of the variant (e.g., "Move", "Some")
        variant_name: String,
        /// The variant kind with fields
        variant_kind: EnumVariantKind<'id>,
    },
    /// Standard library type constructor (e.g., `Vec::new()`, `String::from()`)
    StdTypeConstructor {
        /// The type name (e.g., "Vec", "String", "HashMap")
        type_name: String,
        /// The constructor method (e.g., "new", "from", "with_capacity")
        method_name: String,
        /// Arguments to the constructor
        args: Vec<ResolvedExpression<'id>>,
    },
    /// Prelude enum variant construction (e.g., `Some(value)`, `None`, `Ok(value)`, `Err(error)`)
    /// These are special because they're not explicitly imported but always available
    PreludeEnumVariant {
        /// The enum name (e.g., "Option", "Result")
        enum_name: String,
        /// The variant name (e.g., "Some", "None", "Ok", "Err")
        variant_name: String,
        /// Arguments for tuple variants (empty for unit variants like None)
        args: Vec<ResolvedExpression<'id>>,
    },
    /// Try expression `?` operator
    Try(Box<ResolvedExpression<'id>>),
    /// Global JavaScript constant (e.g., `Math.PI`, `Math.E`)
    JsGlobalConstant(JsGlobalConstant),
    /// Range expression (e.g., `0..10`, `0..=9`)
    Range {
        start: Option<Box<ResolvedExpression<'id>>>,
        end: Option<Box<ResolvedExpression<'id>>>,
        inclusive: bool,
    },
    /// Await expression (e.g., `future.await`)
    Await(Box<ResolvedExpression<'id>>),
    /// Standalone function call from stdlib/external crate (e.g., `std::mem::drop()`, `std::cmp::max()`)
    StdFunctionCall {
        /// Full path to the function (e.g., "std::mem::drop")
        path: String,
        /// Arguments to the function
        args: Vec<ResolvedExpression<'id>>,
    },
    /// Standard library constant (e.g., `std::f64::consts::PI`, `i32::MAX`)
    StdConstant {
        /// Full path to the constant
        path: String,
    },
}

/// Known JavaScript global constants
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum JsGlobalConstant {
    MathPi,
    MathE,
    MathTau,
    MathSqrt2,
    MathLn2,
    MathLn10,
}

/// Represents the kind of enum variant for EnumVariantLiteral
#[derive(Debug, Clone, PartialEq)]
pub enum EnumVariantKind<'id> {
    /// Unit variant (e.g., `None`, `Quit`)
    Unit,
    /// Tuple variant (e.g., `Some(value)`, `Move(x, y)`)
    Tuple(Vec<ResolvedExpression<'id>>),
    /// Struct variant (e.g., `Move { x, y }`)
    Struct(Vec<(String, ResolvedExpression<'id>)>),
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
