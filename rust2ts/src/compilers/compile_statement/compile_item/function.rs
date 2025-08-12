use crate::compilers::{
    compile_block::{self},
    compile_statement::StatementCompiler,
    compile_type::TypeCompiler,
    context::{CompilerContext, CompilerUtils},
};
use syn::{FnArg, ItemFn, Pat, ReturnType, Visibility};

pub struct FunctionCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> FunctionCompiler<'a> {
    pub fn new(context: &'a CompilerContext) -> Self {
        FunctionCompiler { context }
    }

    pub fn compile(&self, func: &ItemFn, statement_compiler: &'a StatementCompiler) -> String {
        let visibility = self.get_visibility(&func.vis);
        let name = &func.sig.ident;
        let name_camel = self.to_camel_case(&name.to_string());

        // Compile parameters and collect destructuring patterns
        let (params, destructuring_code) = self.compile_function_params(&func.sig.inputs);
        let return_type = self.compile_return_type(&func.sig.output);

        // Create a new context for the function body
        let _func_context = self
            .context
            .with_function_context(name_camel.clone(), return_type.clone());

        // Compile the function body with the new context

        let body =
            compile_block::compile_with_return(&func.block, &return_type, statement_compiler);

        // Insert destructuring code at the beginning of function body if needed
        let final_body = if destructuring_code.is_empty() {
            body
        } else {
            format!("{}\n{}", destructuring_code, body)
        };

        format!(
            "{}function {}({}): {} {{\n{}\n}}",
            visibility, name_camel, params, return_type, final_body
        )
    }

    fn get_visibility(&self, vis: &Visibility) -> String {
        match vis {
            Visibility::Public(_) => "export ",
            _ => "",
        }
        .to_string()
    }

    pub fn compile_return_type(&self, output: &ReturnType) -> String {
        match output {
            ReturnType::Default => "void".to_string(),
            ReturnType::Type(_, ty) => {
                // Use TypeCompiler for type compilation
                let type_compiler = TypeCompiler::new(self.context);
                type_compiler.compile(ty)
            }
        }
    }

    fn compile_function_param_pattern(&self, pattern: &Pat) -> (String, String) {
        match pattern {
            Pat::Ident(pat_ident) => (
                self.to_camel_case(&pat_ident.ident.to_string()),
                String::new(),
            ),
            Pat::Tuple(pat_tuple) => {
                let param_names: Vec<String> = pat_tuple
                    .elems
                    .iter()
                    .enumerate()
                    .map(|(i, elem)| match elem {
                        Pat::Ident(ident) => self.to_camel_case(&ident.ident.to_string()),
                        _ => format!("param{}", i),
                    })
                    .collect();

                let destructuring = format!("const [{}] = __param;", param_names.join(", "));
                ("__param".to_string(), destructuring)
            }
            Pat::Struct(pat_struct) => {
                let mut field_mappings = Vec::new();
                for field in &pat_struct.fields {
                    let field_name = match &field.member {
                        syn::Member::Named(ident) => self.to_camel_case(&ident.to_string()),
                        syn::Member::Unnamed(index) => index.index.to_string(),
                    };

                    // Check the pattern for this field - it might be renamed
                    let var_name = match &*field.pat {
                        Pat::Ident(ident) => self.to_camel_case(&ident.ident.to_string()),
                        _ => field_name.clone(),
                    };

                    if field_name != var_name {
                        // Field is renamed: { fieldName: varName }
                        field_mappings.push(format!("{}: {}", field_name, var_name));
                    } else {
                        // No rename: { fieldName }
                        field_mappings.push(field_name);
                    }
                }

                let destructuring = format!("const {{{}}} = __param;", field_mappings.join(", "));
                ("__param".to_string(), destructuring)
            }
            _ => ("param".to_string(), String::new()),
        }
    }

    pub fn compile_function_params(
        &self,
        inputs: &syn::punctuated::Punctuated<FnArg, syn::token::Comma>,
    ) -> (String, String) {
        let mut params = Vec::new();
        let mut destructuring_lines = Vec::new();

        for input in inputs {
            match input {
                FnArg::Receiver(_) => {
                    // Skip self parameter for TypeScript
                    continue;
                }
                FnArg::Typed(pat_type) => {
                    let type_compiler = TypeCompiler::new(self.context);
                    let param_type = type_compiler.compile(&pat_type.ty);
                    let (param_name, destructuring) =
                        self.compile_function_param_pattern(&pat_type.pat);
                    params.push(format!("{}: {}", param_name, param_type));

                    if !destructuring.is_empty() {
                        destructuring_lines.push(format!("    {}", destructuring));
                    }
                }
            }
        }

        (params.join(", "), destructuring_lines.join("\n"))
    }
}

impl<'a> CompilerUtils for FunctionCompiler<'a> {}
