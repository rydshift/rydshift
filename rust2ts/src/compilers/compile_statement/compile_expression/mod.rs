mod expr_block;
mod expr_path;

pub use crate::compilers::compile_statement::compile_expression::{
    expr_block::ExprBlockCompiler, expr_path::ExprPathCompiler,
};
use crate::compilers::{
    compile_block::{self, BlockCompiler},
    compile_statement::StatementCompiler,
    context::{CompilerContext, CompilerUtils},
};
use bon::Builder;
use syn::{
    BinOp, Expr, ExprArray, ExprAssign, ExprAsync, ExprAwait, ExprBinary, ExprBlock, ExprBreak,
    ExprCall, ExprClosure, ExprField, ExprForLoop, ExprIf, ExprIndex, ExprLoop, ExprMacro,
    ExprMatch, ExprMethodCall, ExprParen, ExprRange, ExprReference, ExprReturn, ExprStruct,
    ExprTuple, ExprUnary, ExprWhile, Lit, Member, UnOp,
};

#[derive(Builder)]
/// Compiler for expressions with its own state
pub struct ExpressionCompiler<'a> {
    context: &'a CompilerContext,

    pub expr_block_compiler: ExprBlockCompiler<'a>,
    pub expr_path_compiler: ExprPathCompiler<'a>,
}

impl<'a> ExpressionCompiler<'a> {
    pub fn compile(&self, expr: &Expr, statement_compiler: &'a StatementCompiler) -> String {
        match expr {
            Expr::Lit(lit) => self.compile_literal(&lit.lit),
            Expr::Path(path) => self.expr_path_compiler.compile(path),
            Expr::Call(call) => self.compile_call_expression(call, statement_compiler),
            Expr::Binary(binary) => self.compile_binary_expression(binary, statement_compiler),
            Expr::Unary(unary) => self.compile_unary_expression(unary, statement_compiler),
            Expr::Return(ret) => self.compile_return_expression(ret, statement_compiler),
            Expr::If(if_expr) => self.compile_if_expression(if_expr, statement_compiler),
            Expr::Match(match_expr) => self.compile_match_expression(match_expr),
            Expr::MethodCall(method_call) => {
                self.compile_method_call(method_call, statement_compiler)
            }
            Expr::Field(field) => self.compile_field_expression(field, statement_compiler),
            Expr::Index(index) => self.compile_index_expression(index, statement_compiler),
            Expr::Array(array) => self.compile_array_expression(array, statement_compiler),
            Expr::Tuple(tuple) => self.compile_tuple_expression(tuple, statement_compiler),
            Expr::Block(block) => self.compile_block_expression(block, statement_compiler),
            Expr::Assign(assign) => self.compile_assign_expression(assign, statement_compiler),
            Expr::Closure(closure) => self.compile_closure_expression(closure, statement_compiler),
            Expr::Struct(struct_expr) => {
                self.compile_struct_expression(struct_expr, statement_compiler)
            }
            Expr::Paren(paren) => self.compile_paren_expression(paren, statement_compiler),
            Expr::Group(group) => self.compile(&group.expr, statement_compiler),
            Expr::Range(range) => self.compile_range_expression(range),
            Expr::Reference(reference) => {
                self.compile_reference_expression(reference, statement_compiler)
            }
            Expr::Break(break_expr) => self.compile_break_expression(break_expr),
            Expr::Continue(_) => "continue".to_string(),
            Expr::Loop(loop_expr) => self.compile_loop_expression(loop_expr),
            Expr::While(while_expr) => self.compile_while_expression(while_expr),
            Expr::ForLoop(for_loop) => self.compile_for_loop_expression(for_loop),
            Expr::Await(await_expr) => {
                self.compile_await_expression(await_expr, statement_compiler)
            }
            Expr::Async(async_expr) => self.compile_async_expression(async_expr),
            Expr::Macro(macro_expr) => self.compile_macro_expression(macro_expr),
            _ => "/* unsupported expression */".to_string(),
        }
    }

    fn compile_literal(&self, lit: &Lit) -> String {
        match lit {
            Lit::Str(lit_str) => format!("`{}`", lit_str.value()),
            Lit::ByteStr(_) => "/* byte string */".to_string(),
            Lit::Byte(lit_byte) => lit_byte.value().to_string(),
            Lit::Char(lit_char) => format!("'{}'", lit_char.value()),
            Lit::Int(lit_int) => lit_int.to_string(),
            Lit::Float(lit_float) => lit_float.to_string(),
            Lit::Bool(lit_bool) => lit_bool.value.to_string(),
            Lit::Verbatim(verbatim) => verbatim.to_string(),
            _ => "/* unsupported literal */".to_string(),
        }
    }

    fn compile_call_expression(
        &self,
        call: &ExprCall,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let func = self.compile(&call.func, statement_compiler);
        let args: Vec<String> = call
            .args
            .iter()
            .map(|arg| self.compile(arg, statement_compiler))
            .collect();

        // Handle special function calls
        match func.as_str() {
            "Some" => {
                if args.is_empty() {
                    "null".to_string()
                } else {
                    args[0].clone()
                }
            }
            "None" => "null".to_string(),
            "Ok" => {
                if args.is_empty() {
                    "{ ok: undefined }".to_string()
                } else {
                    format!("{{ ok: {} }}", args[0])
                }
            }
            "Err" => {
                if args.is_empty() {
                    "{ err: undefined }".to_string()
                } else {
                    format!("{{ err: {} }}", args[0])
                }
            }
            _ => format!("{}({})", func, args.join(", ")),
        }
    }

    fn compile_binary_expression(
        &self,
        binary: &ExprBinary,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let left = self.compile(&binary.left, statement_compiler);
        let right = self.compile(&binary.right, statement_compiler);
        let op = self.compile_binary_operator(&binary.op);
        format!("{} {} {}", left, op, right)
    }

    fn compile_binary_operator(&self, op: &BinOp) -> String {
        match op {
            BinOp::Add(_) => "+",
            BinOp::Sub(_) => "-",
            BinOp::Mul(_) => "*",
            BinOp::Div(_) => "/",
            BinOp::Rem(_) => "%",
            BinOp::And(_) => "&&",
            BinOp::Or(_) => "||",
            BinOp::BitXor(_) => "^",
            BinOp::BitAnd(_) => "&",
            BinOp::BitOr(_) => "|",
            BinOp::Shl(_) => "<<",
            BinOp::Shr(_) => ">>",
            BinOp::Eq(_) => "===",
            BinOp::Lt(_) => "<",
            BinOp::Le(_) => "<=",
            BinOp::Ne(_) => "!==",
            BinOp::Ge(_) => ">=",
            BinOp::Gt(_) => ">",
            BinOp::AddAssign(_) => "+=",
            BinOp::SubAssign(_) => "-=",
            BinOp::MulAssign(_) => "*=",
            BinOp::DivAssign(_) => "/=",
            BinOp::RemAssign(_) => "%=",
            BinOp::BitXorAssign(_) => "^=",
            BinOp::BitAndAssign(_) => "&=",
            BinOp::BitOrAssign(_) => "|=",
            BinOp::ShlAssign(_) => "<<=",
            BinOp::ShrAssign(_) => ">>=",
            _ => "/* unsupported operator */",
        }
        .to_string()
    }

    fn compile_unary_expression(
        &self,
        unary: &ExprUnary,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let operand = self.compile(&unary.expr, statement_compiler);
        let op = match &unary.op {
            UnOp::Not(_) => {
                // Special handling for negated is_empty() calls
                if operand.ends_with(".length === 0") {
                    return operand.replace(".length === 0", ".length !== 0");
                }
                "!"
            }
            UnOp::Neg(_) => "-",
            UnOp::Deref(_) => "", // Dereference not applicable in TypeScript
            _ => "",
        };
        format!("{}{}", op, operand)
    }

    fn compile_return_expression(
        &self,
        ret: &ExprReturn,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        if let Some(ret_expr) = &ret.expr {
            format!("return {}", self.compile(ret_expr, statement_compiler))
        } else {
            "return".to_string()
        }
    }

    fn compile_match_expression(&self, _match_expr: &ExprMatch) -> String {
        // This would delegate to a specialized pattern matching compiler
        "/* match expression - TODO */".to_string()
    }

    fn compile_method_call(
        &self,
        method_call: &ExprMethodCall,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let receiver = self.compile(&method_call.receiver, statement_compiler);
        let method = self.to_camel_case(&method_call.method.to_string());
        let args: Vec<String> = method_call
            .args
            .iter()
            .map(|arg| self.compile(arg, statement_compiler))
            .collect();

        // Handle special methods
        match method_call.method.to_string().as_str() {
            "is_empty" => format!("{}.length === 0", receiver),
            "len" => format!("{}.length", receiver),
            "push" => format!("{}.push({})", receiver, args.join(", ")),
            "pop" => format!("{}.pop()", receiver),
            "contains" => format!("{}.includes({})", receiver, args.join(", ")),
            "to_string" => receiver, // No-op in TypeScript
            "clone" => format!("structuredClone({})", receiver),
            "trim" => format!("{}.trim()", receiver),
            "to_lowercase" => format!("{}.toLowerCase()", receiver),
            "to_uppercase" => format!("{}.toUpperCase()", receiver),
            _ => format!("{}.{}({})", receiver, method, args.join(", ")),
        }
    }

    // Additional helper methods...
    fn compile_field_expression(
        &self,
        field: &ExprField,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let base = self.compile(&field.base, statement_compiler);
        let member = match &field.member {
            Member::Named(ident) => self.to_camel_case(&ident.to_string()),
            Member::Unnamed(index) => index.index.to_string(),
        };
        format!("{}.{}", base, member)
    }

    fn compile_index_expression(
        &self,
        index: &ExprIndex,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let object = self.compile(&index.expr, statement_compiler);
        let index_expr = self.compile(&index.index, statement_compiler);
        format!("{}[{}]", object, index_expr)
    }

    fn compile_array_expression(
        &self,
        array: &ExprArray,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let elements: Vec<String> = array
            .elems
            .iter()
            .map(|elem| self.compile(elem, statement_compiler))
            .collect();
        format!("[{}]", elements.join(", "))
    }

    fn compile_tuple_expression(
        &self,
        tuple: &ExprTuple,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        if tuple.elems.is_empty() {
            "undefined".to_string()
        } else {
            let elements: Vec<String> = tuple
                .elems
                .iter()
                .map(|elem| self.compile(elem, statement_compiler))
                .collect();
            format!("[{}]", elements.join(", "))
        }
    }

    // Implement remaining expression types...
    fn compile_assign_expression(
        &self,
        assign: &ExprAssign,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let left = self.compile(&assign.left, statement_compiler);
        let right = self.compile(&assign.right, statement_compiler);
        format!("{} = {}", left, right)
    }

    fn compile_closure_expression(
        &self,
        closure: &ExprClosure,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let params: Vec<String> = closure
            .inputs
            .iter()
            .map(|_input| {
                todo!("needs proper pattern handling");
            })
            .collect();
        let body = self.compile(&closure.body, statement_compiler);
        format!("({}) => {}", params.join(", "), body)
    }

    fn compile_struct_expression(
        &self,
        struct_expr: &ExprStruct,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        // Handle struct construction differently based on context
        if self.context.in_constructor {
            // In constructor context, generate field assignments
            let mut assignments = Vec::new();
            for field in &struct_expr.fields {
                let field_name = match &field.member {
                    Member::Named(ident) => self.to_camel_case(&ident.to_string()),
                    Member::Unnamed(index) => index.index.to_string(),
                };
                let value = self.compile(&field.expr, statement_compiler);
                assignments.push(format!("this.{} = {};", field_name, value));
            }
            assignments.join("\n")
        } else {
            // Normal context, generate object literal
            let mut field_assignments = Vec::new();
            for field in &struct_expr.fields {
                let field_name = match &field.member {
                    Member::Named(ident) => self.to_camel_case(&ident.to_string()),
                    Member::Unnamed(index) => index.index.to_string(),
                };
                let value = self.compile(&field.expr, statement_compiler);
                field_assignments.push(format!("{}: {}", field_name, value));
            }
            format!("{{ {} }}", field_assignments.join(", "))
        }
    }

    fn compile_paren_expression(
        &self,
        paren: &ExprParen,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        format!("({})", self.compile(&paren.expr, statement_compiler))
    }

    fn compile_range_expression(&self, _range: &ExprRange) -> String {
        // TypeScript doesn't have range syntax, would need to generate array
        todo!("Implement range expression")
    }

    fn compile_reference_expression(
        &self,
        reference: &ExprReference,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        // References don't exist in TypeScript
        self.compile(&reference.expr, statement_compiler)
    }

    fn compile_break_expression(&self, break_expr: &ExprBreak) -> String {
        if let Some(label) = &break_expr.label {
            format!("break {}", label.ident)
        } else {
            "break".to_string()
        }
    }

    fn compile_loop_expression(&self, _loop_expr: &ExprLoop) -> String {
        "/* loop expression - TODO */".to_string()
    }

    fn compile_while_expression(&self, _while_expr: &ExprWhile) -> String {
        "/* while expression - TODO */".to_string()
    }

    fn compile_for_loop_expression(&self, _for_loop: &ExprForLoop) -> String {
        "/* for loop - TODO */".to_string()
    }

    fn compile_await_expression(
        &self,
        await_expr: &ExprAwait,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        format!(
            "await {}",
            self.compile(&await_expr.base, statement_compiler)
        )
    }

    fn compile_async_expression(&self, _async_expr: &ExprAsync) -> String {
        "/* async expression - TODO */".to_string()
    }

    fn compile_macro_expression(&self, _macro_expr: &ExprMacro) -> String {
        "/* macro expression - TODO */".to_string()
    }

    pub fn contains_returns(&self, expr: &Expr) -> bool {
        match expr {
            Expr::Return(_) => true,
            Expr::If(if_expr) => self.if_contains_returns(if_expr),
            Expr::Block(block) => compile_block::block_contains_returns(&block.block, self),
            _ => false,
        }
    }

    pub fn process_if_expression_string(
        &self,
        expr: &str,
        statement_compiler: &'a StatementCompiler,
    ) -> (String, String, String) {
        // Simple string-based processing for if expressions in macro context
        // This handles basic if-else patterns commonly found in println! macros

        // Look for pattern: if CONDITION { THEN } else { ELSE }
        if let Some(if_pos) = expr.find("if ") {
            if let Some(then_start) = expr.find(" { ") {
                if let Some(else_pos) = expr.find(" } else { ") {
                    if let Some(end_pos) = expr.rfind(" }") {
                        let condition = expr[if_pos + 3..then_start].trim();
                        let then_part = expr[then_start + 3..else_pos].trim();
                        let else_part = expr[else_pos + 10..end_pos].trim();

                        // Convert the condition and parts
                        let converted_condition = self.convert_simple_condition(condition);
                        let converted_then = statement_compiler.process_macro_argument(then_part);
                        let converted_else = statement_compiler.process_macro_argument(else_part);

                        return (converted_condition, converted_then, converted_else);
                    }
                }
            }
        }

        // Fallback: return as-is if we can't parse it
        (expr.to_string(), "".to_string(), "".to_string())
    }

    fn convert_simple_condition(&self, condition: &str) -> String {
        // Convert simple conditions like "x > y" to JavaScript
        condition
            .split_whitespace()
            .map(|part| {
                if part.chars().all(|c| c.is_alphanumeric() || c == '_') && part.len() <= 2 {
                    // Single letter or short identifier - preserve
                    part.to_string()
                } else if part.chars().all(|c| c.is_alphanumeric() || c == '_') {
                    // Longer identifier - convert to camelCase
                    self.to_camel_case(part)
                } else {
                    // Operator or other - keep as-is
                    part.to_string()
                }
            })
            .collect::<Vec<_>>()
            .join(" ")
    }

    fn if_contains_returns(&self, if_expr: &ExprIf) -> bool {
        compile_block::block_contains_returns(&if_expr.then_branch, self)
            || if_expr
                .else_branch
                .as_ref()
                .map_or(false, |(_, else_branch)| match else_branch.as_ref() {
                    Expr::Block(block) => compile_block::block_contains_returns(&block.block, self),
                    Expr::If(nested_if) => self.if_contains_returns(nested_if),
                    _ => false,
                })
    }

    pub fn compile_if_expression(
        &self,
        if_expr: &ExprIf,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        // Delegate to specialized if-expression compiler if needed
        let condition = self.compile(&if_expr.cond, statement_compiler);
        let then_branch = statement_compiler.compile_block(&if_expr.then_branch);

        if let Some((_, else_branch)) = &if_expr.else_branch {
            let else_code = self.compile(else_branch, statement_compiler);
            format!(
                "if ({}) {{\n{}\n}} else {{\n{}\n}}",
                condition, then_branch, else_code
            )
        } else {
            format!("if ({}) {{\n{}\n}}", condition, then_branch)
        }
    }

    fn compile_block_expression(
        &self,
        block: &ExprBlock,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        statement_compiler.compile_block(&block.block)
    }
}

impl<'a> CompilerUtils for ExpressionCompiler<'a> {}
