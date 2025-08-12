pub mod compile_expression;
mod compile_item;
mod compile_local;
mod compile_macro;

use crate::compilers::{
    CompilerContext,
    compile_block::{self, BlockCompiler},
    compile_pattern::PatternCompiler,
    compile_type::TypeCompiler,
};
use bon::Builder;
use convert_case::{Case::Camel, Casing};
use syn::{Expr, ExprIf, Local, Pat, Stmt};

pub use crate::compilers::compile_statement::{
    compile_expression::ExpressionCompiler, compile_item::ItemCompiler,
    compile_local::LocalCompiler, compile_macro::MacroCompiler,
};

#[derive(Builder)]
pub struct StatementCompiler<'a> {
    context: &'a CompilerContext,
    local_compiler: LocalCompiler<'a>,
    item_compiler: ItemCompiler<'a>,
    pub expression_compiler: ExpressionCompiler<'a>,
    macro_compiler: MacroCompiler<'a>,
}

impl<'a> StatementCompiler<'a> {
    pub fn compile(&self, stmt: &Stmt) -> String {
        match stmt {
            Stmt::Local(local) => self.local_compiler.compile(local),
            Stmt::Item(item) => self.item_compiler.compile(item, self),
            Stmt::Expr(expr, Some(_)) => {
                // Check if this is an if expression used as a statement
                match expr {
                    Expr::If(if_expr) => {
                        // Check if this is an "if let" expression
                        if let Expr::Let(let_expr) = &*if_expr.cond {
                            return self.compile_if_let(
                                let_expr,
                                &if_expr.then_branch,
                                if_expr.else_branch.as_ref(),
                                false,
                            );
                        }
                        // ... existing code ...
                        self.compile_if_statement(if_expr)
                    }
                    _ => {
                        // ... existing code ...
                        self.expression_compiler.compile(expr, &self) + ";"
                    }
                }
            }
            Stmt::Expr(expr, None) => {
                // Check if this is an if expression that should return a value
                match expr {
                    Expr::If(if_expr) => {
                        // For if expressions in return contexts, ensure they return values
                        let compiled_if = self
                            .expression_compiler
                            .compile_if_expression(if_expr, self);
                        if compiled_if.trim_start().starts_with("if ") {
                            // This is a statement-style if - add semicolon
                            format!("{};", compiled_if)
                        } else {
                            // This is an expression-style if - it should return a value
                            compiled_if
                        }
                    }
                    _ => {
                        // ... existing code ...
                        self.expression_compiler.compile(expr, self) + ";"
                    }
                }
            }
            Stmt::Macro(macro_stmt) => {
                // Try to extract and compile the macro
                let macro_name = macro_stmt
                    .mac
                    .path
                    .segments
                    .last()
                    .unwrap()
                    .ident
                    .to_string();
                let tokens = macro_stmt.mac.tokens.to_string();
                let result = match macro_name.as_str() {
                    "println" => {
                        if tokens.is_empty() {
                            "console.log(\"\")".to_string()
                        } else {
                            let args = self.parse_macro_tokens(&tokens);
                            if args.len() >= 2 {
                                // Handle format strings with template literals
                                let format_str = args[0].trim_matches('"');
                                let result = self.process_format_string(format_str, &args[1..]);
                                format!("console.log(`{}`)", result)
                            } else if args.len() == 1 {
                                let clean_arg = self.process_macro_argument(&args[0]);
                                format!("console.log({})", clean_arg)
                            } else {
                                "console.log(\"\")".to_string()
                            }
                        }
                    }
                    "print" => {
                        let args = self.parse_macro_tokens(&tokens);
                        if args.len() >= 2 {
                            let format_str = args[0].trim_matches('"');
                            let result = self.process_format_string(format_str, &args[1..]);
                            format!("console.log(`{}`)", result)
                        } else if args.len() == 1 {
                            let clean_arg = self.process_macro_argument(&args[0]);
                            format!("console.log({})", clean_arg)
                        } else {
                            "console.log(\"\")".to_string()
                        }
                    }
                    "eprintln" => {
                        let args = self.parse_macro_tokens(&tokens);
                        if args.len() >= 2 {
                            let format_str = args[0].trim_matches('"');
                            let result = self.process_format_string(format_str, &args[1..]);
                            format!("console.error(`{}`)", result)
                        } else if args.len() == 1 {
                            let clean_arg = self.process_macro_argument(&args[0]);
                            format!("console.error({})", clean_arg)
                        } else {
                            "console.error(\"\")".to_string()
                        }
                    }
                    "format" => {
                        let args = self.parse_macro_tokens(&tokens);
                        if args.len() >= 2 {
                            let format_str = args[0].trim_matches('"');
                            let mut result = format_str.to_string();
                            for arg in args.iter().skip(1) {
                                let clean_arg = self.process_macro_argument(arg);
                                result = result.replacen("{}", &format!("${{{}}}", clean_arg), 1);
                            }
                            format!("`{}`", result)
                        } else if args.len() == 1 {
                            let format_str = args[0].trim_matches('"');
                            format!("`{}`", format_str)
                        } else {
                            "format()".to_string()
                        }
                    }
                    "vec" => {
                        if tokens.is_empty() {
                            "[]".to_string()
                        } else {
                            let args = self.parse_macro_tokens(&tokens);
                            format!("[{}]", args.join(", "))
                        }
                    }
                    "panic" => {
                        if tokens.is_empty() {
                            "throw new Error(\"explicit panic\")".to_string()
                        } else {
                            let args = self.parse_macro_tokens(&tokens);
                            format!("throw new Error({})", args.join(", "))
                        }
                    }
                    "assert" => {
                        let args = self.parse_macro_tokens(&tokens);
                        if args.len() == 1 {
                            format!(
                                "if (!({0})) {{ throw new Error(\"assertion failed\"); }}",
                                args[0]
                            )
                        } else if args.len() >= 2 {
                            format!("if (!({0})) {{ throw new Error({1}); }}", args[0], args[1])
                        } else {
                            "if (false) { throw new Error(\"assertion failed\"); }".to_string()
                        }
                    }
                    "dbg" => {
                        let args = self.parse_macro_tokens(&tokens);
                        if args.len() == 1 {
                            format!("(console.log({}), {})", args[0], args[0])
                        } else {
                            format!(
                                "(console.log({}), {})",
                                args.join(", "),
                                args.last().unwrap_or(&"undefined".to_string())
                            )
                        }
                    }
                    "unreachable" => {
                        if tokens.is_empty() {
                            "throw new Error(\"unreachable code\")".to_string()
                        } else {
                            let args = self.parse_macro_tokens(&tokens);
                            format!("throw new Error({})", args.join(", "))
                        }
                    }
                    _ => format!("/* Macro: {}!({}) */", macro_name, tokens),
                };
                format!("{};", result)
            }
        }
    }

    fn parse_macro_tokens(&self, tokens: &str) -> Vec<String> {
        // Improved macro token parsing - splits on commas while respecting nested structures
        if tokens.trim().is_empty() {
            return vec![];
        }

        // Handle debug format specifiers and clean up tokens
        let clean_tokens = tokens.replace("{:?}", "{}");

        // Split by comma but preserve quoted strings, braces, parentheses, and brackets
        let mut args = Vec::new();
        let mut current_arg = String::new();
        let mut in_quotes = false;
        let mut quote_char = '"';
        let mut brace_depth = 0;
        let mut paren_depth = 0;
        let mut bracket_depth = 0;
        let mut chars = clean_tokens.chars().peekable();

        while let Some(c) = chars.next() {
            match c {
                '"' | '\'' => {
                    if !in_quotes {
                        in_quotes = true;
                        quote_char = c;
                    } else if c == quote_char {
                        in_quotes = false;
                    }
                    current_arg.push(c);
                }
                '{' if !in_quotes => {
                    brace_depth += 1;
                    current_arg.push(c);
                }
                '}' if !in_quotes => {
                    brace_depth -= 1;
                    current_arg.push(c);
                }
                '(' if !in_quotes => {
                    paren_depth += 1;
                    current_arg.push(c);
                }
                ')' if !in_quotes => {
                    paren_depth -= 1;
                    current_arg.push(c);
                }
                '[' if !in_quotes => {
                    bracket_depth += 1;
                    current_arg.push(c);
                }
                ']' if !in_quotes => {
                    bracket_depth -= 1;
                    current_arg.push(c);
                }
                ',' if !in_quotes && brace_depth == 0 && paren_depth == 0 && bracket_depth == 0 => {
                    if !current_arg.trim().is_empty() {
                        args.push(current_arg.trim().to_string());
                    }
                    current_arg.clear();
                }
                _ => {
                    current_arg.push(c);
                }
            }
        }

        if !current_arg.trim().is_empty() {
            args.push(current_arg.trim().to_string());
        }

        args
    }

    fn process_format_string(&self, format_str: &str, args: &[String]) -> String {
        let mut result = format_str.to_string();
        let mut arg_index = 0;
        let mut search_start = 0;

        // Handle format specifiers like {:.2}, {:?}, etc.
        // Process all placeholders from left to right
        loop {
            let start_pos = if let Some(pos) = result[search_start..].find('{') {
                search_start + pos
            } else {
                break; // No more placeholders
            };

            let end_pos = if let Some(pos) = result[start_pos..].find('}') {
                start_pos + pos
            } else {
                break; // No closing brace found
            };

            let placeholder = &result[start_pos..=end_pos];

            if arg_index < args.len() {
                let clean_arg = self.process_macro_argument(&args[arg_index]);

                // Handle different format specifiers
                let replacement = if placeholder.starts_with("{:.") {
                    // Precision specifier like {:.2}
                    if let Some(precision_str) = placeholder
                        .strip_prefix("{:.")
                        .and_then(|s| s.strip_suffix("}"))
                    {
                        if precision_str.parse::<u32>().is_ok() {
                            format!("${{({}).toFixed({})}}", clean_arg, precision_str)
                        } else {
                            format!("${{{}}}", clean_arg)
                        }
                    } else {
                        format!("${{{}}}", clean_arg)
                    }
                } else if placeholder.contains("%}") {
                    // Percentage formatting like {:.1%}
                    if let Some(inner) = placeholder
                        .strip_prefix("{:.")
                        .and_then(|s| s.strip_suffix("%}"))
                    {
                        if inner.parse::<u32>().is_ok() {
                            format!("${{({} * 100).toFixed({})}}%", clean_arg, inner)
                        } else {
                            format!("${{({} * 100).toFixed(1)}}%", clean_arg)
                        }
                    } else {
                        format!("${{{}}}", clean_arg)
                    }
                } else if placeholder == "{:?}" {
                    // Debug formatting
                    format!("${{JSON.stringify({})}}", clean_arg)
                } else if placeholder == "{}" {
                    // Simple placeholder
                    format!("${{{}}}", clean_arg)
                } else {
                    // Other format specifiers - just use the variable
                    format!("${{{}}}", clean_arg)
                };

                result = result.replacen(placeholder, &replacement, 1);
                // Move search_start to after the replacement
                search_start = start_pos + replacement.len();
                arg_index += 1;
            } else {
                // No more arguments, replace with empty string
                result = result.replacen(placeholder, "", 1);
                // search_start stays the same since we removed text
            }
        }

        result
    }

    fn process_macro_argument(&self, arg: &str) -> String {
        // Process macro arguments to handle field access and expressions properly
        let cleaned = arg.trim();

        // Check if this is a complex expression (contains if, match, etc.)
        if cleaned.contains(" if ") || cleaned.starts_with("if ") {
            // Try to parse and compile as an if expression using simple string manipulation
            // This is a fallback for cases where syn parsing isn't available in macro context
            let (converted_condition, converted_then, converted_else) = self
                .expression_compiler
                .process_if_expression_string(cleaned, self);
            return format!(
                "({} ? {} : {})",
                converted_condition, converted_then, converted_else
            );
        }

        // Handle method calls with more robust parentheses detection
        if let Some(paren_pos) = cleaned.rfind('(') {
            if cleaned.ends_with(')') {
                // This looks like a method call
                let method_part = &cleaned[..paren_pos];
                let args_part = &cleaned[paren_pos..]; // Keep the parentheses and any args

                if method_part.contains('.') {
                    // Object method call like "calc.get_value" or "test_user.get_display_name"
                    let parts: Vec<&str> = method_part.split('.').collect();
                    if parts.len() >= 2 {
                        let object_parts = &parts[..parts.len() - 1];
                        let method_name = parts[parts.len() - 1];

                        // Convert each part of the object path
                        let mut converted_object_parts = Vec::new();
                        for part in object_parts {
                            if *part == "self" {
                                converted_object_parts.push("this".to_string());
                            } else {
                                converted_object_parts.push(part.to_case(Camel));
                            }
                        }
                        let object_path = converted_object_parts.join(".");

                        let method_camel = method_name.to_case(Camel);
                        return format!("{}.{}{}", object_path, method_camel, args_part);
                    }
                } else {
                    // Simple method call like "some_method"
                    let method_camel = method_part.to_case(Camel);
                    return format!("{}{}", method_camel, args_part);
                }
            }
        }

        // Handle field access patterns
        if cleaned.contains('.') {
            let parts: Vec<&str> = cleaned.split('.').collect();
            let mut converted_parts = Vec::new();

            for part in parts {
                let trimmed_part = part.trim();
                if trimmed_part == "self" {
                    converted_parts.push("this".to_string());
                } else if trimmed_part.starts_with('"') || trimmed_part.parse::<f64>().is_ok() {
                    // String literal or number - keep as-is
                    converted_parts.push(trimmed_part.to_string());
                } else {
                    // Convert identifiers to camelCase
                    converted_parts.push(trimmed_part.to_case(Camel));
                }
            }
            return converted_parts.join(".");
        }

        // Handle simple cases
        if cleaned == "self" {
            "this".to_string()
        } else if cleaned.starts_with('"')
            || cleaned.starts_with('\'')
            || cleaned.parse::<f64>().is_ok()
            || cleaned == "true"
            || cleaned == "false"
        {
            // String literal, number, or boolean - return as-is
            cleaned.to_string()
        } else {
            // Regular identifier - convert to camelCase
            cleaned.to_case(Camel)
        }
    }

    fn compile_if_statement(&self, if_expr: &ExprIf) -> String {
        let condition = self.expression_compiler.compile(&if_expr.cond, &self);

        if let Some((_, else_branch)) = &if_expr.else_branch {
            match else_branch.as_ref() {
                Expr::If(nested_if) => {
                    // Handle else if chains
                    let then_body = self.compile_block(&if_expr.then_branch);
                    let else_body = self.compile_if_statement(nested_if);
                    format!(
                        "if ({}) {{\n{}\n}} else {}",
                        condition, then_body, else_body
                    )
                }
                _ => {
                    let then_body = self.compile_block(&if_expr.then_branch);
                    let else_body = match else_branch.as_ref() {
                        Expr::Block(block) => self.compile_block(&block.block),
                        _ => {
                            let expr_result = self.expression_compiler.compile(else_branch, &self);
                            format!("  {};", expr_result)
                        }
                    };
                    format!(
                        "if ({}) {{\n{}\n}} else {{\n{}\n}}",
                        condition, then_body, else_body
                    )
                }
            }
        } else {
            let then_body = self.compile_block(&if_expr.then_branch);
            format!("if ({}) {{\n{}\n}}", condition, then_body)
        }
    }

    fn compile_local(&self, local: &Local) -> String {
        let mut_keyword = if self.local_is_mutable(local) {
            "let"
        } else {
            "const"
        };

        match &local.pat {
            Pat::Ident(pat_ident) => {
                let var_name = &pat_ident.ident;
                let var_name_camel = &var_name.to_string().to_case(Camel);

                if let Some(local_init) = &local.init {
                    let value = self.expression_compiler.compile(&local_init.expr, &self);
                    if value == "[]" {
                        // Fallback: if variable name contains 'result', 'list', 'numbers', or 'values', use number[]
                        let ts_type = if var_name_camel.contains("result")
                            || var_name_camel.contains("list")
                            || var_name_camel.contains("numbers")
                            || var_name_camel.contains("values")
                        {
                            "number[]"
                        } else {
                            "any[]"
                        };
                        format!("{} {}: {} = [];", mut_keyword, var_name_camel, ts_type)
                    } else {
                        format!("{} {} = {};", mut_keyword, var_name_camel, value)
                    }
                } else {
                    format!("{} {};", mut_keyword, var_name_camel)
                }
            }
            Pat::Type(pat_type) => {
                // Handle patterns with type annotations like: let var: Type = value;
                if let Pat::Ident(pat_ident) = &*pat_type.pat {
                    let var_name = &pat_ident.ident;
                    let var_name_camel = &var_name.to_string().to_case(Camel);
                    let ts_type = TypeCompiler::builder()
                        .context(self.context)
                        .build()
                        .compile(&pat_type.ty);
                    if let Some(local_init) = &local.init {
                        let value = self.expression_compiler.compile(&local_init.expr, &self);
                        if value == "[]" {
                            format!("{} {}: {} = [];", mut_keyword, var_name_camel, ts_type)
                        } else {
                            format!(
                                "{} {}: {} = {};",
                                mut_keyword, var_name_camel, ts_type, value
                            )
                        }
                    } else {
                        format!("{} {}: {};", mut_keyword, var_name_camel, ts_type)
                    }
                } else {
                    // Complex typed pattern
                    format!("// Complex typed pattern")
                }
            }
            Pat::Tuple(pat_tuple) => {
                // Handle tuple destructuring: let (a, b) = tuple;
                let var_names: Vec<String> = pat_tuple
                    .elems
                    .iter()
                    .enumerate()
                    .map(|(i, elem)| match elem {
                        Pat::Ident(pat_ident) => pat_ident.ident.to_string().to_case(Camel),
                        _ => format!("item{}", i),
                    })
                    .collect();

                if let Some(local_init) = &local.init {
                    let value = self.expression_compiler.compile(&local_init.expr, &self);
                    format!("{} [{}] = {};", mut_keyword, var_names.join(", "), value)
                } else {
                    format!("{} [{}];", mut_keyword, var_names.join(", "))
                }
            }
            Pat::Struct(pat_struct) => {
                // Handle struct destructuring: let User { name, age } = user;
                // Support field renaming: let Point { x: width, y: height } = point;
                let mut field_mappings = Vec::new();
                for field in &pat_struct.fields {
                    let field_name = match &field.member {
                        syn::Member::Named(ident) => ident.to_string().to_case(Camel),
                        syn::Member::Unnamed(index) => format!("field{}", index.index),
                    };

                    // Check the pattern for this field - it might be renamed
                    let var_name = match &*field.pat {
                        syn::Pat::Ident(ident) => ident.ident.to_string().to_case(Camel),
                        _ => field_name.clone(), // Fallback for complex patterns
                    };

                    if field_name != var_name {
                        // Field is renamed: { fieldName: varName }
                        field_mappings.push(format!("{}: {}", field_name, var_name));
                    } else {
                        // No rename: { fieldName }
                        field_mappings.push(field_name);
                    }
                }

                if let Some(local_init) = &local.init {
                    let value = self.expression_compiler.compile(&local_init.expr, &self);
                    format!(
                        "{} {{ {} }} = {};",
                        mut_keyword,
                        field_mappings.join(", "),
                        value
                    )
                } else {
                    format!("{} {{ {} }};", mut_keyword, field_mappings.join(", "))
                }
            }
            _ => {
                // For any other pattern, try to extract a simple variable name and proceed
                if let Some(local_init) = &local.init {
                    let value = self.expression_compiler.compile(&local_init.expr, &self);
                    // Try to create a temp variable name based on the pattern
                    let temp_name = match local.pat {
                        Pat::Wild(_) => "_",
                        _ => "temp",
                    };
                    format!("{} {} = {};", mut_keyword, temp_name, value)
                } else {
                    "// Unsupported pattern".to_string()
                }
            }
        }
    }

    fn local_is_mutable(&self, local: &Local) -> bool {
        // In TypeScript, we prefer let for most variables since Rust mut doesn't directly translate
        // Check if the pattern has a mutability marker or if it's reassigned
        match &local.pat {
            Pat::Ident(pat_ident) => pat_ident.mutability.is_some(),
            _ => false,
        }
    }

    pub fn compile_if_for_return(&self, if_expr: &ExprIf) -> String {
        if let Expr::Let(let_expr) = &*if_expr.cond {
            return self.compile_if_let(
                let_expr,
                &if_expr.then_branch,
                if_expr.else_branch.as_ref(),
                true,
            );
        }
        // ... existing code ...
        let condition = self.expression_compiler.compile(&if_expr.cond, &self);

        if let Some((_, else_branch)) = &if_expr.else_branch {
            match else_branch.as_ref() {
                Expr::If(nested_if) => {
                    // Handle else if chains
                    let then_body =
                        compile_block::compile_block_return_body(&if_expr.then_branch, &self);
                    let else_body = self.compile_if_for_return(nested_if);
                    format!(
                        "if ({}) {{\n{}\n}} else {}",
                        condition, then_body, else_body
                    )
                }
                _ => {
                    let then_body =
                        compile_block::compile_block_return_body(&if_expr.then_branch, &self);
                    let else_body = match else_branch.as_ref() {
                        Expr::Block(block) => self
                            .expression_compiler
                            .expr_block_compiler
                            .compile(block, &self),
                        _ => format!(
                            "  return {};",
                            self.expression_compiler.compile(else_branch, &self)
                        ),
                    };
                    format!(
                        "if ({}) {{\n{}\n}} else {{\n{}\n}}",
                        condition, then_body, else_body
                    )
                }
            }
        } else {
            let then_body = compile_block::compile_block_return_body(&if_expr.then_branch, &self);
            format!("if ({}) {{\n{}\n}}", condition, then_body)
        }
    }

    pub fn extract_if_condition(&self, line: &str) -> String {
        // Extract condition from "if (condition) {"
        if let Some(start) = line.find('(') {
            if let Some(end) = line.rfind(')') {
                return line[start + 1..end].trim().to_string();
            }
        }
        line.to_string()
    }

    fn compile_if_let(
        &self,
        let_expr: &syn::ExprLet,
        then_block: &syn::Block,
        else_branch: Option<&(syn::token::Else, Box<syn::Expr>)>,
        return_context: bool,
    ) -> String {
        let expr_value = self.expression_compiler.compile(&let_expr.expr, self);
        let temp_var = "__if_let_temp";
        let mut result = String::new();

        let pattern_compiler = PatternCompiler::builder().context(self.context).build();

        result.push_str(&format!("const {} = {};\n", temp_var, expr_value));
        let pattern_condition = pattern_compiler.compile(&let_expr.pat, temp_var, self);
        result.push_str(&format!("if ({}) {{\n", pattern_condition));
        pattern_compiler.extract_pattern_bindings(&let_expr.pat, temp_var, &mut result, "  ");
        let then_body = if return_context {
            let mut then_lines = Vec::new();
            for (i, stmt) in then_block.stmts.iter().enumerate() {
                let is_last = i == then_block.stmts.len() - 1;
                match stmt {
                    syn::Stmt::Expr(expr, None) if is_last => {
                        // Last expression - ensure it returns a value
                        let compiled_expr = self.expression_compiler.compile(expr, self);
                        if compiled_expr.trim_start().starts_with("return ") {
                            then_lines.push(format!("    {}", compiled_expr));
                        } else if compiled_expr.trim_start().starts_with("if ") {
                            // Nested if statement - wrap in IIFE to ensure it returns a value
                            // and ensure all branches return values
                            let if_block = format!("(() => {{\n      {}\n    }})()", compiled_expr);
                            let ensured_if_block =
                                compile_block::ensure_block_returns(&if_block, &self);
                            then_lines.push(format!("    return {};", ensured_if_block));
                        } else {
                            then_lines.push(format!("    return {};", compiled_expr));
                        }
                    }
                    syn::Stmt::Expr(expr, None) => {
                        // Not the last expression - compile as statement
                        let compiled_expr = self.expression_compiler.compile(expr, self);
                        if compiled_expr.trim_start().starts_with("if ") {
                            // Nested if statement - wrap in IIFE to ensure it returns a value
                            // and ensure all branches return values
                            let if_block = format!("(() => {{\n      {}\n    }})()", compiled_expr);
                            let ensured_if_block =
                                compile_block::ensure_block_returns(&if_block, &self);
                            then_lines.push(format!("    {};", ensured_if_block));
                        } else {
                            then_lines.push(format!("    {};", compiled_expr));
                        }
                    }
                    _ => {
                        then_lines.push(format!("    {}", self.compile(stmt)));
                    }
                }
            }
            then_lines.join("\n")
        } else {
            self.compile_block(then_block)
        };
        result.push_str(&then_body);
        if let Some((_, else_expr)) = else_branch {
            result.push_str("} else {\n");
            let else_body = match else_expr.as_ref() {
                syn::Expr::Block(block) => {
                    if return_context {
                        let mut else_lines = Vec::new();
                        for (i, stmt) in block.block.stmts.iter().enumerate() {
                            let is_last = i == block.block.stmts.len() - 1;
                            match stmt {
                                syn::Stmt::Expr(expr, None) if is_last => {
                                    // Last expression - ensure it returns a value
                                    let compiled_expr =
                                        self.expression_compiler.compile(expr, self);
                                    if compiled_expr.trim_start().starts_with("return ") {
                                        else_lines.push(format!("    {}", compiled_expr));
                                    } else if compiled_expr.trim_start().starts_with("if ") {
                                        // Nested if statement - wrap in IIFE to ensure it returns a value
                                        // and ensure all branches return values
                                        let if_block = format!(
                                            "(() => {{\n      {}\n    }})()",
                                            compiled_expr
                                        );
                                        let ensured_if_block =
                                            compile_block::ensure_block_returns(&if_block, &self);
                                        else_lines
                                            .push(format!("    return {};", ensured_if_block));
                                    } else {
                                        else_lines.push(format!("    return {};", compiled_expr));
                                    }
                                }
                                syn::Stmt::Expr(expr, None) => {
                                    // Not the last expression - compile as statement
                                    let compiled_expr =
                                        self.expression_compiler.compile(expr, self);
                                    if compiled_expr.trim_start().starts_with("if ") {
                                        // Nested if statement - wrap in IIFE to ensure it returns a value
                                        // and ensure all branches return values
                                        let if_block = format!(
                                            "(() => {{\n      {}\n    }})()",
                                            compiled_expr
                                        );
                                        let ensured_if_block =
                                            compile_block::ensure_block_returns(&if_block, &self);
                                        else_lines.push(format!("    {};", ensured_if_block));
                                    } else {
                                        else_lines.push(format!("    {};", compiled_expr));
                                    }
                                }
                                _ => {
                                    else_lines.push(format!("    {}", self.compile(stmt)));
                                }
                            }
                        }
                        else_lines.join("\n")
                    } else {
                        self.compile_block(&block.block)
                    }
                }
                _ => {
                    let else_expr_str = self.expression_compiler.compile(else_expr, self);
                    if return_context {
                        format!("    return {};", else_expr_str)
                    } else {
                        format!("  {};", else_expr_str)
                    }
                }
            };
            result.push_str(&else_body);
        }
        result.push_str("}\n");
        if return_context {
            format!("(() => {{\n{}\n}})()", result)
        } else {
            result
        }
    }
}

impl BlockCompiler<'_> for StatementCompiler<'_> {
    fn compile_block(&self, block: &syn::Block) -> String {
        let mut statements = Vec::new();

        for stmt in &block.stmts {
            let compiled = self.compile(stmt);
            statements.push(format!("  {}", compiled));
        }

        statements.join("\n")
    }
}
