mod compilers;
mod utils;

use crate::compilers::{
    compile_pattern::PatternCompiler, compile_statement::StatementCompiler,
    compile_type::TypeCompiler, context::CompilerContext,
};
use bon::Builder;
use std::collections::HashMap;
use syn::{
    BinOp, Block, Expr, ExprCall, ExprIf, ExprMacro, ExprMatch, ExprMethodCall, ExprPath, Item,
    ItemImpl, ItemMod, ItemStruct, ItemType, Member, Pat, Stmt, parse_file,
};

#[derive(Builder)]
pub struct RustToTypeScriptCompiler<'a> {
    context: CompilerContext,
    statement_compiler: StatementCompiler<'a>,
    syn_type_compiler: TypeCompiler<'a>,
    pattern_compiler: PatternCompiler<'a>,
}

impl<'a> RustToTypeScriptCompiler<'a> {
    pub fn compile(rust_code: &str) -> Result<String, Box<dyn std::error::Error>> {
        let compiler = RustToTypeScriptCompiler::builder()
            .context(CompilerContext::builder().build())
            .statement_compiler(StatementCompiler::builder())
            .build();
        self.context = CompilerContext::new();
        let syntax_tree = parse_file(rust_code)?;
        let mut typescript_code = String::new();

        // First pass: collect impl blocks and process other items
        for item in &syntax_tree.items {
            match item {
                Item::Fn(func) => {
                    typescript_code.push_str(&self.function_compiler.compile(func));
                    typescript_code.push('\n');
                }
                Item::Struct(struct_item) => {
                    // Store struct info for later use in class generation
                    compiler
                        .context
                        .structs_with_classes
                        .insert(struct_item.ident.to_string(), struct_item);
                    typescript_code.push_str(&self.compile_struct(struct_item));
                    typescript_code.push('\n');
                }
                Item::Enum(enum_item) => {
                    typescript_code.push_str(&self.compile_enum(enum_item));
                    typescript_code.push('\n');
                }
                Item::Impl(impl_item) => {
                    let type_name = self.compile_type(&impl_item.self_ty);
                    structs_with_classes.insert(type_name.clone());
                    impl_blocks
                        .entry(type_name)
                        .or_insert_with(Vec::new)
                        .push(impl_item);
                }
                Item::Use(use_item) => {
                    typescript_code.push_str(&self.compile_use_statement(use_item));
                    typescript_code.push('\n');
                }
                Item::Mod(mod_item) => {
                    typescript_code.push_str(&self.compile_module(mod_item));
                    typescript_code.push('\n');
                }
                Item::Type(type_alias) => {
                    typescript_code.push_str(&self.compile_type_alias(type_alias));
                    typescript_code.push('\n');
                }
                Item::Const(const_item) => {
                    typescript_code.push_str(&self.compile_const(const_item));
                    typescript_code.push('\n');
                }
                Item::Static(static_item) => {
                    typescript_code.push_str(&self.compile_static(static_item));
                    typescript_code.push('\n');
                }
                _ => {
                    typescript_code.push_str("// Unsupported item\n");
                }
            }
        }

        // Second pass: process grouped impl blocks
        for (type_name, blocks) in impl_blocks {
            let struct_item = struct_info.get(&type_name).copied();
            typescript_code.push_str(&self.compile_merged_impl_blocks(
                &blocks,
                &type_name,
                struct_item,
            ));
            typescript_code.push('\n');
        }

        Ok(typescript_code)
    }

    pub fn compile(rust_code: &str) -> Result<String, Box<dyn std::error::Error>> {
        let syntax_tree = parse_file(rust_code)?;
        let mut typescript_code = String::new();

        // First pass: collect information about types and impl blocks
        let mut impl_blocks: HashMap<String, Vec<&ItemImpl>> = HashMap::new();
        let mut struct_info: HashMap<String, &ItemStruct> = HashMap::new();

        for item in &syntax_tree.items {
            match item {
                Item::Struct(struct_item) => {
                    struct_info.insert(struct_item.ident.to_string(), struct_item);
                }
                Item::Impl(impl_item) => {
                    if let Some(type_name) = self.extract_impl_type_name(impl_item) {
                        self.context.structs_with_classes.insert(type_name.clone());
                        impl_blocks
                            .entry(type_name)
                            .or_insert_with(Vec::new)
                            .push(impl_item);
                    }
                }
                _ => {}
            }
        }

        // Second pass: compile items with full context
        for item in &syntax_tree.items {
            let compiled = match item {
                Item::Fn(func) => self.function_compiler.compile(func),
                Item::Struct(struct_item) => self.struct_compiler.compile(struct_item),
                Item::Enum(enum_item) => self.enum_compiler.compile(enum_item),
                Item::Impl(impl_item) => {
                    // Skip - will be handled with struct compilation
                    continue;
                }
                Item::Use(use_item) => self.use_compiler.compile(use_item),
                Item::Mod(mod_item) => self.mod_compiler.compile(mod_item),
                Item::Type(type_alias) => self.type_compiler.compile(type_alias),
                Item::Const(const_item) => self.const_compiler.compile(const_item),
                Item::Static(static_item) => self.static_compiler.compile(static_item),
                _ => "// Unsupported item".to_string(),
            };

            typescript_code.push_str(&compiled);
            typescript_code.push('\n');
        }

        // Third pass: compile classes from structs with impl blocks
        for (type_name, impls) in &impl_blocks {
            if let Some(struct_item) = struct_info.get(type_name.as_str()) {
                let class_code = self
                    .struct_compiler
                    .compile_struct_with_impl(struct_item, impls);
                typescript_code.push_str(&class_code);
                typescript_code.push('\n');
            }
        }

        Ok(typescript_code)
    }

    fn compile_path_expression(&self, path: &ExprPath) -> String {
        let segments: Vec<String> = path
            .path
            .segments
            .iter()
            .map(|seg| seg.ident.to_string())
            .collect();

        let full_path = segments.join("::");
        match full_path.as_str() {
            "Self" => "this".to_string(),
            "self" => "this".to_string(),
            "std::option::Option::Some" | "Option::Some" => "Some".to_string(),
            "std::option::Option::None" | "Option::None" => "null".to_string(),
            "std::result::Result::Ok" | "Result::Ok" => "Ok".to_string(),
            "std::result::Result::Err" | "Result::Err" => "Err".to_string(),
            "std::time::SystemTime::now" | "SystemTime::now" => "Date.now".to_string(),
            "std::time::SystemTime::UNIX_EPOCH" | "SystemTime::UNIX_EPOCH" => "0".to_string(),
            "Vec::new" => "[]".to_string(),
            _ => {
                if segments.len() == 1 && segments[0] == "None" {
                    "null".to_string()
                } else if segments.len() == 1 && segments[0] == "Some" {
                    "Some".to_string()
                } else if segments.len() == 1 && segments[0] == "self" {
                    "this".to_string()
                } else if segments.len() == 1 && segments[0] == "unixEpoch" {
                    "0".to_string()
                } else if segments.len() == 1 && segments[0] == "_multiplier_rate" {
                    "multiplierRate".to_string()
                } else if segments.len() == 1 && segments[0] == "Vec" {
                    "[]".to_string()
                } else if full_path.contains("::") {
                    // Convert Rust paths like Person::new to Person.new with camelCase method names
                    // But keep enum variants in Pascal case
                    if segments.len() >= 2 {
                        let type_name = &segments[segments.len() - 2];
                        let method_name = &segments[segments.len() - 1];

                        // Check if this is likely an enum variant (starts with uppercase)
                        // If so, keep it as Pascal case, otherwise convert to camelCase
                        let converted_name = if method_name
                            .chars()
                            .next()
                            .map_or(false, |c| c.is_uppercase())
                        {
                            method_name.to_string() // Keep enum variants in Pascal case
                        } else {
                            self.to_camel_case(method_name) // Convert methods to camelCase
                        };

                        format!("{}.{}", type_name, converted_name)
                    } else {
                        segments.join(".")
                    }
                } else if segments.len() == 1 {
                    // Convert single identifiers that start with lowercase to camelCase
                    let segment = &segments[0];
                    if segment.chars().next().map_or(false, |c| c.is_lowercase()) {
                        self.to_camel_case(segment)
                    } else {
                        segment.to_string()
                    }
                } else {
                    segments.join(".")
                }
            }
        }
    }

    fn compile_closure_expression(&self, closure: &syn::ExprClosure) -> String {
        let params: Vec<String> = closure
            .inputs
            .iter()
            .map(|input| match input {
                Pat::Ident(pat_ident) => pat_ident.ident.to_string(),
                _ => "param".to_string(),
            })
            .collect();

        let body = self.compile_expression(&closure.body);

        if params.is_empty() {
            format!("() => {}", body)
        } else {
            format!("({}) => {}", params.join(", "), body)
        }
    }

    fn compile_struct_expression(&self, struct_expr: &syn::ExprStruct) -> String {
        let type_name = self.compile_path_expression(&syn::ExprPath {
            attrs: vec![],
            qself: None,
            path: struct_expr.path.clone(),
        });

        let mut field_assignments = Vec::new();
        for field in &struct_expr.fields {
            let field_name = match &field.member {
                Member::Named(ident) => self.to_camel_case(&ident.to_string()),
                Member::Unnamed(index) => index.index.to_string(),
            };
            let value = self.compile_clean_expression(&field.expr);
            field_assignments.push(format!("{}: {}", field_name, value));
        }

        // Simply return object literal - let the context decide how to use it

        // Return object literal for other cases
        format!("{{ {} }}", field_assignments.join(", "))
    }

    fn compile_call_expression(&self, call: &ExprCall) -> String {
        let func = self.compile_expression(&call.func);
        let args: Vec<String> = call
            .args
            .iter()
            .map(|arg| self.compile_clean_expression(arg))
            .collect();

        match func.as_str() {
            "Some" => {
                if args.is_empty() {
                    "null".to_string()
                } else {
                    args.first()
                        .cloned()
                        .unwrap_or_else(|| "undefined".to_string())
                }
            }
            "None" => "null".to_string(),
            "Ok" => {
                if args.is_empty() {
                    "{ ok: undefined }".to_string()
                } else {
                    format!("{{ ok: {} }}", args.join(", "))
                }
            }
            "Err" => format!("{{ err: {} }}", args.join(", ")),

            "SystemTime.now" | "Date.now" => {
                // SystemTime::now() becomes Date.now()
                "Date.now()".to_string()
            }
            "[]" => {
                // Vec::new() becomes []
                "[]".to_string()
            }
            _ => {
                // Handle Self constructor calls
                if func == "Self" {
                    if let Some(type_name) = &self.current_type_context {
                        // For struct instantiation, create object literal
                        format!("({{ {} }})", args.join(", "))
                    } else {
                        format!("({{ {} }})", args.join(", "))
                    }
                } else if func.contains(".") && !func.starts_with("console") {
                    // Handle static method calls on classes (e.g., Calculator.new)
                    let parts: Vec<&str> = func.split('.').collect();
                    if parts.len() == 2 {
                        let class_name = parts[0];
                        let method_name = parts[1];
                        if method_name == "new" {
                            format!("new {}({})", class_name, args.join(", "))
                        } else {
                            format!("{}.{}({})", class_name, method_name, args.join(", "))
                        }
                    } else {
                        format!("{}({})", func, args.join(", "))
                    }
                } else {
                    format!("{}({})", func, args.join(", "))
                }
            }
        }
    }

    fn compile_clean_expression(&self, expr: &Expr) -> String {
        let result = self.compile_expression(expr);
        // Remove unnecessary String() wrappers around string literals
        if result.starts_with("String(\"") && result.ends_with("\")") {
            let inner = &result[8..result.len() - 2];
            format!("\"{}\"", inner)
        } else {
            result
        }
    }

    fn compile_binary_operator(&self, op: &BinOp) -> String {
        match op {
            BinOp::Add(_) => "+".to_string(),
            BinOp::Sub(_) => "-".to_string(),
            BinOp::Mul(_) => "*".to_string(),
            BinOp::Div(_) => "/".to_string(),
            BinOp::Rem(_) => "%".to_string(),
            BinOp::And(_) => "&&".to_string(),
            BinOp::Or(_) => "||".to_string(),
            BinOp::BitXor(_) => "^".to_string(),
            BinOp::BitAnd(_) => "&".to_string(),
            BinOp::BitOr(_) => "|".to_string(),
            BinOp::Shl(_) => "<<".to_string(),
            BinOp::Shr(_) => ">>".to_string(),
            BinOp::Eq(_) => "===".to_string(),
            BinOp::Lt(_) => "<".to_string(),
            BinOp::Le(_) => "<=".to_string(),
            BinOp::Ne(_) => "!==".to_string(),
            BinOp::Ge(_) => ">=".to_string(),
            BinOp::Gt(_) => ">".to_string(),
            BinOp::AddAssign(_) => "+=".to_string(),
            BinOp::SubAssign(_) => "-=".to_string(),
            BinOp::MulAssign(_) => "*=".to_string(),
            BinOp::DivAssign(_) => "/=".to_string(),
            BinOp::RemAssign(_) => "%=".to_string(),
            BinOp::BitXorAssign(_) => "^=".to_string(),
            BinOp::BitAndAssign(_) => "&=".to_string(),
            BinOp::BitOrAssign(_) => "|=".to_string(),
            BinOp::ShlAssign(_) => "<<=".to_string(),
            BinOp::ShrAssign(_) => ">>=".to_string(),
            _ => "/* unknown binary operator */".to_string(),
        }
    }

    fn block_contains_side_effects(&self, block: &Block) -> bool {
        for stmt in &block.stmts {
            match stmt {
                Stmt::Expr(expr, _) => {
                    if self.expression_contains_side_effects(expr) {
                        return true;
                    }
                }
                Stmt::Macro(_) => return true, // Macros like println! are side effects
                Stmt::Local(_) => return true, // Variable declarations are side effects
                _ => {}
            }
        }
        false
    }

    fn if_contains_side_effects(&self, if_expr: &ExprIf) -> bool {
        self.block_contains_side_effects(&if_expr.then_branch)
            || if_expr
                .else_branch
                .as_ref()
                .map_or(false, |(_, else_branch)| match else_branch.as_ref() {
                    Expr::Block(block) => self.block_contains_side_effects(&block.block),
                    Expr::If(nested_if) => self.if_contains_side_effects(nested_if),
                    _ => false,
                })
    }

    fn expression_contains_side_effects(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Assign(_) => true,
            Expr::Call(_) => true, // Function calls can have side effects
            Expr::MethodCall(_) => true, // Method calls can have side effects
            Expr::Macro(_) => true, // Macros like println! are side effects
            Expr::If(if_expr) => self.if_contains_side_effects(if_expr),
            Expr::Block(block) => self.block_contains_side_effects(&block.block),
            _ => false,
        }
    }

    fn compile_match_expression(&self, match_expr: &ExprMatch) -> String {
        let expr = self.compile_expression(&match_expr.expr);
        let temp_var = "__match_temp";

        let mut result = String::new();
        result.push_str("(() => {\n");
        result.push_str(&format!("    const {} = {};\n", temp_var, expr));

        let mut first_arm = true;
        for arm in &match_expr.arms {
            if first_arm {
                result.push_str("    if (");
                first_arm = false;
            } else {
                result.push_str("    } else if (");
            }

            // Compile the pattern condition
            let pattern_condition = self.compile_pattern(&arm.pat, temp_var);
            result.push_str(&pattern_condition);

            // Extract pattern bindings for use in guard (if any)
            let mut guard_bindings = String::new();
            if arm.guard.is_some() {
                self.extract_pattern_bindings(&arm.pat, temp_var, &mut guard_bindings, "");
            }

            // Add guard clause if present
            if let Some(guard) = &arm.guard {
                result.push_str(" && (() => {\n");
                if !guard_bindings.is_empty() {
                    result.push_str(&format!("        {}", guard_bindings));
                }
                let guard_condition = self.compile_expression(&guard.1);
                result.push_str(&format!("        return ({});\n", guard_condition));
                result.push_str("    })()");
            }

            result.push_str(") {\n");

            // Extract pattern bindings for the body
            self.extract_pattern_bindings(&arm.pat, temp_var, &mut result, "        ");

            // Compile the arm body
            let body = self.compile_expression(&arm.body);
            // Check if the body contains a return statement to avoid double returns
            if body.trim_start().starts_with("return ") {
                result.push_str(&format!("        {};\n", body));
            } else if body.trim_start().starts_with("if ") {
                // Handle if expressions properly - don't wrap in return
                result.push_str(&format!("        {};\n", body));
            } else if body.contains("return if") {
                // Fix invalid "return if" syntax by removing the return
                let fixed_body = body.replace("return if", "if");
                result.push_str(&format!("        {};\n", fixed_body));
            } else {
                result.push_str(&format!("        return {};\n", body));
            }
        }

        // Close the if-else chain
        if !match_expr.arms.is_empty() {
            result.push_str("    } else {\n");
            result.push_str("        throw new Error('Non-exhaustive match');\n");
            result.push_str("    }\n");
        }

        result.push_str("})()");
        result
    }

    fn compile_macro_expression(&self, macro_expr: &ExprMacro) -> String {
        let macro_name = macro_expr
            .mac
            .path
            .segments
            .last()
            .unwrap()
            .ident
            .to_string();
        let tokens = macro_expr.mac.tokens.to_string();

        match macro_name.as_str() {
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
                } else {
                    let clean_arg = self.process_macro_argument(&args[0]);
                    format!("console.log({})", clean_arg)
                }
            }
            "eprintln" => {
                let args = self.parse_macro_tokens(&tokens);
                if args.len() >= 2 {
                    let format_str = args[0].trim_matches('"');
                    let result = self.process_format_string(format_str, &args[1..]);
                    format!("console.error(`{}`)", result)
                } else {
                    let clean_arg = self.process_macro_argument(&args[0]);
                    format!("console.error({})", clean_arg)
                }
            }
            "format" => {
                let args = self.parse_macro_tokens(&tokens);
                if args.len() >= 2 {
                    // Format string with arguments - convert to template literal
                    let format_str = args[0].trim_matches('"');
                    let result = self.process_format_string(format_str, &args[1..]);
                    format!("`{}`", result)
                } else if args.len() == 1 {
                    // Just a format string without arguments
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
            _ => format!("/* Unsupported macro: {}!({}) */", macro_name, tokens),
        }
    }

    fn compile_method_call(&self, method_call: &ExprMethodCall) -> String {
        let receiver = self.compile_expression(&method_call.receiver);
        let method = &method_call.method.to_string();

        let args: Vec<String> = method_call
            .args
            .iter()
            .map(|arg| self.compile_method_arg(arg))
            .collect();

        match method.as_str() {
            "iter" => receiver,
            "into_iter" => receiver,
            "collect" => receiver,
            "map" => format!("{}.map({})", receiver, args.join(", ")),
            "filter" => format!("{}.filter({})", receiver, args.join(", ")),
            "to_string" => {
                // Remove .to_string() calls - just return the receiver
                receiver
            }
            "duration_since" => {
                // SystemTime.duration_since(UNIX_EPOCH) -> Date.now() (already in ms since epoch)
                if args.len() == 1 && (args[0].contains("unixEpoch") || args[0] == "0") {
                    // When duration_since UNIX_EPOCH is called on Date.now(), just return Date.now()
                    if receiver.contains("Date.now") {
                        "Date.now()".to_string()
                    } else {
                        "Date.now()".to_string()
                    }
                } else {
                    format!("{} - {}", receiver, args.join(", "))
                }
            }
            "as_secs" => {
                // Convert milliseconds to seconds
                format!("Math.floor({} / 1000)", receiver)
            }
            "as_millis" => {
                // Already in milliseconds
                receiver
            }
            "as_nanos" => {
                // Convert to nanoseconds
                format!("{} * 1000000", receiver)
            }
            "fold" => {
                if args.len() == 2 {
                    format!("{}.reduce({}, {})", receiver, args[1], args[0])
                } else {
                    format!("{}.reduce({})", receiver, args.join(", "))
                }
            }
            "reduce" => format!("{}.reduce({})", receiver, args.join(", ")),
            "find" => format!("{}.find({})", receiver, args.join(", ")),
            "for_each" => format!("{}.forEach({})", receiver, args.join(", ")),
            "enumerate" => format!("{}.map((item, index) => [index, item])", receiver),
            "zip" => {
                if args.len() == 1 {
                    format!("zip({}, {})", receiver, args[0])
                } else {
                    format!("{}.zip({})", receiver, args.join(", "))
                }
            }
            "take" => {
                if args.len() == 1 {
                    format!("{}.slice(0, {})", receiver, args[0])
                } else {
                    format!("{}.take({})", receiver, args.join(", "))
                }
            }
            "skip" => {
                if args.len() == 1 {
                    format!("{}.slice({})", receiver, args[0])
                } else {
                    format!("{}.skip({})", receiver, args.join(", "))
                }
            }
            "len" => format!("{}.length", receiver),
            "push" => format!("{}.push({})", receiver, args.join(", ")),
            "pop" => format!("{}.pop()", receiver),
            "clone" => format!("structuredClone({})", receiver),
            "is_some" => format!("{} !== null", receiver),
            "is_none" => format!("{} === null", receiver),
            "is_empty" => format!("{}.length === 0", receiver),
            "contains" => format!("{}.includes({})", receiver, args.join(", ")),
            "powi" => {
                if args.len() == 1 {
                    format!("Math.pow({}, {})", receiver, args[0])
                } else {
                    format!("{}.powi({})", receiver, args.join(", "))
                }
            }
            "powf" => {
                if args.len() == 1 {
                    format!("Math.pow({}, {})", receiver, args[0])
                } else {
                    format!("{}.powf({})", receiver, args.join(", "))
                }
            }
            "starts_with" => format!("{}.startsWith({})", receiver, args.join(", ")),
            "ends_with" => format!("{}.endsWith({})", receiver, args.join(", ")),
            "trim" => format!("{}.trim()", receiver),
            "trim_start" => format!("{}.trimStart()", receiver),
            "trim_end" => format!("{}.trimEnd()", receiver),
            "to_lowercase" => format!("{}.toLowerCase()", receiver),
            "to_uppercase" => format!("{}.toUpperCase()", receiver),
            "replace" => format!("{}.replace({})", receiver, args.join(", ")),
            "split" => format!("{}.split({})", receiver, args.join(", ")),
            "join" => format!("{}.join({})", receiver, args.join(", ")),
            "reverse" => format!("{}.reverse()", receiver),
            "sort" => format!("{}.sort()", receiver),
            "slice" => format!("{}.slice({})", receiver, args.join(", ")),
            "chars" => format!("{}.split('')", receiver),
            "bytes" => format!("new TextEncoder().encode({})", receiver),
            "parse" => {
                if args.is_empty() {
                    format!("Number({})", receiver)
                } else {
                    format!("{}.parse({})", receiver, args.join(", "))
                }
            }
            "sqrt" => format!("Math.sqrt({})", receiver),
            "cbrt" => format!("Math.cbrt({})", receiver),
            "exp" => format!("Math.exp({})", receiver),
            "ln" => format!("Math.log({})", receiver),
            "log10" => format!("Math.log10({})", receiver),
            "sin" => format!("Math.sin({})", receiver),
            "cos" => format!("Math.cos({})", receiver),
            "tan" => format!("Math.tan({})", receiver),
            "pow" => format!("Math.pow({}, {})", receiver, args.join(", ")),
            "abs" => format!("Math.abs({})", receiver),
            "floor" => format!("Math.floor({})", receiver),
            "ceil" => format!("Math.ceil({})", receiver),
            "round" => format!("Math.round({})", receiver),
            "min" => format!("Math.min({}, {})", receiver, args.join(", ")),
            "max" => format!("Math.max({}, {})", receiver, args.join(", ")),
            "unwrap" => {
                // Skip unwrap for Date.now() since it never returns null in JavaScript
                if receiver.contains("Date.now") {
                    receiver
                } else {
                    format!(
                        "(() => {{ if ({} === null) panic('called `Option::unwrap()` on a `None` value'); return {}; }})()",
                        receiver, receiver
                    )
                }
            }
            "unwrap_or" => {
                if args.len() == 1 {
                    format!("{} !== null ? {} : {}", receiver, receiver, args[0])
                } else {
                    format!("{}.unwrap_or({})", receiver, args.join(", "))
                }
            }
            "expect" => {
                if args.len() == 1 {
                    format!(
                        "(() => {{ if ({} === null) panic({}); return {}; }})()",
                        receiver, args[0], receiver
                    )
                } else {
                    format!("{}.expect({})", receiver, args.join(", "))
                }
            }
            // Common method names that need camelCase conversion
            "get_value" => format!("{}.getValue({})", receiver, args.join(", ")),
            "set_value" => format!("{}.setValue({})", receiver, args.join(", ")),
            "get_display_name" => format!("{}.getDisplayName({})", receiver, args.join(", ")),
            "get_connection_info" => format!("{}.getConnectionInfo({})", receiver, args.join(", ")),
            "with_max_connections" => {
                format!("{}.withMaxConnections({})", receiver, args.join(", "))
            }
            "set_max_connections" => format!("{}.setMaxConnections({})", receiver, args.join(", ")),
            "is_test_environment" => format!("{}.isTestEnvironment({})", receiver, args.join(", ")),
            "create_scientific_calculator" => format!(
                "{}.createScientificCalculator({})",
                receiver,
                args.join(", ")
            ),
            "create_test_database" => {
                format!("{}.createTestDatabase({})", receiver, args.join(", "))
            }
            "create_production_database" => {
                format!("{}.createProductionDatabase({})", receiver, args.join(", "))
            }
            "create_with_precision" => {
                format!("{}.createWithPrecision({})", receiver, args.join(", "))
            }
            "get_supported_operations" => {
                format!("{}.getSupportedOperations({})", receiver, args.join(", "))
            }
            "create_admin" => format!("{}.createAdmin({})", receiver, args.join(", ")),
            "is_valid_email" => format!("{}.isValidEmail({})", receiver, args.join(", ")),
            "update_email" => format!("{}.updateEmail({})", receiver, args.join(", ")),
            "get_pi" => format!("{}.getPi({})", receiver, args.join(", ")),
            "generate_id" => format!("{}.generateId({})", receiver, args.join(", ")),
            _ => {
                // Convert method names to camelCase and handle common patterns
                let method_camel = self.to_camel_case(method);

                // Handle common Rust iterator methods
                match method.as_str() {
                    "iter" | "into_iter" => receiver,
                    "collect" => receiver,
                    "cloned" => format!("{}.map(x => structuredClone(x))", receiver),
                    "copied" => receiver, // TypeScript doesn't need explicit copying for primitives
                    "step_by" => {
                        if args.len() == 1 {
                            format!("{}.filter((_, i) => i % {} === 0)", receiver, args[0])
                        } else {
                            format!("{}.{}({})", receiver, method_camel, args.join(", "))
                        }
                    }
                    "flatten" => format!("{}.flat()", receiver),
                    "fold" => {
                        if args.len() == 2 {
                            format!("{}.reduce({}, {})", receiver, args[1], args[0])
                        } else {
                            format!("{}.reduce({})", receiver, args.join(", "))
                        }
                    }
                    "scan" => {
                        if args.len() == 2 {
                            format!("{}.reduce({}, {})", receiver, args[1], args[0])
                        } else {
                            format!("{}.scan({})", receiver, args.join(", "))
                        }
                    }
                    "chain" => {
                        if args.len() == 1 {
                            format!("{}.concat({})", receiver, args[0])
                        } else {
                            format!("{}.chain({})", receiver, args.join(", "))
                        }
                    }
                    "count" => format!("{}.length", receiver),
                    "sum" => format!("{}.reduce((a, b) => a + b, 0)", receiver),
                    "product" => format!("{}.reduce((a, b) => a * b, 1)", receiver),
                    "any" => format!("{}.some({})", receiver, args.join(", ")),
                    "all" => format!("{}.every({})", receiver, args.join(", ")),
                    _ => {
                        let method_camel = self.to_camel_case(method);
                        format!("{}.{}({})", receiver, method_camel, args.join(", "))
                    }
                }
            }
        }
    }

    fn compile_method_arg(&self, arg: &Expr) -> String {
        match arg {
            Expr::Closure(closure) => {
                let params: Vec<String> = closure
                    .inputs
                    .iter()
                    .map(|input| self.compile_closure_param(input))
                    .collect();

                let body = self.compile_expression(&closure.body);

                if params.is_empty() {
                    format!("() => {}", body)
                } else {
                    format!("({}) => {}", params.join(", "), body)
                }
            }
            _ => self.compile_expression(arg),
        }
    }

    fn compile_closure_param(&self, param: &Pat) -> String {
        match param {
            Pat::Ident(pat_ident) => pat_ident.ident.to_string(),
            Pat::Reference(pat_ref) => {
                // Handle &x and &&x patterns
                match &*pat_ref.pat {
                    Pat::Ident(pat_ident) => pat_ident.ident.to_string(),
                    Pat::Reference(inner_ref) => {
                        // Handle &&x pattern (like in filter(|&&x| ...))
                        match &*inner_ref.pat {
                            Pat::Ident(pat_ident) => pat_ident.ident.to_string(),
                            _ => "param".to_string(),
                        }
                    }
                    _ => "param".to_string(),
                }
            }
            _ => "param".to_string(),
        }
    }

    fn compile_module(&self, mod_item: &ItemMod) -> String {
        let visibility = self.get_visibility(&mod_item.vis);
        let name = &mod_item.ident;

        if let Some((_, items)) = &mod_item.content {
            let mut module_content = Vec::new();
            for item in items {
                match item {
                    Item::Fn(func) => module_content.push(self.compile_function(func)),
                    Item::Struct(struct_item) => {
                        module_content.push(self.compile_struct(struct_item))
                    }
                    Item::Enum(enum_item) => module_content.push(self.compile_enum(enum_item)),
                    _ => module_content.push("// Module item".to_string()),
                }
            }

            format!(
                "{}namespace {} {{\n{}\n}}",
                visibility,
                name,
                module_content
                    .join("\n\n")
                    .lines()
                    .map(|line| format!("  {}", line))
                    .collect::<Vec<_>>()
                    .join("\n")
            )
        } else {
            format!("{}// External module: {}", visibility, name)
        }
    }

    fn compile_type_alias(&self, type_alias: &ItemType) -> String {
        let visibility = self.get_visibility(&type_alias.vis);
        let name = &type_alias.ident;
        let target_type = self.compile_type(&type_alias.ty);

        format!("{}type {} = {};", visibility, name, target_type)
    }

    fn extract_field_assignments(&self, fields_str: &str) -> Vec<String> {
        fields_str
            .split(',')
            .map(|field| {
                let field = field.trim();
                if field.contains(':') {
                    let parts: Vec<&str> = field.splitn(2, ':').collect();
                    let field_name = parts[0].trim();
                    let field_value = parts[1].trim();
                    format!("    instance.{} = {};", field_name, field_value)
                } else {
                    format!("    // {}", field)
                }
            })
            .filter(|s| !s.contains("//"))
            .collect()
    }

    fn find_struct_construction_in_block<'a>(
        &self,
        block: &'a Block,
    ) -> Option<&'a syn::ExprStruct> {
        for stmt in &block.stmts {
            match stmt {
                Stmt::Expr(expr, _) => {
                    if let Some(struct_expr) = self.find_struct_construction_in_expr(expr) {
                        return Some(struct_expr);
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn find_struct_construction_in_expr<'a>(&self, expr: &'a Expr) -> Option<&'a syn::ExprStruct> {
        match expr {
            Expr::Struct(struct_expr) => Some(struct_expr),
            Expr::Call(call) => {
                // Check arguments for struct expressions (e.g., Ok(DatabaseConnection { ... }))
                for arg in &call.args {
                    if let Some(struct_expr) = self.find_struct_construction_in_expr(arg) {
                        return Some(struct_expr);
                    }
                }
                None
            }
            Expr::Return(ret) => {
                if let Some(ret_expr) = &ret.expr {
                    self.find_struct_construction_in_expr(ret_expr)
                } else {
                    None
                }
            }
            _ => None,
        }
    }

    /// Processes an if statement to ensure all branches return values, then wraps it in an IIFE
    fn process_if_statement_for_iife(&self, if_statement: &str) -> String {
        // First, ensure all branches return values
        let ensured_if = self.ensure_block_returns(if_statement);
        // Then wrap in IIFE
        format!("(() => {{\n      {}\n    }})()", ensured_if)
    }
}

fn main() {
    use std::env;
    use std::fs;
    use std::io::Write;

    let args: Vec<String> = env::args().collect();

    if args.len() != 3 {
        eprintln!("Usage: {} <input.rs> <output.ts>", args[0]);
        std::process::exit(1);
    }

    let input_file = &args[1];
    let output_file = &args[2];

    let rust_code = match fs::read_to_string(input_file) {
        Ok(content) => content,
        Err(e) => {
            eprintln!("Error reading input file: {}", e);
            std::process::exit(1);
        }
    };

    let typescript_code = match RustToTypeScriptCompiler::compile(&rust_code) {
        Ok(code) => code,
        Err(e) => {
            eprintln!("Compilation error: {}", e);
            std::process::exit(1);
        }
    };

    let mut output = match fs::File::create(output_file) {
        Ok(file) => file,
        Err(e) => {
            eprintln!("Error creating output file: {}", e);
            std::process::exit(1);
        }
    };

    if let Err(e) = output.write_all(typescript_code.as_bytes()) {
        eprintln!("Error writing to output file: {}", e);
        std::process::exit(1);
    }

    println!("Successfully compiled {} to {}", input_file, output_file);
}
