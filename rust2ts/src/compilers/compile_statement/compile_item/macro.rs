use bon::Builder;
use syn::ItemMod;

use crate::compilers::CompilerContext;

#[derive(Builder)]
pub struct MacroCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> MacroCompiler<'a> {
    pub fn compile(&self, _mod_item: &ItemMod) -> String {
        todo!("MacroCompiler needs to be implemented")
    }
}
