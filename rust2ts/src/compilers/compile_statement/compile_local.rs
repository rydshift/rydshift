use bon::Builder;
use syn::Local;

use crate::compilers::CompilerContext;

#[derive(Builder)]
pub struct LocalCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> LocalCompiler<'a> {
    pub fn compile(&self, _local: &Local) -> String {
        todo!("LocalCompiler needs implementation")
    }
}
