use bon::Builder;
use syn::ExprBlock;

use crate::compilers::{CompilerContext, compile_statement::StatementCompiler};

#[derive(Builder)]
pub struct ExprBlockCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> ExprBlockCompiler<'a> {
    pub fn compile(
        &self,
        _expr_block: &ExprBlock,
        _statement_compiler: &'a StatementCompiler,
    ) -> String {
        todo!("ExprBlockCompiler needs to be implemented")
    }
}
