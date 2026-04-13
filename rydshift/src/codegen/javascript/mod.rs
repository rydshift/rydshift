pub mod block;
pub mod expressions;
pub mod items;
pub mod pattern;
pub mod shim_tracker;
pub mod statements;
pub mod types;

use crate::codegen::Codegen;
use crate::registry::{DereferenceSemantics, ResolvedType, SymbolId, SymbolInfo};
use crate::semantic::{
    self, ModuleContext, ResolvedBlock, ResolvedExpression, ResolvedExpressionKind, ResolvedItem,
    ResolvedPattern, ResolvedStatement,
};
use convert_case::{Case, Casing};
use shim_tracker::ShimTracker;
use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::path::{Path, PathBuf};
use swc_core::common::comments::{Comment, CommentKind, Comments, SingleThreadedComments};
use swc_core::common::{BytePos, DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    ArrowExpr, AssignExpr, AssignOp, BlockStmt, BlockStmtOrExpr, CallExpr, Callee, Decl, Expr,
    ExprOrSpread, ExprStmt, Function, Ident, ImportDecl, ImportNamedSpecifier, ImportPhase,
    ImportSpecifier, MemberExpr, MemberProp, Module, ModuleDecl, ModuleItem, ObjectLit, ParenExpr,
    Pat, PropOrSpread, SpreadElement, Stmt, Str, VarDecl, VarDeclKind, VarDeclarator,
};

pub struct JsCodegen<'a> {
    pub module: &'a semantic::ModuleContext,
    /// Counter for generating unique wildcard names
    wildcard_counter: Cell<u32>,
    /// Counter for generating unique try variable names (for ? operator)
    try_counter: Cell<u32>,
    /// Tracks which @mirror/typescript shim types are used
    shim_tracker: ShimTracker,
    /// Comments to be attached to generated code
    comments: SingleThreadedComments,
    /// Counter for generating unique positions for comments
    comment_pos_counter: Cell<u32>,
    /// Tracks which namespace variables have been declared (to avoid duplicates)
    declared_namespaces: RefCell<HashSet<String>>,
}

impl<'a> JsCodegen<'a> {
    pub fn new(module: &'a semantic::ModuleContext) -> Self {
        Self {
            module,
            wildcard_counter: Cell::new(0),
            try_counter: Cell::new(0),
            shim_tracker: ShimTracker::new(),
            comments: SingleThreadedComments::default(),
            comment_pos_counter: Cell::new(1),
            declared_namespaces: RefCell::new(HashSet::new()),
        }
    }

    /// Get a unique byte position for attaching comments
    pub fn next_comment_pos(&self) -> BytePos {
        let pos = self.comment_pos_counter.get();
        self.comment_pos_counter.set(pos + 1);
        BytePos(pos)
    }

    /// Attach a JSDoc comment as a leading comment at the given position
    pub fn attach_jsdoc(&self, pos: BytePos, lines: Vec<String>) {
        if lines.is_empty() {
            return;
        }
        let content = format!("*\n * {}\n ", lines.join("\n * "));
        self.comments.add_leading(
            pos,
            Comment {
                kind: CommentKind::Block,
                span: DUMMY_SP,
                text: content.into(),
            },
        );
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
                .map(|s| s.as_str())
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
                    .all(|v| matches!(v, crate::registry::EnumVariant::Unit));
            }
        }
        // If we can't find the enum, assume it's complex to be safe
        false
    }

    /// Generate import statements from the module's use declarations.
    ///
    /// Converts Rust `use` statements to JavaScript imports.
    /// Only generates imports for external modules (not `crate::` paths).
    fn generate_imports(&self) -> Vec<ModuleItem> {
        let mut imports = Vec::new();

        for resolved_import in &self.module.imports {
            // Skip glob imports and internal crate imports
            if resolved_import.is_glob {
                continue;
            }
            if resolved_import.path.first().map(|s| s.as_str()) == Some("crate") {
                continue;
            }

            // Skip std/core imports since they don't map to JS modules
            let first = resolved_import.path.first().map(|s| s.as_str());
            if first == Some("std") || first == Some("core") || first == Some("alloc") {
                continue;
            }

            // Skip web API imports from mirror library - these are JS globals
            // e.g., mirror::web_api::document, mirror::web_api::console, etc.
            if first == Some("mirror") {
                // Check if this is a web API global (document, window, console, etc.)
                let is_web_api_global = resolved_import.path.len() >= 3
                    && resolved_import.path.get(1).map(|s| s.as_str()) == Some("web_api")
                    && matches!(
                        resolved_import.path.get(2).map(|s| s.as_str()),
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
            if resolved_import.path.len() >= 2 {
                let module_path = resolved_import.path[..resolved_import.path.len() - 1].join("/");

                let import = ModuleItem::ModuleDecl(ModuleDecl::Import(ImportDecl {
                    span: DUMMY_SP,
                    specifiers: vec![ImportSpecifier::Named(ImportNamedSpecifier {
                        span: DUMMY_SP,
                        local: Ident::new(
                            resolved_import.local_name.clone().into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        ),
                        imported: None, // Same name
                        is_type_only: false,
                    })],
                    src: Box::new(Str {
                        span: DUMMY_SP,
                        value: module_path.into(),
                        raw: None,
                    }),
                    type_only: false,
                    with: None,
                    phase: ImportPhase::Evaluation,
                }));

                imports.push(import);
            }
        }

        imports
    }

    /// Generate module with JSDoc comments for JavaScript output
    pub fn generate_with_comments(self) -> (Module, SingleThreadedComments) {
        let module = self.generate();
        (module, self.comments)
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
        functions: Vec<(String, Function)>,
        jsdoc_comment: Option<BytePos>,
    ) -> Vec<ModuleItem> {
        use swc_core::common::Span;

        let mut items = Vec::new();
        let ns_ident = Ident::new(name.into(), DUMMY_SP, SyntaxContext::empty());

        // Only emit `var TypeName = {};` if this namespace hasn't been declared yet
        let already_declared = self.declared_namespaces.borrow().contains(name);
        if !already_declared {
            self.declared_namespaces
                .borrow_mut()
                .insert(name.to_string());

            let span = jsdoc_comment
                .map(|pos| Span::new(pos, pos))
                .unwrap_or(DUMMY_SP);
            let var_decl = ModuleItem::Stmt(Stmt::Decl(Decl::Var(Box::new(VarDecl {
                span,
                kind: VarDeclKind::Var,
                declare: false,
                decls: vec![VarDeclarator {
                    span: DUMMY_SP,
                    name: Pat::Ident(swc_core::ecma::ast::BindingIdent {
                        id: ns_ident.clone(),
                        type_ann: None,
                    }),
                    // Initialize directly with {} to avoid use-before-declaration
                    init: Some(Box::new(Expr::Object(ObjectLit {
                        span: DUMMY_SP,
                        props: vec![],
                    }))),
                    definite: false,
                }],
                ctxt: SyntaxContext::empty(),
            }))));
            items.push(var_decl);
        }

        if functions.is_empty() {
            return items;
        }

        // Build IIFE body: TypeName.methodName = function(...) { ... };
        let mut iife_stmts = Vec::new();
        for (method_name, func) in functions {
            // TypeName.methodName = (...) => { ... }
            let arrow = ArrowExpr {
                span: func.span,
                params: func.params.into_iter().map(|p| p.pat).collect(),
                body: Box::new(BlockStmtOrExpr::BlockStmt(func.body.unwrap_or_default())),
                is_async: func.is_async,
                is_generator: func.is_generator,
                type_params: None,
                return_type: None,
                ctxt: SyntaxContext::empty(),
            };
            let assign = Stmt::Expr(ExprStmt {
                span: DUMMY_SP,
                expr: Box::new(Expr::Assign(AssignExpr {
                    span: DUMMY_SP,
                    op: AssignOp::Assign,
                    left: swc_core::ecma::ast::AssignTarget::Simple(
                        swc_core::ecma::ast::SimpleAssignTarget::Member(MemberExpr {
                            span: DUMMY_SP,
                            obj: Box::new(Expr::Ident(ns_ident.clone())),
                            prop: MemberProp::Ident(swc_core::ecma::ast::IdentName::new(
                                method_name.into(),
                                DUMMY_SP,
                            )),
                        }),
                    ),
                    right: Box::new(Expr::Arrow(arrow)),
                })),
            });
            iife_stmts.push(assign);
        }

        // ((TypeName) => { ... })(TypeName)
        let param_ident = Ident::new(name.into(), DUMMY_SP, SyntaxContext::empty());
        let iife_arrow = ArrowExpr {
            span: DUMMY_SP,
            params: vec![Pat::Ident(swc_core::ecma::ast::BindingIdent {
                id: param_ident,
                type_ann: None,
            })],
            body: Box::new(BlockStmtOrExpr::BlockStmt(BlockStmt {
                span: DUMMY_SP,
                stmts: iife_stmts,
                ctxt: SyntaxContext::empty(),
            })),
            is_async: false,
            is_generator: false,
            type_params: None,
            return_type: None,
            ctxt: SyntaxContext::empty(),
        };
        let iife = Expr::Call(CallExpr {
            span: DUMMY_SP,
            callee: Callee::Expr(Box::new(Expr::Paren(ParenExpr {
                span: DUMMY_SP,
                expr: Box::new(Expr::Arrow(iife_arrow)),
            }))),
            args: vec![ExprOrSpread {
                spread: None,
                // Just pass TypeName (already initialized above)
                expr: Box::new(Expr::Ident(ns_ident.clone())),
            }],
            type_args: None,
            ctxt: SyntaxContext::empty(),
        });

        items.push(ModuleItem::Stmt(Stmt::Expr(ExprStmt {
            span: DUMMY_SP,
            expr: Box::new(iife),
        })));

        // Add export { TypeName } for ES modules - only if not already exported
        // (multiple impl blocks for the same type should only export once)
        if !already_declared {
            items.push(ModuleItem::ModuleDecl(ModuleDecl::ExportNamed(
                swc_core::ecma::ast::NamedExport {
                    span: DUMMY_SP,
                    specifiers: vec![swc_core::ecma::ast::ExportSpecifier::Named(
                        swc_core::ecma::ast::ExportNamedSpecifier {
                            span: DUMMY_SP,
                            orig: swc_core::ecma::ast::ModuleExportName::Ident(ns_ident.clone()),
                            exported: None,
                            is_type_only: false,
                        },
                    )],
                    src: None,
                    type_only: false,
                    with: None,
                },
            )));
        }

        items
    }

    /// Generate import statement for @mirror/typescript shim types
    fn generate_shim_import(&self) -> ModuleItem {
        let specifiers: Vec<ImportSpecifier> = self
            .shim_tracker
            .get_used_types()
            .into_iter()
            .map(|name| {
                ImportSpecifier::Named(ImportNamedSpecifier {
                    span: DUMMY_SP,
                    local: Ident::new(name.into(), DUMMY_SP, SyntaxContext::empty()),
                    imported: None,
                    is_type_only: false,
                })
            })
            .collect();

        ModuleItem::ModuleDecl(ModuleDecl::Import(ImportDecl {
            span: DUMMY_SP,
            specifiers,
            src: Box::new(Str {
                span: DUMMY_SP,
                value: "@mirror/typescript".into(),
                raw: None,
            }),
            type_only: false,
            with: None,
            phase: ImportPhase::Evaluation,
        }))
    }
}

// =============================================================================
// Codegen Trait Implementation
// =============================================================================

impl<'a> Codegen for JsCodegen<'a> {
    type Output = Module;
    type ItemOutput = Vec<ModuleItem>;
    type ExprOutput = Expr;
    type TypeOutput = String; // JS uses JSDoc comments, not inline types
    type PatternOutput = Pat;
    type BlockOutput = BlockStmt;

    fn module(&self) -> &ModuleContext {
        self.module
    }

    fn generate(&self) -> Module {
        let mut body = Vec::new();

        // Generate import statements from module.imports (use statements)
        for import_stmt in self.generate_imports() {
            body.push(import_stmt);
        }

        for item in &self.module.items {
            if let Some(module_items) = self.generate_item(item) {
                body.extend(module_items);
            }
        }

        // Prepend import statement if any shim types were used
        if self.shim_tracker.has_any_used() {
            let import = self.generate_shim_import();
            body.insert(0, import);
        }

        Module {
            span: DUMMY_SP,
            body,
            shebang: None,
        }
    }

    fn generate_item(&self, item: &ResolvedItem) -> Option<Vec<ModuleItem>> {
        match item {
            ResolvedItem::Function { id, body } => self.generate_function(*id, body),
            ResolvedItem::Struct { id } => self.generate_struct(*id),
            ResolvedItem::Enum { id } => self.generate_enum(*id),
            ResolvedItem::Impl { type_id, items, .. } => self.generate_impl(*type_id, items),
            ResolvedItem::Const { name, value, .. } => self.generate_const(name, value),
            ResolvedItem::Module { id, items } => self.generate_module_item(*id, items),
            ResolvedItem::Static { id } => self.generate_static(*id),
            ResolvedItem::TypeAlias { id } => self.generate_type_alias(*id),
            ResolvedItem::Trait { id } => self.generate_trait(*id),
            ResolvedItem::ExternCrate { id } => self.generate_extern_crate(*id),
            ResolvedItem::TraitAlias { id } => self.generate_trait_alias(*id),
            ResolvedItem::Union { id } => self.generate_union(*id),
            ResolvedItem::ForeignModule { id } => self.generate_foreign_module(*id),
            ResolvedItem::WasmBindgenModule { id } => self.generate_wasm_bindgen_module(*id),
            ResolvedItem::Use { .. } | ResolvedItem::Unknown { .. } => None,
        }
    }

    fn generate_function(&self, id: SymbolId, body: &ResolvedBlock) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_function(self, id, body)
    }

    fn generate_struct(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_struct(self, id)
    }

    fn generate_enum(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_enum(self, id)
    }

    fn generate_impl(&self, type_id: SymbolId, items: &[ResolvedItem]) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_impl(self, type_id, items)
    }

    fn generate_trait(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_trait(self, id)
    }

    fn generate_const(&self, name: &str, value: &ResolvedExpression) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_const(self, name, value)
    }

    fn generate_type_alias(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_type_alias(self, id)
    }

    fn generate_static(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_static(self, id)
    }

    fn generate_module_item(
        &self,
        id: SymbolId,
        items: &[ResolvedItem],
    ) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_module(self, id, items)
    }

    fn generate_extern_crate(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_extern_crate(self, id)
    }

    fn generate_trait_alias(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_trait_alias(self, id)
    }

    fn generate_union(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_union(self, id)
    }

    fn generate_foreign_module(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_foreign_module(self, id)
    }

    fn generate_wasm_bindgen_module(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        JsCodegen::generate_wasm_bindgen_module(self, id)
    }

    fn compile_expr(&self, expr: &ResolvedExpression) -> Expr {
        match &expr.kind {
            ResolvedExpressionKind::Literal(lit) => {
                self.compile_literal(lit, Some(&expr.resolved_type))
            }
            ResolvedExpressionKind::Variable(id) => {
                if let Some(info) = self.module.symbol_table.get(*id) {
                    match info {
                        SymbolInfo::Variable { name, .. } => {
                            // Preserve SCREAMING_SNAKE_CASE for constants
                            let ts_name = if name
                                .chars()
                                .all(|c| c.is_uppercase() || c == '_' || c.is_numeric())
                            {
                                name.clone()
                            } else {
                                name.to_case(Case::Camel)
                            };
                            Expr::Ident(Ident::new(
                                ts_name.into(),
                                DUMMY_SP,
                                SyntaxContext::empty(),
                            ))
                        }
                        SymbolInfo::Function { name, .. } => Expr::Ident(Ident::new(
                            name.to_case(Case::Camel).into(),
                            DUMMY_SP,
                            SyntaxContext::empty(),
                        )),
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
                            Expr::Object(ObjectLit {
                                span: DUMMY_SP,
                                props: vec![PropOrSpread::Spread(SpreadElement {
                                    dot3_token: DUMMY_SP,
                                    expr: Box::new(inner_expr),
                                })],
                            })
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

    fn compile_type(&self, _ty: &ResolvedType) -> String {
        // JavaScript doesn't have inline types - uses JSDoc comments instead
        String::new()
    }

    fn compile_pattern(&self, pattern: &ResolvedPattern) -> Pat {
        JsCodegen::compile_pattern(self, pattern)
    }

    fn compile_block(&self, block: &ResolvedBlock) -> BlockStmt {
        JsCodegen::compile_block(self, block)
    }

    fn compile_statement(&self, stmt: &ResolvedStatement) -> BlockStmt {
        BlockStmt {
            span: DUMMY_SP,
            stmts: self.compile_stmt(stmt),
            ctxt: SyntaxContext::empty(),
        }
    }
}
