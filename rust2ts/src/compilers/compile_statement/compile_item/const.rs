use crate::{
    compilers::{
        CompilerContext,
        compile_statement::{ExpressionCompiler, StatementCompiler},
        compile_type::TypeCompiler,
    },
    utils::get_visibility,
};
use bon::Builder;
use syn::ItemConst;

#[derive(Builder)]
pub struct ConstCompiler<'a> {
    context: &'a CompilerContext,
    type_compiler: &'a TypeCompiler<'a>,
    expression_compiler: &'a ExpressionCompiler<'a>,
}

impl<'a> ConstCompiler<'a> {
    pub fn compile(
        &self,
        const_item: &ItemConst,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let visibility = get_visibility(&const_item.vis);
        let name = &const_item.ident;
        let const_type = self.type_compiler.compile(&const_item.ty);
        let value = self
            .expression_compiler
            .compile(&const_item.expr, statement_compiler);

        format!("{}const {}: {} = {};", visibility, name, const_type, value)
    }
}
