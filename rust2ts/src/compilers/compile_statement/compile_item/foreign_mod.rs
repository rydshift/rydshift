use crate::compilers::CompilerContext;
use bon::Builder;
use syn::ItemForeignMod;

#[derive(Builder)]
pub struct ForeignModCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> ForeignModCompiler<'a> {
    pub fn compile(&self, _foreign_mod_item: &ItemForeignMod) -> String {
        todo!("ForeignModCompiler needs implementation")
    }
}
