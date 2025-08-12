use bon::Builder;
use syn::ItemMod;

use crate::compilers::CompilerContext;

#[derive(Builder)]
pub struct ModuleCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> ModuleCompiler<'a> {
    pub fn compile(&self, _mod_item: &ItemMod) -> String {
        "// TODO: Implement module compilation".to_string()
    }
}
