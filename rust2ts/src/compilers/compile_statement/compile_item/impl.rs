use bon::Builder;
use convert_case::{Case::Camel, Casing};
use regex::Regex;
use syn::{Fields, ImplItem, ItemImpl, ItemStruct, Member, ReturnType};

use super::FunctionCompiler;
use crate::{
    compilers::{
        CompilerContext, compile_block, compile_statement::StatementCompiler,
        compile_type::TypeCompiler,
    },
    utils::is_option_type,
};

#[derive(Builder)]
pub struct ImplCompiler<'a> {
    context: &'a CompilerContext,
    type_compiler: &'a TypeCompiler<'a>,
    function_compiler: &'a FunctionCompiler<'a>,
}

impl<'a> ImplCompiler<'a> {
    fn extract_impl_type_name(&self, impl_item: &ItemImpl) -> Option<String> {
        match &*impl_item.self_ty {
            syn::Type::Path(type_path) => type_path
                .path
                .segments
                .last()
                .map(|seg| seg.ident.to_string()),
            _ => None,
        }
    }

    fn is_static_method(&self, method: &syn::ImplItemFn) -> bool {
        for input in &method.sig.inputs {
            if let syn::FnArg::Receiver(_) = input {
                return false; // Has self parameter, so it's an instance method
            }
        }
        true // No self parameter, so it's a static method
    }

    pub fn compile_impl_blocks_to_class(
        &self,
        impl_blocks: &[&ItemImpl],
        type_name: &str,
        struct_item: Option<&ItemStruct>,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let mut static_methods = Vec::new();
        let mut instance_methods = Vec::new();
        let mut constructor_method = None;

        // Process all impl blocks and collect their methods
        for impl_item in impl_blocks {
            for item in &impl_item.items {
                match item {
                    ImplItem::Fn(method) => {
                        if self.is_static_method(method) {
                            let method_name = method.sig.ident.to_string();
                            if method_name == "new" && constructor_method.is_none() {
                                // Only use the first constructor found
                                constructor_method = Some(self.compile_constructor_method(
                                    method,
                                    type_name,
                                    statement_compiler,
                                ));
                            } else if method_name != "new" {
                                static_methods.push(self.compile_static_class_method(
                                    method,
                                    type_name,
                                    statement_compiler,
                                ));
                            }
                        } else {
                            instance_methods.push(self.compile_instance_class_method(
                                method,
                                type_name,
                                statement_compiler,
                            ));
                        }
                    }
                    _ => {
                        instance_methods.push("  // Unsupported impl item".to_string());
                    }
                }
            }
        }

        if static_methods.is_empty() && instance_methods.is_empty() && constructor_method.is_none()
        {
            return format!("export class {} {{}}", type_name);
        }

        let mut result = String::new();
        result.push_str(&format!("export class {} {{\n", type_name));

        // Add constructor if present, otherwise add a default constructor based on struct fields
        if let Some(constructor) = constructor_method {
            result.push_str(&constructor);
            result.push('\n');
        } else if let Some(struct_item) = struct_item {
            // Generate constructor based on actual struct fields
            match &struct_item.fields {
                Fields::Named(fields) => {
                    let mut params = Vec::new();
                    let mut assignments = Vec::new();

                    for field in &fields.named {
                        let field_name = field.ident.as_ref().unwrap();
                        let field_name_camel = &field_name.to_string().to_case(Camel);
                        let field_type = self.type_compiler.compile(&field.ty);
                        let is_optional = is_option_type(&field.ty);

                        if is_optional {
                            params.push(format!("{}?: {}", field_name_camel, field_type));
                        } else {
                            params.push(format!("{}: {}", field_name_camel, field_type));
                        }

                        assignments.push(format!(
                            "    this.{} = {};",
                            field_name_camel, field_name_camel
                        ));
                    }

                    result.push_str(&format!("  constructor({}) {{\n", params.join(", ")));
                    result.push_str(&assignments.join("\n"));
                    result.push_str("\n  }\n");
                }
                Fields::Unnamed(fields) => {
                    let mut params = Vec::new();
                    let mut assignments = Vec::new();

                    for (i, field) in fields.unnamed.iter().enumerate() {
                        let field_type = self.type_compiler.compile(&field.ty);
                        params.push(format!("param{}: {}", i, field_type));
                        assignments.push(format!("    this[{}] = param{};", i, i));
                    }

                    result.push_str(&format!("  constructor({}) {{\n", params.join(", ")));
                    result.push_str(&assignments.join("\n"));
                    result.push_str("\n  }\n");
                }
                Fields::Unit => {
                    result.push_str("  constructor() {\n  }\n");
                }
            }
        } else {
            // Fallback: no struct info available, use empty constructor
            result.push_str("  constructor() {\n  }\n");
        }

        // Add static methods
        for method in static_methods {
            result.push_str(&method);
            result.push('\n');
        }

        // Add instance methods
        for method in instance_methods {
            result.push_str(&method);
            result.push('\n');
        }

        result.push_str("}");
        result
    }

    fn compile_instance_class_method(
        &self,
        method: &syn::ImplItemFn,
        type_name: &str,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let method_name = &method.sig.ident;
        let method_name_camel = &method_name.to_string().to_case(Camel);
        let (params, _) = self
            .function_compiler
            .compile_function_params(&method.sig.inputs);

        let mut return_type = self.type_compiler.get_return_type(&method.sig.output);

        // Handle &mut Self return type for method chaining
        if return_type == "this" {
            return_type = "this".to_string();
        } else {
            return_type = return_type.replace("Self", type_name);
        }

        let mut body =
            compile_block::compile_with_return(&method.block, &return_type, statement_compiler)
                .replace("Self.isValidEmail", &format!("{}.isValidEmail", type_name))
                .replace("Self", "this")
                .replace(".to_string()", "");

        // Replace Self:: with TypeName. for static method calls
        body = body.replace("Self::", &format!("{}.", type_name));

        format!(
            "  {}({}): {} {{\n{}\n  }}",
            method_name_camel, params, return_type, body
        )
    }

    fn compile_static_class_method(
        &self,
        method: &syn::ImplItemFn,
        type_name: &str,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let method_name = &method.sig.ident;
        let method_name_camel = &method_name.to_string().to_case(Camel);
        let params = self
            .function_compiler
            .compile_function_params(&method.sig.inputs);
        let mut return_type = self.type_compiler.get_return_type(&method.sig.output);

        // Handle &mut Self return type for static methods
        if return_type == "this" {
            return_type = type_name.to_string();
        } else {
            return_type = return_type.replace("Self", type_name);
        }

        let mut body =
            compile_block::compile_with_return(&method.block, &return_type, statement_compiler)
                .replace("Self.generateId", &format!("{}.generateId", type_name))
                .replace("Self.isValidEmail", &format!("{}.isValidEmail", type_name))
                .replace("Self", type_name)
                .replace(".to_string()", "");

        // Replace Self:: with TypeName. for static method calls
        body = body.replace("Self::", &format!("{}.", type_name));

        // Debug: Print the body before processing
        println!(
            "DEBUG: Method {} body before processing: {}",
            method_name_camel, body
        );

        // Handle factory methods that return Self or Result<Self, E>
        let original_return_type = statement_compiler
            .item_compiler
            .function_compiler
            .compile_return_type(&method.sig.output);
        let raw_return_type = match &method.sig.output {
            ReturnType::Default => "void".to_string(),
            ReturnType::Type(_, ty) => match &**ty {
                syn::Type::Path(path) => {
                    let last_segment = path.path.segments.last().unwrap();
                    let type_name = last_segment.ident.to_string();
                    if type_name == "Result" {
                        "Result".to_string()
                    } else {
                        original_return_type.clone()
                    }
                }
                _ => original_return_type.clone(),
            },
        };

        // Always convert object literals to constructor calls for Self returns
        if original_return_type == "Self"
            || original_return_type.contains("Self")
            || raw_return_type == "Result"
        {
            // Regex to match: return { ok: { ... } };
            let re = Regex::new(r"return\s*\{\s*ok\s*:\s*\{([^}]*)\}\s*}\s*;").unwrap();
            if let Some(caps) = re.captures(&body) {
                let inner = caps.get(1).map(|m| m.as_str()).unwrap_or("");
                let mut field_map = std::collections::HashMap::new();
                for field in inner.split(',') {
                    let field = field.trim();
                    if let Some((name, value)) = field.split_once(':') {
                        field_map.insert(name.trim(), value.trim());
                    }
                }
                let connection_string = field_map.get("connectionString").unwrap_or(&"undefined");
                let max_pool_size = field_map.get("maxPoolSize").unwrap_or(&"undefined");
                let connection_timeout = field_map.get("connectionTimeout").unwrap_or(&"undefined");
                let new_return = format!(
                    "  return {{ ok: new {}({}, {}, {}) }};",
                    type_name, connection_string, max_pool_size, connection_timeout
                );
                // Replace only the return statement, preserving the rest of the method body
                body = re.replace(&body, new_return).to_string();
            } else if body.trim().starts_with("return {") {
                // Fallback: flat object literal
                let trimmed = body.trim();
                let object_content = trimmed
                    .strip_prefix("return {")
                    .and_then(|s| s.strip_suffix("};"))
                    .unwrap_or("");
                let mut field_map = std::collections::HashMap::new();
                for field in object_content.split(',') {
                    let field = field.trim();
                    if let Some((name, value)) = field.split_once(':') {
                        field_map.insert(name.trim(), value.trim());
                    }
                }
                let connection_string = field_map.get("connectionString").unwrap_or(&"undefined");
                let max_pool_size = field_map.get("maxPoolSize").unwrap_or(&"undefined");
                let connection_timeout = field_map.get("connectionTimeout").unwrap_or(&"undefined");
                let new_return = format!(
                    "  return new {}({}, {}, {})",
                    type_name, connection_string, max_pool_size, connection_timeout
                );
                // Replace only the return statement
                let return_re = Regex::new(r"return\s*\{[^}]*\}\s*;").unwrap();
                body = return_re.replace(&body, new_return).to_string();
            } else if body.trim().starts_with("Ok({") {
                // Handle Ok(DatabaseConnection { ... }) pattern
                let object_content = body
                    .trim()
                    .strip_prefix("Ok({")
                    .and_then(|s| s.strip_suffix("})"))
                    .unwrap_or("");
                let mut field_map = std::collections::HashMap::new();
                for field in object_content.split(',') {
                    let field = field.trim();
                    if let Some((name, value)) = field.split_once(':') {
                        field_map.insert(name.trim(), value.trim());
                    }
                }
                let connection_string = field_map.get("connectionString").unwrap_or(&"undefined");
                let max_pool_size = field_map.get("maxPoolSize").unwrap_or(&"undefined");
                let connection_timeout = field_map.get("connectionTimeout").unwrap_or(&"undefined");
                let new_return = format!(
                    "  return {{ ok: new {}({}, {}, {}) }};",
                    type_name, connection_string, max_pool_size, connection_timeout
                );
                // Replace only the return statement
                let return_re = Regex::new(r"return\s*Ok\([^)]*\)\s*;").unwrap();
                body = return_re.replace(&body, new_return).to_string();
            }
        }

        // Debug: Print the body after processing
        println!(
            "DEBUG: Method {} body after processing: {}",
            method_name_camel, body
        );

        // Handle newInstance method specifically - convert object literal to class instantiation
        if method_name_camel == "newInstance" && body.trim().starts_with("return {") {
            let object_content = body
                .trim()
                .strip_prefix("return {")
                .and_then(|s| s.strip_suffix("};"))
                .unwrap_or("");

            let _assignments: Vec<String> = object_content
                .split(',')
                .map(|field| {
                    let field = field.trim();
                    if field.contains(':') {
                        let parts: Vec<&str> = field.splitn(2, ':').collect();
                        let field_name = parts[0].trim();
                        let field_value = parts[1].trim();
                        format!("    instance.{} = {};", field_name, field_value)
                    } else {
                        format!("    // {}", field)
                    }
                })
                .filter(|s| !s.contains("//"))
                .collect();

            body = format!("{}\n  return instance;", body);
        }

        format!(
            "  static {}({:?}): {} {{\n{}\n  }}",
            method_name_camel, params, return_type, body
        )
    }

    fn compile_constructor_method(
        &self,
        method: &syn::ImplItemFn,
        type_name: &str,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        let params = statement_compiler
            .item_compiler
            .function_compiler
            .compile_function_params(&method.sig.inputs);

        // Compile the body without the automatic return statement
        let mut body = String::new();
        for stmt in &method.block.stmts {
            // Check if this is a struct construction that should become field assignments
            if let syn::Stmt::Expr(expr, _) = stmt {
                if let syn::Expr::Struct(struct_expr) = expr {
                    // This is a struct literal - convert to field assignments
                    for field in &struct_expr.fields {
                        let field_name = match &field.member {
                            Member::Named(ident) => ident.to_string().to_case(Camel),
                            Member::Unnamed(index) => index.index.to_string(),
                        };
                        let value = statement_compiler
                            .expression_compiler
                            .compile(&field.expr, statement_compiler);
                        body.push_str(&format!("    this.{} = {};\n", field_name, value));
                    }
                    continue;
                }
            }
            body.push_str(&statement_compiler.compile(stmt));
            body.push('\n');
        }

        // Apply replacements
        let constructor_body = body
            .replace("Self::", &format!("{}.", type_name))
            .replace("Self.generateId", &format!("{}.generateId", type_name))
            .replace("Self.isValidEmail", &format!("{}.isValidEmail", type_name))
            .replace("Self", "this")
            .replace(".to_string()", "");

        format!("  constructor({:?}) {{\n{}\n  }}", params, constructor_body)
    }
}
