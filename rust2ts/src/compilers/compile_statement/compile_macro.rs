use crate::compilers::CompilerContext;
use bon::Builder;
use syn::StmtMacro;

#[derive(Builder)]
pub struct MacroCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> MacroCompiler<'a> {
    pub fn compile(&self, _macro_item: &StmtMacro) -> String {
        todo!("MacroCompiler needs implementation")
    }
}
