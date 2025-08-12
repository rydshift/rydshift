use bon::Builder;
use syn::ItemStatic;

use crate::{
    compilers::{
        CompilerContext,
        compile_statement::{StatementCompiler, compile_expression::ExpressionCompiler},
        compile_type::TypeCompiler,
    },
    utils::get_visibility,
};

#[derive(Builder)]
pub struct StaticCompiler<'a> {
    context: &'a CompilerContext,
    type_compiler: &'a TypeCompiler<'a>,
    expression_compiler: &'a ExpressionCompiler<'a>,
}

impl<'a> StaticCompiler<'a> {
    pub fn compile(
        &self,
        static_item: &ItemStatic,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let visibility = get_visibility(&static_item.vis);
        let name = &static_item.ident;
        let static_type = self.type_compiler.compile(&static_item.ty);
        let value = self
            .expression_compiler
            .compile(&static_item.expr, statement_compiler);
        let mutability = "const"; // Simplify to always use const

        format!(
            "{}{} {}: {} = {};",
            visibility, mutability, name, static_type, value
        )
    }
}
