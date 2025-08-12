use bon::Builder;
use syn::ItemTraitAlias;

use crate::compilers::CompilerContext;

#[derive(Builder)]
pub struct TraitAliasCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> TraitAliasCompiler<'a> {
    pub fn compile(&self, _item_trait_alias: &ItemTraitAlias) -> String {
        todo!("TraitAliasCompiler needs to be implemented")
    }
}
