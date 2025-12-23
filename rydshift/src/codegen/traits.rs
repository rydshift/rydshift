//! # Codegen Trait
//!
//! This module defines the `Codegen` trait, which provides a common interface
//! for code generation backends. Any struct implementing this trait can take
//! the Rydshift IR and output equivalent code in another language.
//!
//! ## Example
//!
//! ```ignore
//! impl<'a> Codegen for MyBackend<'a> {
//!     type Output = String;
//!     type ItemOutput = String;
//!     type ExprOutput = String;
//!     type TypeOutput = String;
//!     type PatternOutput = String;
//!     type BlockOutput = String;
//!
//!     fn module(&self) -> &ModuleContext { &self.module }
//!     fn generate(&self) -> String { /* ... */ }
//!     // ... implement other methods
//! }
//! ```

use crate::registry::{ResolvedType, SymbolId};
use crate::semantic::{
    ModuleContext, ResolvedBlock, ResolvedExpression, ResolvedItem, ResolvedPattern,
    ResolvedStatement,
};

/// A trait for code generation backends.
///
/// This trait defines a common interface for generating code from the Rydshift IR.
/// Each backend (JavaScript, TypeScript, Python, etc.) implements this trait with
/// its own output types.
///
/// ## Associated Types
///
/// - `Output`: The final module output (e.g., `swc_core::ecma::ast::Module`, `String`)
/// - `ItemOutput`: Output for individual items (e.g., `Vec<ModuleItem>`, `String`)
/// - `ExprOutput`: Output for expressions (e.g., `swc_core::ecma::ast::Expr`, `String`)
/// - `TypeOutput`: Output for type representations (e.g., `String`)
/// - `PatternOutput`: Output for patterns (e.g., `swc_core::ecma::ast::Pat`, `String`)
/// - `BlockOutput`: Output for blocks/statements (e.g., `BlockStmt`, `String`)
pub trait Codegen {
    /// The final module output type.
    type Output;

    /// Output type for individual items (functions, structs, etc.).
    type ItemOutput;

    /// Output type for expressions.
    type ExprOutput;

    /// Output type for type representations.
    type TypeOutput;

    /// Output type for patterns.
    type PatternOutput;

    /// Output type for blocks and statements.
    type BlockOutput;

    // =========================================================================
    // Context Access
    // =========================================================================

    /// Returns a reference to the module context.
    fn module(&self) -> &ModuleContext;

    // =========================================================================
    // Top-Level Generation
    // =========================================================================

    /// Generates the complete output for the module.
    fn generate(&self) -> Self::Output;

    // =========================================================================
    // Item Generation
    // =========================================================================

    /// Generates code for a resolved item.
    ///
    /// This method dispatches to the appropriate specialized method based on
    /// the item type. Backends can override this for custom dispatch logic.
    fn generate_item(&self, item: &ResolvedItem) -> Option<Self::ItemOutput>;

    /// Generates code for a function.
    fn generate_function(&self, id: SymbolId, body: &ResolvedBlock) -> Option<Self::ItemOutput>;

    /// Generates code for a struct.
    fn generate_struct(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    /// Generates code for an enum.
    fn generate_enum(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    /// Generates code for an impl block.
    fn generate_impl(&self, type_id: SymbolId, items: &[ResolvedItem]) -> Option<Self::ItemOutput>;

    /// Generates code for a trait definition.
    fn generate_trait(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    /// Generates code for a const item.
    fn generate_const(&self, name: &str, value: &ResolvedExpression) -> Option<Self::ItemOutput>;

    /// Generates code for a type alias.
    fn generate_type_alias(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    /// Generates code for a static item.
    fn generate_static(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    /// Generates code for an inline module.
    fn generate_module_item(
        &self,
        id: SymbolId,
        items: &[ResolvedItem],
    ) -> Option<Self::ItemOutput>;

    /// Generates code for an extern crate declaration.
    fn generate_extern_crate(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    /// Generates code for a trait alias.
    fn generate_trait_alias(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    /// Generates code for a union.
    fn generate_union(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    /// Generates code for a foreign module (extern block).
    fn generate_foreign_module(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    /// Generates code for a wasm-bindgen module.
    fn generate_wasm_bindgen_module(&self, id: SymbolId) -> Option<Self::ItemOutput>;

    // =========================================================================
    // Core Compilation
    // =========================================================================

    /// Compiles a resolved expression to the target output.
    fn compile_expr(&self, expr: &ResolvedExpression) -> Self::ExprOutput;

    /// Compiles a resolved type to the target output.
    fn compile_type(&self, ty: &ResolvedType) -> Self::TypeOutput;

    /// Compiles a resolved pattern to the target output.
    fn compile_pattern(&self, pattern: &ResolvedPattern) -> Self::PatternOutput;

    /// Compiles a resolved block to the target output.
    fn compile_block(&self, block: &ResolvedBlock) -> Self::BlockOutput;

    /// Compiles a resolved statement to the target output.
    fn compile_statement(&self, stmt: &ResolvedStatement) -> Self::BlockOutput;
}
