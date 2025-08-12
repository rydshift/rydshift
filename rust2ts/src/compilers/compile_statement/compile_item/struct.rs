use bon::Builder;
use convert_case::{Case::Camel, Casing};
use syn::{Fields, ItemImpl, ItemStruct};

use crate::{
    compilers::{
        CompilerContext,
        compile_statement::{StatementCompiler, compile_item::r#impl::ImplCompiler},
        compile_type::TypeCompiler,
    },
    utils::{get_visibility, is_option_type},
};

#[derive(Builder)]
pub struct StructCompiler<'a> {
    context: &'a CompilerContext,
    impl_compiler: ImplCompiler<'a>,

    type_compiler: &'a TypeCompiler<'a>,
}

impl<'a> StructCompiler<'a> {
    pub fn compile(&self, struct_item: &ItemStruct) -> String {
        let visibility = get_visibility(&struct_item.vis);
        let name = &struct_item.ident;

        match &struct_item.fields {
            Fields::Named(fields) => {
                let mut interface_fields = Vec::new();

                for field in &fields.named {
                    let field_name = field.ident.as_ref().unwrap();
                    let field_name_camel = &field_name.to_string().to_case(Camel);
                    let field_type = self.type_compiler.compile(&field.ty);
                    let is_optional = is_option_type(&field.ty);

                    // Generate interface field declaration
                    if is_optional {
                        interface_fields.push(format!("  {}?: {};", field_name_camel, field_type));
                    } else {
                        interface_fields.push(format!("  {}: {};", field_name_camel, field_type));
                    }
                }

                format!(
                    "{}interface {} {{\n{}\n}}",
                    visibility,
                    name,
                    interface_fields.join("\n")
                )
            }
            Fields::Unnamed(fields) => {
                let types: Vec<String> = fields
                    .unnamed
                    .iter()
                    .map(|f| self.type_compiler.compile(&f.ty))
                    .collect();

                format!("{}type {} = [{}];", visibility, name, types.join(", "))
            }
            Fields::Unit => {
                format!("{}interface {} {{}}", visibility, name)
            }
        }
    }

    pub fn compile_struct_with_impl(
        &self,
        struct_item: &ItemStruct,
        impl_blocks: &[&ItemImpl],
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        self.impl_compiler.compile_impl_blocks_to_class(
            impl_blocks,
            &struct_item.ident.to_string(),
            Some(struct_item),
            statement_compiler,
        )
    }
}
