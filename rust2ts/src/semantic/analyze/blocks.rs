use crate::semantic::{
    ResolvedBlock, ResolvedExpression, ResolvedExpressionKind, ResolvedLiteral, ResolvedPattern,
    ResolvedStatement, ResolvedType, PrimitiveType, SemanticAnalyzer, SymbolInfo,
};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_block(&mut self, block: &syn::Block) -> ResolvedBlock<'id> {
        let mut statements = Vec::new();
        let mut tail_expression = None;

        // Create a new scope for the block
        let mut block_scope = self.current_scope.new_child();
        std::mem::swap(&mut self.current_scope, &mut block_scope);

        let stmt_count = block.stmts.len();
        for (idx, stmt) in block.stmts.iter().enumerate() {
            let is_last = idx == stmt_count - 1;

            match stmt {
                syn::Stmt::Local(local) => {
                    // let binding
                    let resolved = self.analyze_local(local);
                    statements.push(resolved);
                }
                syn::Stmt::Item(item) => {
                    // inner item
                    let resolved_item = self.analyze_item(item);
                    statements.push(ResolvedStatement::Item(resolved_item));
                }
                syn::Stmt::Expr(expr, semi) => {
                    let resolved_expr = self.analyze_expr(expr);
                    if semi.is_some() {
                        // Expression statement with semicolon
                        statements.push(ResolvedStatement::Expression(Box::new(resolved_expr)));
                    } else if is_last {
                        // This is the tail expression (last expr without semicolon)
                        tail_expression = Some(Box::new(resolved_expr));
                    } else {
                        // Expr without semi in middle - treat as statement
                        statements.push(ResolvedStatement::Expression(Box::new(resolved_expr)));
                    }
                }
                syn::Stmt::Macro(stmt_macro) => {
                    // Analyze macro statements (like panic!(), println!(), etc.)
                    let macro_name = stmt_macro.mac.path.segments.last()
                        .map(|s| s.ident.to_string())
                        .unwrap_or_default();

                    // Parse macro tokens similar to expr_macro
                    let tokens_str = stmt_macro.mac.tokens.to_string();
                    let (format_string, args) = self.parse_macro_args_for_stmt(&tokens_str, &macro_name);

                    // Create a macro expression
                    let return_type = match macro_name.as_str() {
                        "println" | "eprintln" | "print" | "eprint" | "assert" | "assert_eq" | "assert_ne"
                        | "debug_assert" | "debug_assert_eq" | "debug_assert_ne" => crate::semantic::ResolvedType::Unit,
                        "dbg" => args.first()
                            .map(|a| a.resolved_type.clone())
                            .unwrap_or(crate::semantic::ResolvedType::Unknown),
                        "panic" | "unreachable" | "unimplemented" | "todo" => crate::semantic::ResolvedType::Never,
                        _ => crate::semantic::ResolvedType::Unknown,
                    };

                    let expr = crate::semantic::ResolvedExpression {
                        kind: crate::semantic::ResolvedExpressionKind::MacroCall {
                            name: macro_name,
                            format_string,
                            args,
                        },
                        resolved_type: return_type,
                    };
                    statements.push(ResolvedStatement::Expression(Box::new(expr)));
                }
            }
        }

        std::mem::swap(&mut self.current_scope, &mut block_scope);

        // Backpropagate return type to tail expression variable
        // If the tail expression is a simple variable reference with Unknown type params,
        // and we have an expected return type from the function context, update the variable's type.
        if let Some(tail) = &tail_expression {
            if let ResolvedExpressionKind::Variable(var_id) = &tail.kind {
                if let Some(expected_return_type) = self.function_return_type_stack.last().cloned() {
                    // Check if update is needed first (immutable borrow)
                    let should_update = if let Some(SymbolInfo::Variable { ty, .. }) =
                        self.module.symbol_table.get(*var_id)
                    {
                        self.should_update_type(ty, &expected_return_type)
                    } else {
                        false
                    };

                    // Then update if needed (mutable borrow)
                    if should_update {
                        if let Some(SymbolInfo::Variable { ty, .. }) =
                            self.module.symbol_table.get_mut(*var_id)
                        {
                            *ty = expected_return_type;
                        }
                    }
                }
            }
        }

        ResolvedBlock {
            statements,
            tail_expression,
        }
    }

    /// Analyze a local (let) statement
    fn analyze_local(&mut self, local: &syn::Local) -> ResolvedStatement<'id> {
        // Analyze the pattern - this creates the variable in the symbol table
        // Note: If the pattern has a type annotation (e.g., `let x: i64 = ...`),
        // the variable is created with that explicit type
        let pattern = self.analyze_pattern(&local.pat);

        // Get the explicit type annotation from the pattern if present
        let explicit_type = if let ResolvedPattern::Identifier { id, .. } = &pattern {
            if let Some(SymbolInfo::Variable { ty, .. }) = self.module.symbol_table.get(*id) {
                if !matches!(ty, ResolvedType::Unknown) {
                    Some(ty.clone())
                } else {
                    None
                }
            } else {
                None
            }
        } else {
            None
        };

        // Analyze the initializer expression with expected type hint if present
        // This enables bidirectional type inference for generic methods like .into(), .collect()
        let initializer = local.init.as_ref().map(|init| {
            Box::new(self.analyze_expr_with_expected(&init.expr, explicit_type.as_ref()))
        });

        // Determine the final resolved type:
        // 1. Use explicit type annotation if present (e.g., `let nums: Vec<i64> = ...`)
        // 2. Otherwise use the initializer's type
        // 3. Fall back to Unknown
        let resolved_type = explicit_type
            .or_else(|| initializer.as_ref().map(|e| e.resolved_type.clone()))
            .unwrap_or(ResolvedType::Unknown);

        // Update variable types in the symbol table with the resolved type
        // This handles both simple identifiers and complex patterns like tuple destructuring
        self.propagate_type_to_pattern(&pattern, &resolved_type);

        ResolvedStatement::Let {
            pattern,
            resolved_type,
            initializer,
        }
    }

    /// Recursively propagate a resolved type to all variables within a pattern.
    /// This handles tuple destructuring by matching element types to pattern elements.
    fn propagate_type_to_pattern(
        &mut self,
        pattern: &ResolvedPattern<'id>,
        resolved_type: &ResolvedType<'id>,
    ) {
        match (pattern, resolved_type) {
            // Simple identifier - update the variable's type
            (ResolvedPattern::Identifier { id, .. }, ty) => {
                if let Some(SymbolInfo::Variable { ty: var_ty, .. }) =
                    self.module.symbol_table.get_mut(*id)
                {
                    if matches!(var_ty, ResolvedType::Unknown) {
                        *var_ty = ty.clone();
                    }
                }
            }

            // Tuple pattern with tuple type - propagate element types
            (ResolvedPattern::Tuple(sub_patterns), ResolvedType::Tuple(element_types)) => {
                for (sub_pattern, element_type) in sub_patterns.iter().zip(element_types.iter()) {
                    self.propagate_type_to_pattern(sub_pattern, element_type);
                }
            }

            // Tuple struct pattern - propagate element types
            (ResolvedPattern::TupleStruct { patterns, .. }, ResolvedType::Tuple(element_types)) => {
                for (sub_pattern, element_type) in patterns.iter().zip(element_types.iter()) {
                    self.propagate_type_to_pattern(sub_pattern, element_type);
                }
            }

            // At pattern (name @ subpattern) - propagate to both
            (ResolvedPattern::At { id, subpattern, .. }, ty) => {
                // Update the binding variable
                if let Some(SymbolInfo::Variable { ty: var_ty, .. }) =
                    self.module.symbol_table.get_mut(*id)
                {
                    if matches!(var_ty, ResolvedType::Unknown) {
                        *var_ty = ty.clone();
                    }
                }
                // Also propagate to subpattern
                self.propagate_type_to_pattern(subpattern, ty);
            }

            // Other patterns (Wildcard, Literal, etc.) don't need type propagation
            _ => {}
        }
    }

    /// Parse macro arguments for statement-level macros
    /// Returns (format_string if present, list of expressions)
    fn parse_macro_args_for_stmt(
        &mut self,
        tokens_str: &str,
        macro_name: &str,
    ) -> (Option<String>, Vec<ResolvedExpression<'id>>) {
        let tokens_str = tokens_str.trim();

        // For format-like macros, the first argument is a format string
        // Note: assert is NOT a format macro - its first arg is a condition expression
        let is_format_macro = matches!(
            macro_name,
            "format"
                | "println"
                | "eprintln"
                | "print"
                | "eprint"
                | "panic"
                | "write"
                | "writeln"
        );

        if tokens_str.is_empty() {
            return (None, Vec::new());
        }

        // Split by commas (being careful about nested structures)
        let parts = self.split_macro_args_for_stmt(tokens_str);

        let mut format_string = None;
        let mut args = Vec::new();
        let mut start_idx = 0;

        // Extract format string if this is a format macro
        if is_format_macro && !parts.is_empty() {
            let first = parts[0].trim();
            if first.starts_with('"') || first.starts_with("r#") || first.starts_with("r\"") {
                // Extract the string literal
                format_string = Some(self.extract_string_literal_for_stmt(first));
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
                args.push(ResolvedExpression {
                    kind: ResolvedExpressionKind::Literal(ResolvedLiteral::String(part.to_string())),
                    resolved_type: ResolvedType::Primitive(PrimitiveType::String),
                });
            }
        }

        (format_string, args)
    }

    /// Split macro arguments by commas, respecting nested structures
    fn split_macro_args_for_stmt(&self, s: &str) -> Vec<String> {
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
                // Only treat < as opening bracket if followed by an identifier (generic type)
                '<' if !in_string => {
                    // Check if this looks like a generic type (preceded by identifier or ::)
                    let trimmed = current.trim_end();
                    let is_generic = trimmed.ends_with(|c: char| c.is_alphanumeric() || c == '_' || c == ':');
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
    fn extract_string_literal_for_stmt(&self, s: &str) -> String {
        let s = s.trim();
        if s.starts_with("r#\"") && s.ends_with("\"#") {
            // Raw string: r#"content"#
            s[3..s.len() - 2].to_string()
        } else if s.starts_with("r\"") && s.ends_with('"') {
            // Raw string: r"content"
            s[2..s.len() - 1].to_string()
        } else if s.starts_with('"') && s.ends_with('"') {
            // Regular string: "content"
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
