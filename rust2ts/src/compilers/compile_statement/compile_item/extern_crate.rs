use crate::compilers::CompilerContext;
use bon::Builder;
use syn::ItemExternCrate;

#[derive(Builder)]
pub struct ExternCrateCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> ExternCrateCompiler<'a> {
    pub fn compile(&self, _extern_crate_item: &ItemExternCrate) -> String {
        todo!("ExternCrateCompiler needs implementation")
    }
}
