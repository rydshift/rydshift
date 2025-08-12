// Placeholder for other compilers - these would be in separate files

use crate::compilers::compile_statement::{ExpressionCompiler, StatementCompiler};
use syn::{Block, Expr, Stmt};

pub trait BlockCompiler<'a> {
    fn compile_block(&self, block: &Block) -> String;
}

pub fn compile_with_return<'a>(
    block: &Block,
    return_type: &str,
    statement_compiler: &'a StatementCompiler,
) -> String {
    let mut statements = Vec::new();

    for (i, stmt) in block.stmts.iter().enumerate() {
        let is_last = i == block.stmts.len() - 1;

        match stmt {
            Stmt::Expr(expr, _) if is_last && return_type != "void" => {
                // Last expression becomes a return statement - use context-aware compilation
                match expr {
                    Expr::If(if_expr) => {
                        // Generate proper if/else statements for return context
                        statements.push(statement_compiler.compile_if_for_return(if_expr));
                    }
                    _ => {
                        statements.push(format!(
                            "return {};",
                            statement_compiler
                                .expression_compiler
                                .compile(expr, statement_compiler),
                        ));
                    }
                }
            }
            _ => {
                statements.push(statement_compiler.compile(stmt));
            }
        }
    }

    statements
        .join("\n")
        .lines()
        .map(|line| format!("  {}", line))
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn ensure_block_returns<'a>(block: &str, statement_compiler: &'a StatementCompiler) -> String {
    let lines: Vec<&str> = block.lines().collect();
    let mut result: Vec<String> = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim();

        if line.starts_with("if ") {
            // Find the full if/else block
            let (if_block_end, has_else) = find_if_block_end(&lines[i..]);
            let if_block = &lines[i..i + if_block_end];
            let if_condition = statement_compiler.extract_if_condition(line);

            // Find the body of the if branch
            let mut brace_count = 0;
            let mut if_body_start = None;
            let mut if_body_end = None;

            for (j, l) in if_block.iter().enumerate() {
                if l.contains('{') {
                    brace_count += l.chars().filter(|&c| c == '{').count();
                    if if_body_start.is_none() {
                        if_body_start = Some(j);
                    }
                }
                if l.contains('}') {
                    brace_count -= l.chars().filter(|&c| c == '}').count();
                    if brace_count == 0 && if_body_start.is_some() && if_body_end.is_none() {
                        if_body_end = Some(j);
                        break;
                    }
                }
            }

            let if_body = if let (Some(start), Some(end)) = (if_body_start, if_body_end) {
                &if_block[start + 1..end]
            } else {
                &[][..]
            };

            let processed_if_body = ensure_block_returns(&if_body.join("\n"), statement_compiler);
            let processed_if_body = ensure_last_line_is_return(&processed_if_body);

            result.push(format!("if ({}) {{", if_condition));
            for l in processed_if_body.lines() {
                result.push(format!("  {}", l));
            }
            result.push("}".to_string());

            // Handle else branch
            if has_else {
                // Find else body
                let mut else_body_start = None;
                let mut else_body_end = None;
                let mut brace_count = 0;

                for (j, l) in if_block.iter().enumerate().rev() {
                    if l.trim().starts_with("else") {
                        else_body_start = Some(j);
                        break;
                    }
                }

                if let Some(else_start) = else_body_start {
                    for (j, l) in if_block[else_start..].iter().enumerate() {
                        if l.contains('{') {
                            brace_count += l.chars().filter(|&c| c == '{').count();
                            if else_body_end.is_none() {
                                else_body_end = Some(j);
                            }
                        }
                        if l.contains('}') {
                            brace_count -= l.chars().filter(|&c| c == '}').count();
                            if brace_count == 0 && else_body_end.is_some() {
                                else_body_end = Some(j);
                                break;
                            }
                        }
                    }

                    let else_body = if let Some(end) = else_body_end {
                        &if_block[else_start + 1..else_start + end]
                    } else {
                        &[][..]
                    };

                    let processed_else_body =
                        ensure_block_returns(&else_body.join("\n"), statement_compiler);
                    let processed_else_body = ensure_last_line_is_return(&processed_else_body);

                    result.push("else {".to_string());
                    for l in processed_else_body.lines() {
                        result.push(format!("  {}", l));
                    }
                    result.push("}".to_string());
                }
            } else {
                // No else branch: only add return undefined if the if branch doesn't return
                let if_body_returns = if let (Some(start), Some(end)) = (if_body_start, if_body_end)
                {
                    let if_body = &if_block[start + 1..end];
                    if_body
                        .iter()
                        .any(|line| line.trim().starts_with("return "))
                } else {
                    false
                };

                if !if_body_returns {
                    result.push("else {".to_string());
                    result.push("  return undefined;".to_string());
                    result.push("}".to_string());
                }
            }

            i += if_block_end;
        } else if line.starts_with("return ") {
            result.push(line.to_string());
            i += 1;
        } else if i == lines.len() - 1 {
            // Last line without return - add return
            result.push(format!("return {};", line));
            i += 1;
        } else {
            result.push(line.to_string());
            i += 1;
        }
    }

    // Clean up the result by removing extra semicolons and fixing formatting
    let result_str = result.join("\n");
    result_str
        .replace(";;", ";")
        .replace("return })();", "return (() => {})();")
        .replace("return })();;", "return (() => {})();")
}

pub fn extract_block_body(lines: &[&str]) -> String {
    lines
        .iter()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

pub fn compile_block_return_body<'a>(
    block: &Block,
    statement_compiler: &'a StatementCompiler,
) -> String {
    let mut statements = Vec::new();

    for (i, stmt) in block.stmts.iter().enumerate() {
        let is_last = i == block.stmts.len() - 1;

        match stmt {
            Stmt::Expr(expr, None) if is_last => {
                // Last expression becomes a return statement
                if let syn::Expr::If(if_expr) = expr {
                    // Manually emit IIFE with explicit return in both branches
                    let condition = statement_compiler
                        .expression_compiler
                        .compile(&if_expr.cond, statement_compiler);
                    let then_body_raw =
                        compile_block_return_body(&if_expr.then_branch, statement_compiler);
                    let then_body = ensure_block_returns(&then_body_raw, statement_compiler);
                    let else_body_raw = if let Some((_, else_expr)) = &if_expr.else_branch {
                        match else_expr.as_ref() {
                            syn::Expr::Block(block) => {
                                compile_block_return_body(&block.block, statement_compiler)
                            }
                            _ => statement_compiler
                                .expression_compiler
                                .compile(else_expr, statement_compiler),
                        }
                    } else {
                        "undefined".to_string()
                    };
                    let else_body = ensure_block_returns(&else_body_raw, statement_compiler);
                    statements.push(format!(
                        "  return (() => {{\n    if ({}) {{\n{}\n    }} else {{\n{}\n    }}\n  }})();",
                        condition,
                        then_body.replace("\n", "\n    "),
                        else_body.replace("\n", "\n    ")
                    ));
                } else {
                    let compiled_expr = statement_compiler
                        .expression_compiler
                        .compile(expr, statement_compiler);
                    if compiled_expr.trim_start().starts_with("return ") {
                        statements.push(format!("  {}", compiled_expr));
                    } else {
                        statements.push(format!("  return {};", compiled_expr));
                    }
                }
            }
            Stmt::Expr(expr, None) => {
                // Not the last expression - compile as statement
                let compiled_expr = statement_compiler
                    .expression_compiler
                    .compile(expr, statement_compiler);
                if compiled_expr.trim_start().starts_with("if ") {
                    // Nested if statement - wrap in IIFE to ensure it returns a value
                    statements.push(format!("  (() => {{\n    {}\n  }})();", compiled_expr));
                } else {
                    statements.push(format!("  {};", compiled_expr));
                }
            }
            _ => {
                let compiled = statement_compiler.compile(stmt);
                statements.push(format!("  {}", compiled));
            }
        }
    }

    statements.join("\n")
}

pub fn find_if_block_end(lines: &[&str]) -> (usize, bool) {
    let mut brace_count = 0;
    let mut in_if_block = false;
    let mut has_else = false;

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if trimmed.starts_with("if ") {
            in_if_block = true;
        }

        if in_if_block {
            if trimmed.contains('{') {
                brace_count += trimmed.chars().filter(|&c| c == '{').count();
            }
            if trimmed.contains('}') {
                brace_count -= trimmed.chars().filter(|&c| c == '}').count();
            }

            if brace_count == 0 && trimmed.starts_with("}") {
                // Check if next line is else
                if i + 1 < lines.len() && lines[i + 1].trim().starts_with("else") {
                    has_else = true;
                    // Continue to find the end of the else block
                    continue;
                } else {
                    return (i + 1, has_else);
                }
            }
        }
    }

    (lines.len(), has_else)
}

/// Ensures the last non-empty line is a return statement; if not, prepends 'return '.
pub fn ensure_last_line_is_return(block: &str) -> String {
    let mut lines: Vec<&str> = block.lines().collect();
    // Find last non-empty line
    let mut last_idx = None;
    for (i, l) in lines.iter().enumerate().rev() {
        if !l.trim().is_empty() {
            last_idx = Some(i);
            break;
        }
    }
    if let Some(idx) = last_idx {
        let last = lines[idx].trim();
        if last.starts_with("return ") {
            // Already a return
            return block.to_string();
        } else if last.starts_with("if ") {
            // Don't add return to if, but ensure its branches return
            return block.to_string();
        } else {
            // Prepend return
            let new_line = format!("return {};", last);
            lines[idx] = &new_line;
            return lines.join("\n");
        }
    }
    block.to_string()
}

pub fn ensure_if_block_returns<'a>(
    lines: &[&str],
    statement_compiler: &'a StatementCompiler,
) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();
    let mut i = 0;

    while i < lines.len() {
        let line = lines[i].trim();

        if line.starts_with("if ") {
            // Find the if block
            let (if_end, has_else) = find_if_block_end(&lines[i..]);
            let if_block = &lines[i..i + if_end];

            // Extract if condition
            let if_condition = statement_compiler.extract_if_condition(line);
            result.push(format!("if ({}) {{", if_condition));

            // Process if body
            let if_body = extract_block_body(&if_block[1..if_block.len() - 1]);
            let processed_if_body = ensure_block_returns(&if_body, statement_compiler);
            for body_line in processed_if_body.lines() {
                result.push(format!("  {}", body_line.trim()));
            }

            if has_else {
                // Find else block
                let else_start = if_block.len();
                let else_block = &lines[i + else_start..];
                let (else_end, _) = find_if_block_end(else_block);
                let else_body = extract_block_body(&else_block[1..else_end - 1]);

                result.push("} else {".to_string());
                let processed_else_body = ensure_block_returns(&else_body, statement_compiler);
                for body_line in processed_else_body.lines() {
                    result.push(format!("  {}", body_line.trim()));
                }
                result.push("}".to_string());

                i += else_start + else_end;
            } else {
                result.push("}".to_string());
                i += if_end;
            }
        } else {
            result.push(line.to_string());
            i += 1;
        }
    }

    result
}

pub fn block_contains_returns<'a>(
    block: &Block,
    expression_compiler: &'a ExpressionCompiler,
) -> bool {
    for stmt in &block.stmts {
        match stmt {
            Stmt::Expr(expr, _) => {
                if expression_compiler.contains_returns(expr) {
                    return true;
                }
            }
            _ => {}
        }
    }
    false
}
