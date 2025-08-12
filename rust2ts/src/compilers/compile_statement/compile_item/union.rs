use bon::Builder;
use syn::ItemUnion;

use crate::compilers::CompilerContext;

#[derive(Builder)]
pub struct UnionCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> UnionCompiler<'a> {
    pub fn compile(&self, _item_union: &ItemUnion) -> String {
        todo!("UnionCompiler needs to be implemented")
    }
}
