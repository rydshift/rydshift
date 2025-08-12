use crate::{
    compilers::{CompilerContext, compile_type::TypeCompiler},
    utils::get_visibility,
};
use bon::Builder;
use convert_case::{Case, Casing};
use syn::{Fields, ItemEnum};

#[derive(Builder)]
pub struct EnumCompiler<'a> {
    context: &'a CompilerContext,
    type_compiler: &'a TypeCompiler<'a>,
}

impl<'a> EnumCompiler<'a> {
    pub fn compile(&self, enum_item: &ItemEnum) -> String {
        let visibility = get_visibility(&enum_item.vis);
        let name = &enum_item.ident;

        // Handle generic parameters
        let generic_params: Vec<String> = enum_item
            .generics
            .params
            .iter()
            .filter_map(|param| {
                if let syn::GenericParam::Type(type_param) = param {
                    Some(type_param.ident.to_string())
                } else {
                    None
                }
            })
            .collect();

        let generic_clause = if generic_params.is_empty() {
            String::new()
        } else {
            format!("<{}>", generic_params.join(", "))
        };

        let mut variants = Vec::new();
        let mut helper_functions = Vec::new();
        let has_data = enum_item
            .variants
            .iter()
            .any(|v| !matches!(v.fields, Fields::Unit));

        for variant in &enum_item.variants {
            let variant_name = &variant.ident;

            match &variant.fields {
                Fields::Unit => {
                    if has_data {
                        variants.push(format!("  | {{ type: '{}' }}", variant_name));
                    } else {
                        variants.push(format!("  {} = \"{}\"", variant_name, variant_name));
                    }

                    if has_data {
                        helper_functions.push(format!(
                            "{}function {}{generic_clause}(): {}{generic_clause} {{ return {{ type: '{}' }}; }}",
                            visibility, variant_name, name, variant_name, generic_clause = generic_clause
                        ));
                    }
                }
                Fields::Unnamed(fields) => {
                    let types: Vec<String> = fields
                        .unnamed
                        .iter()
                        .map(|f| self.type_compiler.compile(&f.ty))
                        .collect();

                    if types.len() == 1 {
                        variants.push(format!(
                            "  | {{ type: '{}', data: {} }}",
                            variant_name, types[0]
                        ));
                        helper_functions.push(format!(
                            "{}function {}{generic_clause}(data: {}): {}{generic_clause} {{ return {{ type: '{}', data }}; }}",
                            visibility, variant_name, types[0], name, variant_name, generic_clause = generic_clause
                        ));
                    } else {
                        variants.push(format!(
                            "  | {{ type: '{}', data: [{}] }}",
                            variant_name,
                            types.join(", ")
                        ));
                        helper_functions.push(format!(
                            "{}function {}{generic_clause}(...data: [{}]): {}{generic_clause} {{ return {{ type: '{}', data }}; }}",
                            visibility,
                            variant_name,
                            types.join(", "),
                            name,
                            variant_name,
                            generic_clause = generic_clause
                        ));
                    }
                }
                Fields::Named(fields) => {
                    let field_types: Vec<String> = fields
                        .named
                        .iter()
                        .map(|f| {
                            let name = f.ident.as_ref().unwrap();
                            let ty = self.type_compiler.compile(&f.ty);
                            format!("{}: {}", &name.to_string().to_case(Case::Camel), ty)
                        })
                        .collect();

                    variants.push(format!(
                        "  | {{ type: '{}', {} }}",
                        variant_name,
                        field_types.join(", ")
                    ));

                    let constructor_params: Vec<String> = fields
                        .named
                        .iter()
                        .map(|f| {
                            let name = f.ident.as_ref().unwrap();
                            let ty = self.type_compiler.compile(&f.ty);
                            format!("{}: {}", &name.to_string().to_case(Case::Camel), ty)
                        })
                        .collect();

                    let field_assignments: Vec<String> = fields
                        .named
                        .iter()
                        .map(|f| {
                            let name = f.ident.as_ref().unwrap();
                            format!("{}", &name.to_string().to_case(Case::Camel))
                        })
                        .collect();

                    helper_functions.push(format!(
                        "{}function {}{generic_clause}({}): {}{generic_clause} {{ return {{ type: '{}', {} }}; }}",
                        visibility,
                        variant_name,
                        constructor_params.join(", "),
                        name,
                        variant_name,
                        field_assignments.join(", "),
                        generic_clause = generic_clause
                    ));
                }
            }
        }

        let type_definition = if has_data {
            format!(
                "{}type {}{} =\n{};",
                visibility,
                name,
                generic_clause,
                variants.join("\n")
            )
        } else {
            format!(
                "{}enum {}{} {{\n{}\n}}",
                visibility,
                name,
                generic_clause,
                variants.join(",\n")
            )
        };

        if helper_functions.is_empty() {
            type_definition
        } else {
            format!("{}\n\n{}", type_definition, helper_functions.join("\n\n"))
        }
    }
}
