use bon::Builder;
use syn::ItemType;

use crate::compilers::CompilerContext;

#[derive(Builder)]
pub struct ItemTypeCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> ItemTypeCompiler<'a> {
    pub fn compile(&self, _item_type: &ItemType) -> String {
        todo!("TypeCompiler needs to be implemented")
    }
}
