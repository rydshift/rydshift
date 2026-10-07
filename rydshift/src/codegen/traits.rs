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
//!     type ExprOutput = String;
//!
//!     fn generate(&self) -> String { /* ... */ }
//!     fn compile_expr(&self, expr: &ResolvedExpression) -> String { /* ... */ }
//! }
//! ```

use crate::semantic::ResolvedExpression;

/// A trait for code generation backends.
///
/// Item, type, pattern and block generation are inherent to each backend; the
/// trait covers the entry point and the expression compiler the backends share.
///
/// ## Associated Types
///
/// - `Output`: The final module output (e.g., `Result<oxc_ast::ast::Program, _>`, `String`)
/// - `ExprOutput`: Output for expressions (e.g., `oxc_ast::ast::Expression`, `String`)
pub trait Codegen {
    /// The final module output type.
    type Output;

    /// Output type for expressions.
    type ExprOutput;

    /// Generates the complete output for the module.
    fn generate(&self) -> Self::Output;

    /// Compiles a resolved expression to the target output.
    fn compile_expr(&self, expr: &ResolvedExpression) -> Self::ExprOutput;
}
