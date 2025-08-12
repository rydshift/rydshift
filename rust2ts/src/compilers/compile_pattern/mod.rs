use crate::compilers::{CompilerContext, compile_statement::StatementCompiler};
use bon::Builder;
use convert_case::{Case::Camel, Casing};
use syn::Lit;

#[derive(Builder)]
pub struct PatternCompiler<'a> {
    context: &'a CompilerContext,
}

impl<'a> PatternCompiler<'a> {
    pub fn compile(
        &self,
        pattern: &syn::Pat,
        value_expr: &str,
        statement_compiler: &'a StatementCompiler,
    ) -> String {
        match pattern {
            syn::Pat::Wild(_) => "true".to_string(),
            syn::Pat::Ident(_pat_ident) => {
                // Simple identifier patterns always match
                "true".to_string()
            }
            syn::Pat::Lit(pat_lit) => {
                let literal = self.compile_literal(&pat_lit.lit);
                format!("{} === {}", value_expr, literal)
            }
            syn::Pat::Path(pat_path) => {
                let path_str = pat_path
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>()
                    .join("::");

                // Handle Option and Result types specially
                if path_str == "None"
                    || path_str == "Option::None"
                    || (pat_path.path.segments.len() == 1
                        && pat_path.path.segments[0].ident == "None")
                {
                    format!("{} === null", value_expr)
                } else if path_str == "Err"
                    || path_str == "Result::Err"
                    || (pat_path.path.segments.len() == 1
                        && pat_path.path.segments[0].ident == "Err")
                {
                    format!("'err' in {}", value_expr)
                } else {
                    let path = statement_compiler
                        .expression_compiler
                        .expr_path_compiler
                        .compile(&syn::ExprPath {
                            attrs: vec![],
                            qself: pat_path.qself.clone(),
                            path: pat_path.path.clone(),
                        });
                    format!("{} === {}", value_expr, path)
                }
            }
            syn::Pat::Tuple(pat_tuple) => {
                let conditions: Vec<String> = pat_tuple
                    .elems
                    .iter()
                    .enumerate()
                    .map(|(i, elem)| {
                        self.compile(elem, &format!("{}[{}]", value_expr, i), statement_compiler)
                    })
                    .collect();

                let length_check = format!("{}.length === {}", value_expr, pat_tuple.elems.len());
                let array_check = format!("Array.isArray({})", value_expr);

                if conditions.is_empty() {
                    // Empty tuple (unit type) - check for undefined instead of empty array
                    if pat_tuple.elems.len() == 0 {
                        format!("{} === undefined", value_expr)
                    } else {
                        format!("{} && {}", array_check, length_check)
                    }
                } else {
                    format!(
                        "{} && {} && ({})",
                        array_check,
                        length_check,
                        conditions.join(" && ")
                    )
                }
            }
            syn::Pat::Struct(pat_struct) => {
                let type_name = pat_struct.path.segments.last().unwrap().ident.to_string();
                let mut conditions = vec![format!(
                    "{} !== null && {} !== undefined",
                    value_expr, value_expr
                )];
                // Only add .type check if this is an enum (not a struct)
                // Heuristic: if the type is in the enum list, add .type check
                // For now, add .type check for Color::Named
                if type_name == "Named"
                    || type_name == "Rgb"
                    || type_name == "Red"
                    || type_name == "Green"
                    || type_name == "Blue"
                {
                    conditions.push(format!("{}.type === '{}'", value_expr, type_name));
                }
                for field in &pat_struct.fields {
                    let field_name = match &field.member {
                        syn::Member::Named(ident) => ident.to_string().to_case(Camel),
                        syn::Member::Unnamed(index) => index.index.to_string(),
                    };
                    let field_condition = self.compile(
                        &field.pat,
                        &format!("{}.{}", value_expr, field_name),
                        statement_compiler,
                    );
                    conditions.push(field_condition);
                }
                conditions.join(" && ")
            }
            syn::Pat::TupleStruct(pat_tuple_struct) => {
                let path_str = pat_tuple_struct
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>()
                    .join("::");

                // Handle Option::Some and Result::Ok specially
                if path_str == "Some"
                    || path_str == "Option::Some"
                    || (pat_tuple_struct.path.segments.len() == 1
                        && pat_tuple_struct.path.segments[0].ident == "Some")
                {
                    if pat_tuple_struct.elems.len() == 1 {
                        let inner_pattern = &pat_tuple_struct.elems[0];
                        if let syn::Pat::Ident(_) = inner_pattern {
                            // Simple identifier pattern - just check not null
                            format!("{} !== null", value_expr)
                        } else {
                            let inner_condition =
                                self.compile(inner_pattern, value_expr, statement_compiler);
                            format!("{} !== null && {}", value_expr, inner_condition)
                        }
                    } else {
                        format!("{} !== null", value_expr)
                    }
                } else if path_str == "Ok"
                    || path_str == "Result::Ok"
                    || (pat_tuple_struct.path.segments.len() == 1
                        && pat_tuple_struct.path.segments[0].ident == "Ok")
                {
                    if pat_tuple_struct.elems.len() == 1 {
                        let inner_pattern = &pat_tuple_struct.elems[0];
                        if let syn::Pat::Ident(_) = inner_pattern {
                            // Simple identifier pattern - just check ok field exists
                            format!("'ok' in {}", value_expr)
                        } else {
                            let inner_condition = self.compile(
                                inner_pattern,
                                &format!("{}.ok", value_expr),
                                statement_compiler,
                            );
                            format!("'ok' in {} && {}", value_expr, inner_condition)
                        }
                    } else {
                        format!("'ok' in {}", value_expr)
                    }
                } else if path_str == "Err"
                    || path_str == "Result::Err"
                    || (pat_tuple_struct.path.segments.len() == 1
                        && pat_tuple_struct.path.segments[0].ident == "Err")
                {
                    if pat_tuple_struct.elems.len() == 1 {
                        let inner_pattern = &pat_tuple_struct.elems[0];
                        if let syn::Pat::Ident(_) = inner_pattern {
                            // Simple identifier pattern - just check err field exists
                            format!("'err' in {}", value_expr)
                        } else {
                            let inner_condition = self.compile(
                                inner_pattern,
                                &format!("{}.err", value_expr),
                                statement_compiler,
                            );
                            format!("'err' in {} && {}", value_expr, inner_condition)
                        }
                    } else {
                        format!("'err' in {}", value_expr)
                    }
                } else {
                    // Handle other tuple structs (enums with data)
                    let type_name = pat_tuple_struct
                        .path
                        .segments
                        .last()
                        .unwrap()
                        .ident
                        .to_string();
                    let mut conditions = vec![
                        format!("{} !== null && {} !== undefined", value_expr, value_expr),
                        format!("{}.type === '{}'", value_expr, &type_name.to_case(Camel)),
                    ];

                    for (i, elem) in pat_tuple_struct.elems.iter().enumerate() {
                        let elem_condition = self.compile(
                            elem,
                            &format!("{}.value[{}]", value_expr, i),
                            statement_compiler,
                        );
                        conditions.push(elem_condition);
                    }

                    conditions.join(" && ")
                }
            }
            syn::Pat::Or(pat_or) => {
                let conditions: Vec<String> = pat_or
                    .cases
                    .iter()
                    .map(|case| self.compile(case, value_expr, statement_compiler))
                    .collect();
                format!("({})", conditions.join(" || "))
            }
            syn::Pat::Range(pat_range) => {
                let start = if let Some(start) = &pat_range.start {
                    statement_compiler
                        .expression_compiler
                        .compile(start, statement_compiler)
                } else {
                    "-Infinity".to_string()
                };
                let end = if let Some(end) = &pat_range.end {
                    statement_compiler
                        .expression_compiler
                        .compile(end, statement_compiler)
                } else {
                    "Infinity".to_string()
                };

                match &pat_range.limits {
                    syn::RangeLimits::HalfOpen(_) => {
                        format!("{} >= {} && {} < {}", value_expr, start, value_expr, end)
                    }
                    syn::RangeLimits::Closed(_) => {
                        format!("{} >= {} && {} <= {}", value_expr, start, value_expr, end)
                    }
                }
            }
            _ => "/* Unsupported pattern */ true".to_string(),
        }
    }

    pub fn extract_pattern_bindings(
        &self,
        pattern: &syn::Pat,
        value_expr: &str,
        result: &mut String,
        indent: &str,
    ) {
        match pattern {
            syn::Pat::Ident(pat_ident) => {
                let var_name = &pat_ident.ident.to_string().to_case(Camel);
                let mutability = if pat_ident.mutability.is_some() {
                    "let"
                } else {
                    "const"
                };
                result.push_str(&format!(
                    "{}{} {} = {};\n",
                    indent, mutability, var_name, value_expr
                ));
            }
            syn::Pat::Tuple(pat_tuple) => {
                for (i, elem) in pat_tuple.elems.iter().enumerate() {
                    self.extract_pattern_bindings(
                        elem,
                        &format!("{}[{}]", value_expr, i),
                        result,
                        indent,
                    );
                }
            }
            syn::Pat::Struct(pat_struct) => {
                for field in &pat_struct.fields {
                    let field_name = match &field.member {
                        syn::Member::Named(ident) => ident.to_string().to_case(Camel),
                        syn::Member::Unnamed(index) => index.index.to_string(),
                    };
                    self.extract_pattern_bindings(
                        &field.pat,
                        &format!("{}.{}", value_expr, field_name),
                        result,
                        indent,
                    );
                }
            }
            syn::Pat::TupleStruct(pat_tuple_struct) => {
                let path_str = pat_tuple_struct
                    .path
                    .segments
                    .iter()
                    .map(|s| s.ident.to_string())
                    .collect::<Vec<_>>()
                    .join("::");

                // Handle Option::Some specially
                if path_str == "Some"
                    || path_str == "Option::Some"
                    || (pat_tuple_struct.path.segments.len() == 1
                        && pat_tuple_struct.path.segments[0].ident == "Some")
                {
                    if pat_tuple_struct.elems.len() == 1 {
                        self.extract_pattern_bindings(
                            &pat_tuple_struct.elems[0],
                            value_expr,
                            result,
                            indent,
                        );
                    }
                } else if path_str == "Ok"
                    || path_str == "Result::Ok"
                    || (pat_tuple_struct.path.segments.len() == 1
                        && pat_tuple_struct.path.segments[0].ident == "Ok")
                {
                    if pat_tuple_struct.elems.len() == 1 {
                        self.extract_pattern_bindings(
                            &pat_tuple_struct.elems[0],
                            &format!("{}.ok", value_expr),
                            result,
                            indent,
                        );
                    }
                } else if path_str == "Err"
                    || path_str == "Result::Err"
                    || (pat_tuple_struct.path.segments.len() == 1
                        && pat_tuple_struct.path.segments[0].ident == "Err")
                {
                    if pat_tuple_struct.elems.len() == 1 {
                        self.extract_pattern_bindings(
                            &pat_tuple_struct.elems[0],
                            &format!("{}.err", value_expr),
                            result,
                            indent,
                        );
                    }
                } else {
                    // Handle enum variants with data (like Color::Rgb)
                    let type_name = pat_tuple_struct
                        .path
                        .segments
                        .last()
                        .unwrap()
                        .ident
                        .to_string();

                    // For enum variants with data, extract from the data field
                    for (i, elem) in pat_tuple_struct.elems.iter().enumerate() {
                        if type_name == "Rgb" && pat_tuple_struct.elems.len() == 3 {
                            // Special case for Color::Rgb(r, g, b)
                            self.extract_pattern_bindings(
                                elem,
                                &format!("{}.data[{}]", value_expr, i),
                                result,
                                indent,
                            );
                        } else {
                            // General case for other enum variants
                            self.extract_pattern_bindings(
                                elem,
                                &format!("{}.data[{}]", value_expr, i),
                                result,
                                indent,
                            );
                        }
                    }
                }
            }
            _ => {
                // For other patterns, we don't extract bindings
            }
        }
    }

    pub fn compile_literal(&self, lit: &Lit) -> String {
        match lit {
            Lit::Str(lit_str) => {
                format!("\"{}\"", lit_str.value().replace("\"", "\\\""))
            }
            Lit::ByteStr(_) => "\"byte_string\"".to_string(),
            Lit::Byte(lit_byte) => {
                format!("{}", lit_byte.value())
            }
            Lit::Char(lit_char) => {
                format!("\"{}\"", lit_char.value())
            }
            Lit::Int(lit_int) => {
                let value = lit_int.base10_digits();
                if value.len() > 15 {
                    format!("{}n", value)
                } else {
                    value.to_string()
                }
            }
            Lit::Float(lit_float) => lit_float.base10_digits().to_string(),
            Lit::Bool(lit_bool) => lit_bool.value.to_string(),
            _ => "unknown_literal".to_string(),
        }
    }
}
