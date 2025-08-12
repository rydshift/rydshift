use crate::compilers::CompilerContext;
use bon::Builder;
use proc_macro2::TokenStream;

#[derive(Builder)]
pub struct VerbatimCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> VerbatimCompiler<'a> {
    pub fn compile(&self, _verbatim: &TokenStream) -> String {
        todo!("VerbatimCompiler needs to be implemented")
    }
}
