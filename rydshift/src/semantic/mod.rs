//! # Semantic Analyzer Main Module (Exhaustive & Final)
//!
//! This module contains the core logic for the semantic analysis phase.
//! It defines the `SemanticAnalyzer` struct, which traverses the `syn` AST,
//! resolves symbols and types, and builds our high-level Intermediate Representation (IR).

// --- Module Structure ---
pub mod analyze;
pub mod blocks;
pub mod context;
pub mod diagnostic;
pub mod patterns;
pub mod statements;

pub use blocks::*;
pub use context::*;
pub use diagnostic::*;
pub use patterns::*;
pub use statements::*;
