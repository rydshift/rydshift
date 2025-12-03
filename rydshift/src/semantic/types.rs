//! # Semantic Intermediate Representation for Types (Exhaustive)
//!
//! This module defines the data structures for our compiler's Intermediate
//! Representation (IR) of types. After the `SemanticAnalyzer` has processed
//! the raw `syn` AST, it produces these `ResolvedType` structures.
//!
//! These types are "resolved," meaning they are unambiguous and contain all the
//! necessary semantic information (like unique IDs and module branding) needed
//! for the final code generation phase.

use crate::semantic::{ModuleId, SymbolId};

/// Represents a primitive type that has a direct mapping to TypeScript.
/// We differentiate between number and bigint to handle JavaScript's
/// limitations with large integers.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum PrimitiveType {
    String,
    Char,
    Bool,
    Number, // Corresponds to f32, f64, and integers up to 2^53 - 1
    BigInt, // Corresponds to i64, u64, i128, u128
}

/// Represents the semantics of a dereference operation in Rust.
/// This allows the code generator to emit the correct JavaScript for
/// different dereference contexts (Copy types, moves, borrows, etc.).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DereferenceSemantics {
    /// The dereference is transparent - just access the value.
    /// Used for smart pointers (Box, Rc, Arc) and refs in non-move context.
    Transparent,
    /// The dereference creates a bitwise copy (for Copy types).
    /// In JS, this means creating a new object: `{ ...self }` for structs.
    Copy,
    /// The dereference transfers ownership (move semantics).
    /// In JS, this is the same as transparent since JS doesn't track ownership.
    Move,
}

/// Represents a user-defined named type, such as a struct, enum, or union.
/// It is "branded" with the `'id` lifetime to ensure it can only be
/// associated with symbols from its original module.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct NamedType<'id> {
    /// The name of the type (e.g., "User", "Message").
    pub name: String,
    /// The unique ID linking to this type's definition in the symbol table.
    pub id: SymbolId,
    /// The unique, branded token of the module where this type was defined.
    pub token: ModuleId<'id>,
}

/// Represents a generic type, like `Vec<T>` or `Option<T>`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct GenericType<'id> {
    /// The base named type (e.g., `Vec`, `Option`, `Matrix`).
    pub base: Box<NamedType<'id>>,
    /// The list of generic lifetime, type, and const parameters.
    pub params: Vec<GenericParam<'id>>,
}

/// Represents a single generic parameter.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum GenericParam<'id> {
    Type(ResolvedType<'id>),
    // Lifetimes are erased during compilation to TypeScript, but we
    // might need to track them for correctness checks.
    Lifetime(String),
    // Const generics are also erased, but their values might be needed
    // for certain translations.
    Const(u64),
}

/// Represents a reference type, like `&str` or `&mut User`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct ReferenceType<'id> {
    /// The type being referred to.
    pub element_type: Box<ResolvedType<'id>>,
    /// Whether the reference is mutable (`&mut`).
    pub is_mutable: bool,
    // The lifetime is tracked for analysis but erased at codegen.
    pub lifetime: Option<String>,
}

/// Represents a function pointer type, e.g., `fn(i32) -> bool`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct FunctionType<'id> {
    pub param_names: Vec<String>,
    pub param_types: Vec<ResolvedType<'id>>,
    pub return_type: Box<ResolvedType<'id>>,
}

/// The core enum representing a fully resolved type in our IR.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum ResolvedType<'id> {
    Primitive(PrimitiveType),
    Named(NamedType<'id>),
    Generic(GenericType<'id>),
    Tuple(Vec<ResolvedType<'id>>),
    Reference(ReferenceType<'id>),
    Function(FunctionType<'id>),
    /// A fixed-size array, e.g., `[i32; 10]`.
    Array {
        element_type: Box<ResolvedType<'id>>,
        length: usize,
    },
    /// A dynamically-sized slice, e.g., `&[i32]`.
    Slice(Box<ResolvedType<'id>>),
    /// The unit type `()`, which maps to `void`.
    Unit,
    /// The never type `!`, which indicates a function that never returns.
    Never,
    /// Represents a type that could not be resolved. This is useful for
    /// error handling, allowing the compiler to continue analysis even
    /// if it encounters an unknown type.
    Unknown,
    /// A qualified associated type like `C::Item` where `C` is a generic parameter
    /// bound to a trait with associated type `Item`. Compiles to `C["Item"]` in TypeScript.
    QualifiedAssociatedType {
        /// The generic parameter name (e.g., "C")
        generic_name: String,
        /// The associated type name (e.g., "Item")
        assoc_type_name: String,
    },
}
