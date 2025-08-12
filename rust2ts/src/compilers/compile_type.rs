use syn::{GenericArgument, PathArguments, ReturnType, Type};

use crate::compilers::CompilerContext;
use bon::Builder;

#[derive(Builder)]
pub struct TypeCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> TypeCompiler<'a> {
    pub fn new(context: &'a CompilerContext) -> Self {
        TypeCompiler { context }
    }

    pub fn compile(&self, ty: &Type) -> String {
        match ty {
            Type::Path(path) => {
                let last_segment = path.path.segments.last().unwrap();
                let type_name = last_segment.ident.to_string();

                // Handle Self type - should return the actual class name when in impl context
                if type_name == "Self" {
                    return "Self".to_string();
                }

                let args = &last_segment.arguments;
                if !matches!(args, PathArguments::None) {
                    if let PathArguments::AngleBracketed(angle_args) = args {
                        let generic_args: Vec<String> = angle_args
                            .args
                            .iter()
                            .filter_map(|arg| {
                                if let GenericArgument::Type(ty) = arg {
                                    Some(self.compile(ty))
                                } else {
                                    None
                                }
                            })
                            .collect();

                        let any_str = "any".to_string();
                        let string_str = "string".to_string();
                        let error_str = "Error".to_string();

                        return match type_name.as_str() {
                            "Vec" => {
                                format!("{}[]", generic_args.first().unwrap_or(&any_str))
                            }
                            "Option" => {
                                format!("{} | null", generic_args.first().unwrap_or(&any_str))
                            }
                            "Result" => {
                                let ok_type = generic_args.get(0).unwrap_or(&any_str);
                                let err_type = generic_args.get(1).unwrap_or(&error_str);
                                let ok_value = if ok_type == "void" {
                                    "undefined"
                                } else {
                                    ok_type
                                };
                                format!("{{ ok: {} }} | {{ err: {} }}", ok_value, err_type)
                            }
                            "HashMap" | "BTreeMap" => {
                                let key_type = generic_args.get(0).unwrap_or(&string_str);
                                let value_type = generic_args.get(1).unwrap_or(&any_str);
                                format!("Map<{}, {}>", key_type, value_type)
                            }
                            "HashSet" | "BTreeSet" => {
                                let elem_type = generic_args.get(0).unwrap_or(&any_str);
                                format!("Set<{}>", elem_type)
                            }
                            "Box" | "Rc" | "Arc" => generic_args
                                .first()
                                .cloned()
                                .unwrap_or_else(|| "any".to_string()),
                            _ => format!(
                                "{}<{}>",
                                self.context
                                    .type_mappings
                                    .get(&type_name)
                                    .unwrap_or(&type_name),
                                generic_args.join(", ")
                            ),
                        };
                    }
                }

                self.context
                    .type_mappings
                    .get(&type_name)
                    .cloned()
                    .unwrap_or(type_name)
            }
            Type::Reference(ref_type) => {
                // Handle &mut Self specially for method chaining
                if let Type::Path(path) = &*ref_type.elem {
                    if let Some(last_segment) = path.path.segments.last() {
                        if last_segment.ident.to_string() == "Self" && ref_type.mutability.is_some()
                        {
                            return "this".to_string();
                        }
                    }
                }
                // Remove Rust references for TypeScript
                self.compile(&ref_type.elem)
            }
            Type::Slice(slice) => {
                format!("{}[]", self.compile(&slice.elem))
            }
            Type::Array(array) => {
                format!("{}[]", self.compile(&array.elem))
            }
            Type::Tuple(tuple) => {
                if tuple.elems.is_empty() {
                    "void".to_string()
                } else {
                    let types: Vec<String> =
                        tuple.elems.iter().map(|ty| self.compile(ty)).collect();
                    format!("[{}]", types.join(", "))
                }
            }
            _ => "any".to_string(),
        }
    }

    pub fn get_return_type(&self, return_type: &ReturnType) -> String {
        match return_type {
            ReturnType::Default => "void".to_string(),
            ReturnType::Type(_, ty) => self.compile(ty),
        }
    }
}
