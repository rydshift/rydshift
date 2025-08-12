use bon::Builder;
use syn::ItemTrait;

use crate::compilers::CompilerContext;

#[derive(Builder)]
pub struct TraitCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> TraitCompiler<'a> {
    pub fn compile(&self, _item_trait: &ItemTrait) -> String {
        todo!("TraitCompiler needs to be implemented")
    }
}
