//! # Semantic Analyzer: Macro Expression Analysis
//!
//! This module handles Rust macros like `format!()`, `vec![]`, `println!()`, etc.

use crate::semantic::{
    PrimitiveType, ResolvedExpressionKind, ResolvedLiteral, ResolvedType, SemanticAnalyzer,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    /// Analyzes a macro invocation expression.
    ///
    /// Supported macros:
    /// - `format!("template {}", args...)` -> String
    /// - `vec![elements...]` -> Array
    /// - `println!("template {}", args...)` -> void (console.log)
    /// - `eprintln!("template {}", args...)` -> void (console.error)
    /// - `print!("template {}", args...)` -> void (process.stdout.write)
    /// - `panic!("message")` -> never (throw)
    /// - `assert!(condition)` -> void
    /// - `assert!(condition, "message")` -> void
    /// - `dbg!(expr)` -> the expression type
    /// - `unreachable!()` -> never (throw)
    pub(super) fn analyze_expr_macro(
        &mut self,
        expr: &syn::ExprMacro,
    ) -> (ResolvedExpressionKind<'id>, ResolvedType<'id>) {
        let macro_name = expr
            .mac
            .path
            .segments
            .last()
            .map(|s| s.ident.to_string())
            .unwrap_or_default();

        // Parse the macro tokens
        let tokens = &expr.mac.tokens;
        let tokens_str = tokens.to_string();

        // Parse arguments from the token stream
        let (format_string, args) = self.parse_macro_args(&tokens_str, &macro_name);


        // Determine return type based on macro
        let return_type = match macro_name.as_str() {
            "format" => ResolvedType::Primitive(PrimitiveType::String),
            "vec" => {
                // Try to infer element type from first arg
                let elem_type = args
                    .first()
                    .map(|a| a.resolved_type.clone())
                    .unwrap_or(ResolvedType::Unknown);
                // vec![] returns Vec<T>, not a slice
                use crate::semantic::{GenericParam, GenericType, NamedType, SymbolId};
                ResolvedType::Generic(GenericType {
                    base: Box::new(NamedType {
                        name: "Vec".to_string(),
                        id: SymbolId::stdlib_placeholder(),
                        token: self.module.id,
                    }),
                    params: vec![GenericParam::Type(elem_type)],
                })
            }
            "println" | "eprintln" | "print" | "eprint" | "assert" | "assert_eq" | "assert_ne"
            | "debug_assert" | "debug_assert_eq" | "debug_assert_ne" => ResolvedType::Unit,
            "dbg" => args
                .first()
                .map(|a| a.resolved_type.clone())
                .unwrap_or(ResolvedType::Unknown),
            "panic" | "unreachable" | "unimplemented" | "todo" => ResolvedType::Never,
            _ => ResolvedType::Unknown,
        };

        (
            ResolvedExpressionKind::MacroCall {
                name: macro_name,
                format_string,
                args,
            },
            return_type,
        )
    }

    /// Parse macro arguments from the token string.
    /// Returns (format_string if present, list of expressions)
    fn parse_macro_args(
        &mut self,
        tokens_str: &str,
        macro_name: &str,
    ) -> (Option<String>, Vec<crate::semantic::ResolvedExpression<'id>>) {
        let tokens_str = tokens_str.trim();

        // For format-like macros, the first argument is a format string
        // Note: assert! is NOT a format macro - its first arg is a condition expression
        let is_format_macro = matches!(
            macro_name,
            "format" | "println" | "eprintln" | "print" | "eprint" | "panic" | "write" | "writeln"
        );

        if tokens_str.is_empty() {
            return (None, Vec::new());
        }

        // Try to parse as Rust expressions
        // Split by commas (being careful about nested structures)
        let parts = self.split_macro_args(tokens_str);

        let mut format_string = None;
        let mut args = Vec::new();
        let mut start_idx = 0;

        // Extract format string if this is a format macro
        if is_format_macro && !parts.is_empty() {
            let first = parts[0].trim();
            if first.starts_with('"') || first.starts_with("r#") || first.starts_with("r\"") {
                // Extract the string literal
                format_string = Some(self.extract_string_literal(first));
                start_idx = 1;
            }
        }

        // Parse remaining arguments as expressions
        for part in parts.iter().skip(start_idx) {
            let part = part.trim();
            if part.is_empty() {
                continue;
            }

            // Try to parse as a syn expression
            if let Ok(expr) = syn::parse_str::<syn::Expr>(part) {
                args.push(self.analyze_expr(&expr));
            } else {
                // Fallback: create a literal expression for the string
                args.push(crate::semantic::ResolvedExpression {
                    kind: ResolvedExpressionKind::Literal(ResolvedLiteral::String(part.to_string())),
                    resolved_type: ResolvedType::Primitive(PrimitiveType::String),
                });
            }
        }

        (format_string, args)
    }

    /// Split macro arguments by commas, respecting nested structures
    fn split_macro_args(&self, s: &str) -> Vec<String> {
        let mut parts = Vec::new();
        let mut current = String::new();
        let mut depth: usize = 0;
        let mut angle_depth: usize = 0; // Track angle brackets separately
        let mut in_string = false;
        let mut escape_next = false;
        let mut chars = s.chars().peekable();

        while let Some(c) = chars.next() {
            if escape_next {
                current.push(c);
                escape_next = false;
                continue;
            }

            match c {
                '\\' if in_string => {
                    current.push(c);
                    escape_next = true;
                }
                '"' => {
                    in_string = !in_string;
                    current.push(c);
                }
                '(' | '[' | '{' if !in_string => {
                    depth += 1;
                    current.push(c);
                }
                ')' | ']' | '}' if !in_string => {
                    depth = depth.saturating_sub(1);
                    current.push(c);
                }
                // Only treat < as opening bracket if preceded by identifier WITHOUT whitespace
                // (generic type like Vec<T> vs comparison like x < y)
                '<' if !in_string => {
                    // Check if preceded directly by an identifier (no whitespace)
                    // Generic brackets: Vec<T>, Option<String> - no space before <
                    // Comparisons: x < y, a < b - space before <
                    let is_generic = current.ends_with(|c: char| c.is_alphanumeric() || c == '_');
                    if is_generic {
                        angle_depth += 1;
                    }
                    current.push(c);
                }
                '>' if !in_string => {
                    if angle_depth > 0 {
                        angle_depth -= 1;
                    }
                    current.push(c);
                }
                ',' if depth == 0 && angle_depth == 0 && !in_string => {
                    parts.push(current.trim().to_string());
                    current = String::new();
                }
                _ => {
                    current.push(c);
                }
            }
        }

        if !current.trim().is_empty() {
            parts.push(current.trim().to_string());
        }

        parts
    }

    /// Extract content from a Rust string literal
    fn extract_string_literal(&self, s: &str) -> String {
        let s = s.trim();
        if s.starts_with("r#\"") && s.ends_with("\"#") {
            // Raw string: r#"content"#
            s[3..s.len() - 2].to_string()
        } else if s.starts_with("r\"") && s.ends_with('"') {
            // Raw string: r"content"
            s[2..s.len() - 1].to_string()
        } else if s.starts_with('"') && s.ends_with('"') {
            // Regular string: "content"
            // Unescape common escape sequences
            let content = &s[1..s.len() - 1];
            content
                .replace("\\n", "\n")
                .replace("\\t", "\t")
                .replace("\\r", "\r")
                .replace("\\\"", "\"")
                .replace("\\\\", "\\")
        } else {
            s.to_string()
        }
    }
}
