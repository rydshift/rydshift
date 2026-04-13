//! # Semantic Intermediate Representation for Blocks and Expressions (Exhaustive)
//!
//! This module defines the IR for executable code constructs like blocks,
//! statements, and expressions. These structures are created by the
//! `SemanticAnalyzer` after it has resolved symbols and types.

use super::{ResolvedMatchArm, ResolvedPattern, ResolvedStatement};
use crate::registry::{ResolvedType, SymbolId};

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
pub struct ResolvedBlock {
    /// The list of statements within the block.
    pub statements: Vec<ResolvedStatement>,
    /// The optional final expression that the block evaluates to.
    /// If `None`, the block's value is the unit type `()`.
    pub tail_expression: Option<Box<ResolvedExpression>>,
}

/// Represents a fully resolved expression.
/// All identifiers have been resolved to `SymbolId`s, and the expression
/// has an associated `ResolvedType`.
#[derive(Debug, Clone, PartialEq)]
pub struct ResolvedExpression {
    /// The kind of expression.
    pub kind: ResolvedExpressionKind,
    /// The resolved type of the value this expression produces.
    pub resolved_type: ResolvedType,
}

/// The different kinds of expressions that can exist.
#[derive(Debug, Clone, PartialEq)]
pub enum ResolvedExpressionKind {
    Literal(ResolvedLiteral),
    Variable(SymbolId),
    FunctionCall {
        function_id: SymbolId,
        args: Vec<ResolvedExpression>,
        type_args: Vec<ResolvedType>,
    },
    /// Call an arbitrary callable expression — closure variable, returned
    /// closure, field of a struct, etc. The callee's resolved type carries
    /// the signature; the return type is on the surrounding ResolvedExpression.
    DynamicCall {
        callee: Box<ResolvedExpression>,
        args: Vec<ResolvedExpression>,
    },
    MethodCall {
        receiver: Box<ResolvedExpression>,
        method_name: String,
        args: Vec<ResolvedExpression>,
        type_args: Vec<ResolvedType>,
    },
    BinaryOp {
        op: ResolvedBinaryOp,
        left: Box<ResolvedExpression>,
        right: Box<ResolvedExpression>,
    },
    UnaryOp {
        op: ResolvedUnaryOp,
        operand: Box<ResolvedExpression>,
    },
    StructLiteral {
        struct_id: SymbolId,
        fields: Vec<(String, ResolvedExpression)>,
        base: Option<Box<ResolvedExpression>>, // For `..base` syntax
    },
    TupleLiteral(Vec<ResolvedExpression>),
    ArrayLiteral(Vec<ResolvedExpression>),
    FieldAccess {
        base: Box<ResolvedExpression>,
        field: String,
    },
    IndexAccess {
        base: Box<ResolvedExpression>,
        index: Box<ResolvedExpression>,
    },
    If {
        condition: Box<ResolvedExpression>,
        then_block: ResolvedBlock,
        else_block: Option<ResolvedBlock>,
    },
    Match {
        expression: Box<ResolvedExpression>,
        arms: Vec<ResolvedMatchArm>,
    },
    Loop {
        block: ResolvedBlock,
        label: Option<String>,
    },
    While {
        condition: Box<ResolvedExpression>,
        block: ResolvedBlock,
        label: Option<String>,
    },
    For {
        pattern: ResolvedPattern,
        iterator: Box<ResolvedExpression>,
        block: ResolvedBlock,
        label: Option<String>,
    },
    Closure {
        params: Vec<ResolvedPattern>,
        body: Box<ResolvedExpression>,
        return_type: ResolvedType,
    },
    Block(ResolvedBlock),
    Reference {
        expression: Box<ResolvedExpression>,
        is_mutable: bool,
    },
    Dereference {
        inner: Box<ResolvedExpression>,
        semantics: crate::registry::DereferenceSemantics,
    },
    Cast {
        expression: Box<ResolvedExpression>,
        target_type: ResolvedType,
    },
    Return(Option<Box<ResolvedExpression>>),
    Break(Option<Box<ResolvedExpression>>),
    Continue,
    /// Assignment expression (e.g., `x = 5`, `x += 1`)
    Assign {
        target: Box<ResolvedExpression>,
        op: ResolvedAssignOp,
        value: Box<ResolvedExpression>,
    },
    /// Macro call (e.g., `format!()`, `vec![]`, `println!()`)
    MacroCall {
        name: String,
        /// For format-like macros: the format string
        format_string: Option<String>,
        /// The arguments to the macro
        args: Vec<ResolvedExpression>,
    },
    /// Tuple struct construction (e.g., `Cents(100)`, `Point(1.0, 2.0)`)
    TupleStructLiteral {
        struct_id: SymbolId,
        /// The name of the struct (for codegen)
        struct_name: String,
        /// The tuple fields in order
        fields: Vec<ResolvedExpression>,
    },
    /// Enum variant construction (e.g., `Message::Move { x, y }`, `Option::Some(value)`)
    EnumVariantLiteral {
        enum_id: SymbolId,
        /// The name of the enum (for codegen)
        enum_name: String,
        /// The name of the variant (e.g., "Move", "Some")
        variant_name: String,
        /// The variant kind with fields
        variant_kind: EnumVariantKind,
    },
    /// Standard library type constructor (e.g., `Vec::new()`, `String::from()`)
    StdTypeConstructor {
        /// The type name (e.g., "Vec", "String", "HashMap")
        type_name: String,
        /// The constructor method (e.g., "new", "from", "with_capacity")
        method_name: String,
        /// Arguments to the constructor
        args: Vec<ResolvedExpression>,
    },
    /// Prelude enum variant construction (e.g., `Some(value)`, `None`, `Ok(value)`, `Err(error)`)
    /// These are special because they're not explicitly imported but always available
    PreludeEnumVariant {
        /// The enum name (e.g., "Option", "Result")
        enum_name: String,
        /// The variant name (e.g., "Some", "None", "Ok", "Err")
        variant_name: String,
        /// Arguments for tuple variants (empty for unit variants like None)
        args: Vec<ResolvedExpression>,
    },
    /// Try expression `?` operator
    Try(Box<ResolvedExpression>),
    /// Global JavaScript constant (e.g., `Math.PI`, `Math.E`)
    JsGlobalConstant(JsGlobalConstant),
    /// Range expression (e.g., `0..10`, `0..=9`)
    Range {
        start: Option<Box<ResolvedExpression>>,
        end: Option<Box<ResolvedExpression>>,
        inclusive: bool,
    },
    /// Await expression (e.g., `future.await`)
    Await(Box<ResolvedExpression>),
    /// Standalone function call from stdlib/external crate (e.g., `std::mem::drop()`, `std::cmp::max()`)
    StdFunctionCall {
        /// Full path to the function (e.g., "std::mem::drop")
        path: String,
        /// Arguments to the function
        args: Vec<ResolvedExpression>,
    },
    /// Standard library constant (e.g., `std::f64::consts::PI`, `i32::MAX`)
    StdConstant {
        /// Full path to the constant
        path: String,
    },
    /// Web API call from mirror library (e.g., `document::get_element_by_id()`, `window::alert()`)
    /// These transpile to direct JavaScript global calls (e.g., `document.getElementById()`)
    WebApiCall {
        /// The global object name (e.g., "document", "window", "console")
        global_name: String,
        /// The method name in snake_case (will be converted to camelCase)
        method_name: String,
        /// Arguments to the method
        args: Vec<ResolvedExpression>,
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
pub enum EnumVariantKind {
    /// Unit variant (e.g., `None`, `Quit`)
    Unit,
    /// Tuple variant (e.g., `Some(value)`, `Move(x, y)`)
    Tuple(Vec<ResolvedExpression>),
    /// Struct variant (e.g., `Move { x, y }`)
    Struct(Vec<(String, ResolvedExpression)>),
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
