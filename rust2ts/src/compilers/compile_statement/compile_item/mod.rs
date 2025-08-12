mod r#const;
mod r#enum;
mod r#extern_crate;
mod foreign_mod;
mod function;
mod r#impl;
mod item_mod;
mod item_type;
mod r#macro;
mod r#static;
mod r#struct;
mod r#trait;
mod trait_alias;
mod r#union;
mod r#use;
mod verbatim;

use bon::Builder;
use syn::Item;

pub use crate::compilers::compile_statement::compile_item::{
    r#const::ConstCompiler, r#enum::EnumCompiler, r#extern_crate::ExternCrateCompiler,
    foreign_mod::ForeignModCompiler, r#function::FunctionCompiler, r#impl::ImplCompiler,
    item_mod::ModuleCompiler, item_type::ItemTypeCompiler, r#macro::MacroCompiler,
    r#static::StaticCompiler, r#struct::StructCompiler, r#trait::TraitCompiler,
    trait_alias::TraitAliasCompiler, r#union::UnionCompiler, r#use::UseCompiler,
    verbatim::VerbatimCompiler,
};
use crate::compilers::{CompilerContext, compile_statement::StatementCompiler};

#[derive(Builder)]
pub struct ItemCompiler<'a> {
    context: &'a CompilerContext,
    const_compiler: ConstCompiler<'a>,
    enum_compiler: EnumCompiler<'a>,
    extern_crate_compiler: ExternCrateCompiler<'a>,
    function_compiler: FunctionCompiler<'a>,
    foreign_mod_compiler: ForeignModCompiler<'a>,
    impl_compiler: ImplCompiler<'a>,
    macro_compiler: MacroCompiler<'a>,
    mod_compiler: ModuleCompiler<'a>,
    static_compiler: StaticCompiler<'a>,
    struct_compiler: StructCompiler<'a>,
    trait_compiler: TraitCompiler<'a>,
    trait_alias_compiler: TraitAliasCompiler<'a>,
    pub type_compiler: ItemTypeCompiler<'a>,
    union_compiler: UnionCompiler<'a>,
    use_compiler: UseCompiler<'a>,
    verbatim: VerbatimCompiler<'a>,
}

impl<'a> ItemCompiler<'a> {
    pub fn compile(&self, item: &Item, statement_compiler: &'a StatementCompiler) -> String {
        // Handle items that can appear in blocks
        match item {
            Item::Fn(func) => self.function_compiler.compile(func, statement_compiler),
            Item::Struct(struct_item) => self.struct_compiler.compile(struct_item),
            Item::Enum(enum_item) => self.enum_compiler.compile(enum_item),
            Item::Use(_) => "// use statement".to_string(),
            Item::Const(const_item) => self.const_compiler.compile(const_item, statement_compiler),
            Item::Static(static_item) => self
                .static_compiler
                .compile(static_item, statement_compiler),
            _ => "// Unsupported item in block".to_string(),
        }
    }
}
