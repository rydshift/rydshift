use syn::ItemUse;

use crate::compilers::CompilerContext;

pub struct UseCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> UseCompiler<'a> {
    pub fn new(context: &'a CompilerContext) -> Self {
        UseCompiler { context }
    }

    pub fn compile(&self, _use_item: &ItemUse) -> String {
        "// TODO: Implement use compilation".to_string()
    }
}
