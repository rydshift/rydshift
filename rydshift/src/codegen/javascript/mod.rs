pub mod block;
pub mod expressions;
pub mod items;
pub mod pattern;
pub mod shim_tracker;
pub mod statements;
pub mod types;

use crate::codegen::Codegen;
use crate::registry::{DereferenceSemantics, SymbolInfo};
use crate::semantic::{self, ResolvedExpression, ResolvedExpressionKind};
use convert_case::{Case, Casing};
use oxc_allocator::{Allocator, ArenaBox, ArenaVec, GetAllocator};
use oxc_ast::ast::{
    Argument, ArrowFunctionBody, AssignmentOperator, AssignmentTarget, BindingIdentifier,
    BindingPattern, ExportSpecifier, Expression, FormalParameter, FormalParameterKind,
    FormalParameters, Function, Ident, IdentifierName, ImportDeclarationSpecifier,
    ImportOrExportKind, ModuleExportName, ObjectPropertyKind, Program, SourceType, Statement, Str,
    StringLiteral, VariableDeclarationKind, VariableDeclarator,
};
use oxc_ast::builder::{AstBuilder, GetAstBuilder};
use oxc_span::{SPAN, Span};
use shim_tracker::ShimTracker;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::{Path, PathBuf};

use crate::codegen::comments::{CommentOverflow, CommentStore};

pub struct JsCodegen<'a> {
    pub module: &'a semantic::ModuleContext,
    /// Builds nodes in the arena of the program being generated
    ast: AstBuilder<'a>,
    /// Counter for generating unique wildcard names
    wildcard_counter: Cell<u32>,
    /// Counter for generating unique try variable names (for ? operator)
    try_counter: Cell<u32>,
    /// Tracks which runtime library types are used
    shim_tracker: ShimTracker,
    /// Leading comments of the generated program, JSDoc carrying the types
    comments: CommentStore,
    /// Tracks which namespace variables have been declared (to avoid duplicates)
    declared_namespaces: RefCell<HashSet<String>>,
}

impl<'a> GetAstBuilder<'a> for JsCodegen<'a> {
    type Builder = AstBuilder<'a>;

    fn builder(&self) -> &AstBuilder<'a> {
        &self.ast
    }
}

impl<'a> GetAllocator<'a> for JsCodegen<'a> {
    fn allocator(&self) -> &'a Allocator {
        self.ast.allocator()
    }
}

impl<'a> JsCodegen<'a> {
    pub fn new(module: &'a semantic::ModuleContext, allocator: &'a Allocator) -> Self {
        Self {
            module,
            ast: AstBuilder::new(allocator),
            wildcard_counter: Cell::new(0),
            try_counter: Cell::new(0),
            shim_tracker: ShimTracker::new(),
            comments: CommentStore::default(),
            declared_namespaces: RefCell::new(HashSet::new()),
        }
    }

    /// Registers a JSDoc block and returns the span to give the node it documents
    pub fn jsdoc(&self, lines: &[String]) -> Span {
        self.comments.jsdoc(lines)
    }

    /// Get a reference to the shim tracker
    pub fn shim_tracker(&self) -> &ShimTracker {
        &self.shim_tracker
    }

    /// Escapes TypeScript/JavaScript reserved words
    pub(crate) fn escape_reserved_word(&self, name: &str) -> String {
        match name {
            // Special case: "new" becomes "make" (more idiomatic)
            "new" => "make".to_string(),
            // Other keywords get underscore suffix
            "delete" | "typeof" | "void" | "in" | "instanceof" | "this" | "super" | "class"
            | "extends" | "const" | "let" | "var" | "function" | "return" | "if" | "else"
            | "for" | "while" | "do" | "switch" | "case" | "break" | "continue" | "default"
            | "throw" | "try" | "catch" | "finally" | "with" | "yield" | "async" | "await"
            | "import" | "export" | "static" | "public" | "private" | "protected"
            | "implements" | "interface" | "package" | "enum" | "null" | "true" | "false"
            | "undefined" | "debugger" => {
                format!("{}_", name)
            }
            _ => name.to_string(),
        }
    }

    /// Generate a unique wildcard name to avoid redeclaration errors
    pub(crate) fn unique_wildcard(&self) -> String {
        let id = self.wildcard_counter.get();
        self.wildcard_counter.set(id + 1);
        format!("_{}", id)
    }

    /// Generate a unique try variable name for the ? operator
    pub(crate) fn unique_try(&self) -> String {
        let id = self.try_counter.get();
        self.try_counter.set(id + 1);
        format!("__try{}", id)
    }

    /// Compute the output path for this module based on its module path.
    ///
    /// For example:
    /// - `["crate"]` → `base_dir/index.js`
    /// - `["crate", "utils"]` → `base_dir/utils.js`
    /// - `["crate", "utils", "helpers"]` → `base_dir/utils/helpers.js`
    pub fn output_path(&self, base_dir: &Path) -> PathBuf {
        let path_segments: Vec<_> = self.module.path.iter().skip(1).collect(); // Skip "crate"
        if path_segments.is_empty() {
            base_dir.join("index.js")
        } else {
            let path_str = path_segments
                .iter()
                .map(|segment| segment.as_str())
                .collect::<Vec<_>>()
                .join("/");
            base_dir.join(path_str).with_extension("js")
        }
    }

    /// Check if an enum is a "simple" enum (all unit variants)
    /// Simple enums are compiled to string literal unions in TypeScript
    pub(crate) fn is_simple_enum(&self, enum_name: &str) -> bool {
        // Look up the enum in the symbol table
        for (_, info) in self.module.symbol_table.iter() {
            if let crate::registry::SymbolInfo::Enum { name, variants, .. } = info
                && name == enum_name
            {
                // Check if all variants are unit variants
                return variants
                    .values()
                    .all(|variant| matches!(variant, crate::registry::EnumVariant::Unit));
            }
        }
        // If we can't find the enum, assume it's complex to be safe
        false
    }

    /// Generate import statements from the module's use declarations.
    ///
    /// Converts Rust `use` statements to JavaScript imports.
    /// Only generates imports for external modules (not `crate::` paths).
    fn generate_imports(&self) -> ArenaVec<'a, Statement<'a>> {
        let mut imports = ArenaVec::new_in(self);

        for resolved_import in &self.module.imports {
            // Skip glob imports and internal crate imports
            if resolved_import.is_glob {
                continue;
            }
            if resolved_import.path.first().map(|segment| segment.as_str()) == Some("crate") {
                continue;
            }

            // Skip std/core imports since they don't map to JS modules
            let first = resolved_import.path.first().map(|segment| segment.as_str());
            if first == Some("std") || first == Some("core") || first == Some("alloc") {
                continue;
            }

            // Skip web API imports from mirror library - these are JS globals
            // e.g., mirror::web_api::document, mirror::web_api::console, etc.
            if first == Some("mirror") {
                // Check if this is a web API global (document, window, console, etc.)
                let is_web_api_global = resolved_import.path.len() >= 3
                    && resolved_import.path.get(1).map(|segment| segment.as_str())
                        == Some("web_api")
                    && matches!(
                        resolved_import.path.get(2).map(|segment| segment.as_str()),
                        Some(
                            "document" | "window" | "console" | "local_storage" | "session_storage"
                        )
                    );
                if is_web_api_global {
                    continue;
                }
            }

            // Generate import path: convert Rust path to JS module path
            // e.g., ["external", "module", "Item"] -> "external/module"
            if let Some((_item_name, module_segments)) = resolved_import.path.split_last()
                && !module_segments.is_empty()
            {
                let module_path = module_segments.join("/");
                let local_name = Ident::from_str_in(&resolved_import.local_name, self);
                imports.push(Statement::new_import_declaration(
                    SPAN,
                    Some(ArenaVec::from_array_in(
                        [ImportDeclarationSpecifier::new_import_specifier(
                            SPAN,
                            ModuleExportName::new_identifier_name(SPAN, local_name, self),
                            BindingIdentifier::new(SPAN, local_name, self),
                            ImportOrExportKind::Value,
                            self,
                        )],
                        self,
                    )),
                    StringLiteral::new(SPAN, Str::from_str_in(&module_path, self), None, self),
                    None,
                    None,
                    ImportOrExportKind::Value,
                    self,
                ));
            }
        }

        imports
    }

    /// Generate a JavaScript namespace using IIFE pattern.
    ///
    /// Converts TypeScript-style namespace to JavaScript:
    /// ```typescript
    /// namespace TypeName { export function method() { ... } }
    /// ```
    /// Becomes:
    /// ```javascript
    /// export var TypeName;
    /// (function(TypeName) { TypeName.method = function() { ... }; })(TypeName || (TypeName = {}));
    /// ```
    ///
    /// For a simpler case with just functions, generates:
    /// ```javascript
    /// export var TypeName;
    /// (function(TypeName) { ... })(TypeName || (TypeName = {}));
    /// ```
    pub fn make_js_namespace(
        &self,
        name: &str,
        functions: Vec<(String, ArenaBox<'a, Function<'a>>)>,
        jsdoc: Span,
    ) -> ArenaVec<'a, Statement<'a>> {
        let mut items = ArenaVec::new_in(self);
        let namespace_name = Ident::from_str_in(name, self);

        // Only emit `var TypeName = {};` if this namespace hasn't been declared yet
        let already_declared = self.declared_namespaces.borrow().contains(name);
        if !already_declared {
            self.declared_namespaces
                .borrow_mut()
                .insert(name.to_string());

            items.push(Statement::new_variable_declaration(
                jsdoc,
                VariableDeclarationKind::Var,
                [VariableDeclarator::new(
                    SPAN,
                    BindingPattern::new_binding_identifier(SPAN, namespace_name, self),
                    None,
                    Some(Expression::new_object_expression(SPAN, [], self)),
                    false,
                    self,
                )],
                false,
                self,
            ));
        }

        if functions.is_empty() {
            return items;
        }

        // Build IIFE body: TypeName.methodName = function(...) { ... };
        let mut iife_statements = ArenaVec::new_in(self);
        for (method_name, func) in functions {
            let function = func.unbox();
            let method_span = function.span;
            let parameters = function.params.unbox();
            let (directives, statements) = if let Some(body) = function.body {
                let body = body.unbox();
                (body.directives, body.statements)
            } else {
                (ArenaVec::new_in(self), ArenaVec::new_in(self))
            };
            let arrow = Expression::new_arrow_function_expression(
                SPAN,
                function.r#async,
                None,
                FormalParameters::boxed(
                    SPAN,
                    FormalParameterKind::ArrowFormalParameters,
                    parameters.items,
                    parameters.rest,
                    self,
                ),
                None,
                ArrowFunctionBody::new_function_body(SPAN, directives, statements, self),
                self,
            );
            iife_statements.push(Statement::new_expression_statement(
                method_span,
                Expression::new_assignment_expression(
                    SPAN,
                    AssignmentOperator::Assign,
                    AssignmentTarget::new_static_member_expression(
                        SPAN,
                        Expression::new_identifier(SPAN, namespace_name, self),
                        IdentifierName::new(SPAN, Ident::from_str_in(&method_name, self), self),
                        false,
                        self,
                    ),
                    arrow,
                    self,
                ),
                self,
            ));
        }

        // ((TypeName) => { ... })(TypeName)
        let parameter = FormalParameter::new(
            SPAN,
            [],
            BindingPattern::new_binding_identifier(SPAN, namespace_name, self),
            None,
            None,
            false,
            None,
            false,
            false,
            self,
        );
        let iife_arrow = Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            FormalParameters::boxed(
                SPAN,
                FormalParameterKind::ArrowFormalParameters,
                [parameter],
                None,
                self,
            ),
            None,
            ArrowFunctionBody::new_function_body(SPAN, [], iife_statements, self),
            self,
        );
        items.push(Statement::new_expression_statement(
            SPAN,
            Expression::new_call_expression(
                SPAN,
                iife_arrow,
                None,
                [Argument::from(Expression::new_identifier(
                    SPAN,
                    namespace_name,
                    self,
                ))],
                false,
                self,
            ),
            self,
        ));

        // Add export { TypeName } for ES modules - only if not already exported
        // (multiple impl blocks for the same type should only export once)
        if !already_declared {
            items.push(Statement::new_export_named_declaration(
                SPAN,
                [ExportSpecifier::new(
                    SPAN,
                    ModuleExportName::new_identifier_reference(SPAN, namespace_name, self),
                    ModuleExportName::new_identifier_name(SPAN, namespace_name, self),
                    ImportOrExportKind::Value,
                    self,
                )],
                ImportOrExportKind::Value,
                self,
            ));
        }

        items
    }

    /// Generate the import statement for used runtime library types
    fn generate_shim_import(&self) -> Statement<'a> {
        let specifiers = ArenaVec::from_iter_in(
            self.shim_tracker.get_used_types().into_iter().map(|name| {
                let imported_name = Ident::from_str_in(name, self);
                ImportDeclarationSpecifier::new_import_specifier(
                    SPAN,
                    ModuleExportName::new_identifier_name(SPAN, imported_name, self),
                    BindingIdentifier::new(SPAN, imported_name, self),
                    ImportOrExportKind::Value,
                    self,
                )
            }),
            self,
        );

        Statement::new_import_declaration(
            SPAN,
            Some(specifiers),
            StringLiteral::new(SPAN, crate::codegen::shared::RUNTIME_MODULE, None, self),
            None,
            None,
            ImportOrExportKind::Value,
            self,
        )
    }
}

// =============================================================================
// Codegen Trait Implementation
// =============================================================================

impl<'a> Codegen for JsCodegen<'a> {
    type Output = Result<Program<'a>, CommentOverflow>;
    type ExprOutput = Expression<'a>;

    fn generate(&self) -> Result<Program<'a>, CommentOverflow> {
        let mut body = self.generate_imports();

        for item in &self.module.items {
            if let Some(statements) = self.generate_item(item) {
                body.extend(statements);
            }
        }

        // Prepend import statement if any shim types were used
        if self.shim_tracker.has_any_used() {
            let import = self.generate_shim_import();
            body.insert(0, import);
        }

        let (source_text, comments) = self.comments.finish(self.allocator())?;
        Ok(Program::new(
            SPAN,
            SourceType::mjs(),
            source_text,
            comments,
            None,
            [],
            body,
            self,
        ))
    }

    fn compile_expr(&self, expr: &ResolvedExpression) -> Expression<'a> {
        match &expr.kind {
            ResolvedExpressionKind::Literal(lit) => {
                self.compile_literal(lit, Some(&expr.resolved_type))
            }
            ResolvedExpressionKind::Variable(id) => {
                if let Some(info) = self.module.symbol_table.get(*id) {
                    match info {
                        SymbolInfo::Variable { name, .. } => {
                            // Preserve SCREAMING_SNAKE_CASE for constants
                            let ts_name = if name.chars().all(|character| {
                                character.is_uppercase()
                                    || character == '_'
                                    || character.is_numeric()
                            }) {
                                name.clone()
                            } else {
                                name.to_case(Case::Camel)
                            };
                            Expression::new_identifier(
                                SPAN,
                                Ident::from_str_in(&ts_name, self),
                                self,
                            )
                        }
                        SymbolInfo::Function { name, .. } => {
                            let function_name = name.to_case(Case::Camel);
                            Expression::new_identifier(
                                SPAN,
                                Ident::from_str_in(&function_name, self),
                                self,
                            )
                        }
                        _ => self.undefined_expr(),
                    }
                } else {
                    self.undefined_expr()
                }
            }
            ResolvedExpressionKind::BinaryOp { op, left, right } => {
                self.compile_binary_op(op, left, right)
            }
            ResolvedExpressionKind::UnaryOp { op, operand } => self.compile_unary_op(op, operand),
            ResolvedExpressionKind::FunctionCall {
                function_id,
                args,
                type_args: _,
            } => self.compile_function_call(*function_id, args),
            ResolvedExpressionKind::DynamicCall { callee, args } => {
                self.compile_dynamic_call(callee, args)
            }
            ResolvedExpressionKind::MethodCall {
                receiver,
                method_name,
                args,
                type_args: _,
            } => self.compile_method_call(receiver, method_name, args),
            ResolvedExpressionKind::FieldAccess { base, field } => {
                self.compile_field_access(base, field)
            }
            ResolvedExpressionKind::IndexAccess { base, index } => {
                self.compile_index_access(base, index)
            }
            ResolvedExpressionKind::If {
                condition,
                then_block,
                else_block,
            } => self.compile_if_expr(condition, then_block, else_block.as_ref()),
            ResolvedExpressionKind::Match { expression, arms } => {
                self.compile_match_expr(expression, arms)
            }
            ResolvedExpressionKind::Block(block) => self.compile_block_expr(block),
            ResolvedExpressionKind::StructLiteral {
                struct_id,
                fields,
                base: _,
            } => self.compile_struct_literal(*struct_id, fields, &expr.resolved_type),
            ResolvedExpressionKind::TupleLiteral(elements) => self.compile_tuple_literal(elements),
            ResolvedExpressionKind::ArrayLiteral(elements) => {
                self.compile_array_literal(elements, &expr.resolved_type)
            }
            ResolvedExpressionKind::Closure {
                params,
                body,
                return_type: _,
            } => {
                // For closures, we create an arrow function with parameters
                self.compile_closure(params, body)
            }
            ResolvedExpressionKind::Reference { expression, .. } => {
                // References are transparent in JavaScript
                self.compile_expr(expression)
            }
            ResolvedExpressionKind::Dereference { inner, semantics } => {
                match semantics {
                    DereferenceSemantics::Move => {
                        // Move: just access the value (JS doesn't track ownership)
                        self.compile_expr(inner)
                    }
                    DereferenceSemantics::Copy => {
                        // For primitives and references, just return the value directly
                        // Object spread only makes sense for complex types like structs
                        if Self::is_primitive_or_reference(&inner.resolved_type) {
                            self.compile_expr(inner)
                        } else {
                            // Copy: create a shallow copy via object spread for complex types
                            let inner_expr = self.compile_expr(inner);
                            Expression::new_object_expression(
                                SPAN,
                                [ObjectPropertyKind::new_spread_property(
                                    SPAN, inner_expr, self,
                                )],
                                self,
                            )
                        }
                    }
                }
            }
            ResolvedExpressionKind::Cast {
                expression,
                target_type: _,
            } => {
                // Type casts - for now just pass through
                self.compile_expr(expression)
            }
            ResolvedExpressionKind::Return(expr) => {
                if let Some(ret_expr) = expr {
                    self.compile_expr(ret_expr) // For expression position, we just return the value
                } else {
                    self.undefined_expr()
                }
            }
            ResolvedExpressionKind::Break(_) | ResolvedExpressionKind::Continue => {
                // These are control flow and will be handled at statement level
                self.undefined_expr()
            }
            ResolvedExpressionKind::Loop { block, label: _ } => self.compile_loop_expr(block),
            ResolvedExpressionKind::While {
                condition,
                block,
                label: _,
            } => self.compile_while_expr(condition, block),
            ResolvedExpressionKind::For {
                pattern,
                iterator,
                block,
                label: _,
            } => self.compile_for_expr(pattern, iterator, block),
            ResolvedExpressionKind::Assign { target, op, value } => {
                self.compile_assign(target, op, value)
            }
            ResolvedExpressionKind::MacroCall {
                name,
                format_string,
                args,
            } => self.compile_macro_call(name, format_string.as_deref(), args),
            ResolvedExpressionKind::TupleStructLiteral {
                struct_id,
                struct_name,
                fields,
            } => self.compile_tuple_struct_literal(
                *struct_id,
                struct_name,
                fields,
                &expr.resolved_type,
            ),
            ResolvedExpressionKind::EnumVariantLiteral {
                enum_id,
                enum_name: _,
                variant_name,
                variant_kind,
            } => self.compile_enum_variant_literal(*enum_id, variant_name, variant_kind),
            ResolvedExpressionKind::StdTypeConstructor {
                type_name,
                method_name,
                args,
            } => {
                self.compile_std_type_constructor(type_name, method_name, args, &expr.resolved_type)
            }
            ResolvedExpressionKind::PreludeEnumVariant {
                enum_name,
                variant_name,
                args,
            } => self.compile_prelude_enum_variant(enum_name, variant_name, args),
            ResolvedExpressionKind::Try(expr) => self.compile_try_expr(expr),
            ResolvedExpressionKind::JsGlobalConstant(constant) => {
                self.compile_js_global_constant(*constant)
            }
            ResolvedExpressionKind::Range {
                start,
                end,
                inclusive,
            } => self.compile_range_expr(
                start.as_deref(),
                end.as_deref(),
                *inclusive,
                &expr.resolved_type,
            ),
            ResolvedExpressionKind::Await(inner) => self.compile_await_expr(inner),
            ResolvedExpressionKind::StdFunctionCall { path, args } => {
                self.compile_std_function_call(path, args)
            }
            ResolvedExpressionKind::StdConstant { path } => self.compile_std_constant(path),
            ResolvedExpressionKind::WebApiCall {
                global_name,
                method_name,
                args,
            } => self.compile_web_api_call(global_name, method_name, args),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::JsCodegen;
    use crate::codegen::Codegen;
    use crate::codegen::emit::emit_program;
    use oxc_allocator::Allocator;

    fn compile_js(source: &str) -> String {
        let file = syn::parse_file(source).expect("test source parses");
        let module = crate::registry::analyze_file(&file).expect("test source analyzes");
        let allocator = Allocator::default();
        let program = JsCodegen::new(&module, &allocator)
            .generate()
            .expect("comments fit in one program");
        emit_program(&program)
    }

    /// Asserts the JSDoc block containing `tag` ends right before `declaration`.
    fn assert_jsdoc_precedes(code: &str, tag: &str, declaration: &str) {
        let tag_start = code
            .find(tag)
            .unwrap_or_else(|| panic!("no {tag} in:\n{code}"));
        let declaration_start = code
            .find(declaration)
            .unwrap_or_else(|| panic!("no {declaration} in:\n{code}"));
        let between = code
            .get(tag_start + tag.len()..declaration_start)
            .unwrap_or_else(|| panic!("{tag} is not before {declaration} in:\n{code}"));
        assert_eq!(between.trim(), "*/", "{code}");
    }

    #[test]
    fn test_static_jsdoc_precedes_its_export() {
        let code = compile_js("pub static LIMIT: i32 = 10;");
        assert_jsdoc_precedes(&code, "@type {number}", "export const limit");
    }

    #[test]
    fn test_function_jsdoc_precedes_its_export() {
        let code = compile_js("pub fn double(value: i32) -> i32 { value * 2 }");
        assert_jsdoc_precedes(&code, "@returns {number}", "export function double");
    }
}
