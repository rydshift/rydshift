pub mod block;
pub mod expressions;
pub mod items;
pub mod pattern;
pub mod shim_tracker;
pub mod statements;
pub mod types;

use crate::codegen::Codegen;
use crate::registry::{ResolvedType, SymbolId, SymbolInfo};
use crate::semantic::{
    self, ModuleContext, ResolvedBlock, ResolvedExpression, ResolvedExpressionKind, ResolvedItem,
    ResolvedPattern, ResolvedStatement,
};
use convert_case::{Case, Casing};
use shim_tracker::ShimTracker;
use std::cell::Cell;
use std::path::{Path, PathBuf};
use swc_core::common::comments::{Comment, CommentKind, Comments, SingleThreadedComments};
use swc_core::common::{BytePos, DUMMY_SP, SyntaxContext};
use swc_core::ecma::ast::{
    AwaitExpr, BlockStmt, Expr, Ident, ImportDecl, ImportNamedSpecifier, ImportPhase,
    ImportSpecifier, Module, ModuleDecl, ModuleItem, ObjectLit, Pat, PropOrSpread, Str,
};
use types::TypeCompiler;

pub struct TsCodegen<'a> {
    pub module: &'a semantic::ModuleContext,
    /// Counter for generating unique wildcard names
    wildcard_counter: Cell<u32>,
    /// Counter for generating unique try variable names (for ? operator)
    try_counter: Cell<u32>,
    /// Tracks which @mirror/typescript shim types are used
    shim_tracker: ShimTracker,
    /// Comments to attach to the output
    comments: SingleThreadedComments,
    /// Counter for unique comment positions
    comment_pos_counter: Cell<u32>,
}

impl<'a> TsCodegen<'a> {
    pub fn new(module: &'a semantic::ModuleContext) -> Self {
        Self {
            module,
            wildcard_counter: Cell::new(0),
            try_counter: Cell::new(0),
            shim_tracker: ShimTracker::new(),
            comments: SingleThreadedComments::default(),
            comment_pos_counter: Cell::new(1),
        }
    }

    /// Get a reference to the shim tracker
    pub fn shim_tracker(&self) -> &ShimTracker {
        &self.shim_tracker
    }

    /// Get a unique byte position for attaching comments
    pub fn next_comment_pos(&self) -> BytePos {
        let pos = self.comment_pos_counter.get();
        self.comment_pos_counter.set(pos + 1);
        BytePos(pos)
    }

    /// Attach a line comment as a leading comment at the given position
    pub fn attach_comment(&self, pos: BytePos, text: String) {
        if text.is_empty() {
            return;
        }
        self.comments.add_leading(
            pos,
            Comment {
                kind: CommentKind::Line,
                span: DUMMY_SP,
                text: format!(" {}", text).into(),
            },
        );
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
    /// - `["crate"]` → `base_dir/index.ts`
    /// - `["crate", "utils"]` → `base_dir/utils.ts`
    /// - `["crate", "utils", "helpers"]` → `base_dir/utils/helpers.ts`
    pub fn output_path(&self, base_dir: &Path) -> PathBuf {
        let path_segments: Vec<_> = self.module.path.iter().skip(1).collect(); // Skip "crate"
        if path_segments.is_empty() {
            base_dir.join("index.ts")
        } else {
            let path_str = path_segments
                .iter()
                .map(|s| s.as_str())
                .collect::<Vec<_>>()
                .join("/");
            base_dir.join(path_str).with_extension("ts")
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
    /// Converts Rust `use` statements to JavaScript/TypeScript imports.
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

impl<'a> Codegen for TsCodegen<'a> {
    type Output = Module;
    type ItemOutput = Vec<ModuleItem>;
    type ExprOutput = Expr;
    type TypeOutput = swc_core::ecma::ast::TsType;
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
        TsCodegen::generate_function(self, id, body)
    }

    fn generate_struct(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_struct(self, id)
    }

    fn generate_enum(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_enum(self, id)
    }

    fn generate_impl(&self, type_id: SymbolId, items: &[ResolvedItem]) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_impl(self, type_id, items)
    }

    fn generate_trait(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_trait(self, id)
    }

    fn generate_const(&self, name: &str, value: &ResolvedExpression) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_const(self, name, value)
    }

    fn generate_type_alias(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_type_alias(self, id)
    }

    fn generate_static(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_static(self, id)
    }

    fn generate_module_item(
        &self,
        id: SymbolId,
        items: &[ResolvedItem],
    ) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_module(self, id, items)
    }

    fn generate_extern_crate(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_extern_crate(self, id)
    }

    fn generate_trait_alias(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_trait_alias(self, id)
    }

    fn generate_union(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_union(self, id)
    }

    fn generate_foreign_module(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_foreign_module(self, id)
    }

    fn generate_wasm_bindgen_module(&self, id: SymbolId) -> Option<Vec<ModuleItem>> {
        TsCodegen::generate_wasm_bindgen_module(self, id)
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
            } => self.compile_closure(params, body),
            ResolvedExpressionKind::Reference { expression, .. } => self.compile_expr(expression),
            ResolvedExpressionKind::Dereference { inner, semantics } => {
                use crate::registry::DereferenceSemantics;
                match semantics {
                    DereferenceSemantics::Move => self.compile_expr(inner),
                    DereferenceSemantics::Copy => {
                        let inner_expr = self.compile_expr(inner);
                        Expr::Object(ObjectLit {
                            span: DUMMY_SP,
                            props: vec![PropOrSpread::Spread(swc_core::ecma::ast::SpreadElement {
                                dot3_token: DUMMY_SP,
                                expr: Box::new(inner_expr),
                            })],
                        })
                    }
                }
            }
            ResolvedExpressionKind::Cast { expression, .. } => self.compile_expr(expression),
            ResolvedExpressionKind::Return(expr) => {
                if let Some(ret_expr) = expr {
                    self.compile_expr(ret_expr)
                } else {
                    self.undefined_expr()
                }
            }
            ResolvedExpressionKind::Break(_) | ResolvedExpressionKind::Continue => {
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
            ResolvedExpressionKind::Await(inner) => Expr::Await(AwaitExpr {
                span: DUMMY_SP,
                arg: Box::new(self.compile_expr(inner)),
            }),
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

    fn compile_type(&self, ty: &ResolvedType) -> swc_core::ecma::ast::TsType {
        TypeCompiler::with_shim_tracker(self.shim_tracker()).compile(ty)
    }

    fn compile_pattern(&self, pattern: &ResolvedPattern) -> Pat {
        TsCodegen::compile_pattern(self, pattern)
    }

    fn compile_block(&self, block: &ResolvedBlock) -> BlockStmt {
        BlockStmt {
            span: DUMMY_SP,
            stmts: self.compile_block_stmts(block),
            ctxt: SyntaxContext::empty(),
        }
    }

    fn compile_statement(&self, stmt: &ResolvedStatement) -> BlockStmt {
        BlockStmt {
            span: DUMMY_SP,
            stmts: self.compile_stmt(stmt),
            ctxt: SyntaxContext::empty(),
        }
    }
}

// =============================================================================
// Unit Tests
// =============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::{ModuleId, SymbolTable};
    use crate::semantic::{ModuleContext, ScopeTree};
    use std::path::Path;

    /// Helper to create a minimal ModuleContext for testing
    fn make_test_module(path: Vec<String>) -> ModuleContext {
        ModuleContext {
            id: ModuleId(0),
            name: path.last().cloned().unwrap_or_else(|| "test".to_string()),
            path,
            items: vec![],
            imports: vec![],
            symbol_table: SymbolTable::new(),
            scope_tree: ScopeTree::new(),
        }
    }

    // =========================================================================
    // escape_reserved_word tests
    // =========================================================================

    #[test]
    fn test_escape_reserved_word_new_to_make() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);
        assert_eq!(codegen.escape_reserved_word("new"), "make");
    }

    #[test]
    fn test_escape_reserved_word_keywords() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        // Test various reserved keywords
        assert_eq!(codegen.escape_reserved_word("delete"), "delete_");
        assert_eq!(codegen.escape_reserved_word("typeof"), "typeof_");
        assert_eq!(codegen.escape_reserved_word("void"), "void_");
        assert_eq!(codegen.escape_reserved_word("in"), "in_");
        assert_eq!(codegen.escape_reserved_word("instanceof"), "instanceof_");
        assert_eq!(codegen.escape_reserved_word("this"), "this_");
        assert_eq!(codegen.escape_reserved_word("super"), "super_");
        assert_eq!(codegen.escape_reserved_word("class"), "class_");
        assert_eq!(codegen.escape_reserved_word("extends"), "extends_");
    }

    #[test]
    fn test_escape_reserved_word_var_declarations() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.escape_reserved_word("const"), "const_");
        assert_eq!(codegen.escape_reserved_word("let"), "let_");
        assert_eq!(codegen.escape_reserved_word("var"), "var_");
        assert_eq!(codegen.escape_reserved_word("function"), "function_");
    }

    #[test]
    fn test_escape_reserved_word_control_flow() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.escape_reserved_word("return"), "return_");
        assert_eq!(codegen.escape_reserved_word("if"), "if_");
        assert_eq!(codegen.escape_reserved_word("else"), "else_");
        assert_eq!(codegen.escape_reserved_word("for"), "for_");
        assert_eq!(codegen.escape_reserved_word("while"), "while_");
        assert_eq!(codegen.escape_reserved_word("do"), "do_");
        assert_eq!(codegen.escape_reserved_word("switch"), "switch_");
        assert_eq!(codegen.escape_reserved_word("case"), "case_");
        assert_eq!(codegen.escape_reserved_word("break"), "break_");
        assert_eq!(codegen.escape_reserved_word("continue"), "continue_");
        assert_eq!(codegen.escape_reserved_word("default"), "default_");
    }

    #[test]
    fn test_escape_reserved_word_exception_handling() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.escape_reserved_word("throw"), "throw_");
        assert_eq!(codegen.escape_reserved_word("try"), "try_");
        assert_eq!(codegen.escape_reserved_word("catch"), "catch_");
        assert_eq!(codegen.escape_reserved_word("finally"), "finally_");
    }

    #[test]
    fn test_escape_reserved_word_async_await() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.escape_reserved_word("async"), "async_");
        assert_eq!(codegen.escape_reserved_word("await"), "await_");
        assert_eq!(codegen.escape_reserved_word("yield"), "yield_");
    }

    #[test]
    fn test_escape_reserved_word_module_keywords() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.escape_reserved_word("import"), "import_");
        assert_eq!(codegen.escape_reserved_word("export"), "export_");
    }

    #[test]
    fn test_escape_reserved_word_class_modifiers() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.escape_reserved_word("static"), "static_");
        assert_eq!(codegen.escape_reserved_word("public"), "public_");
        assert_eq!(codegen.escape_reserved_word("private"), "private_");
        assert_eq!(codegen.escape_reserved_word("protected"), "protected_");
        assert_eq!(codegen.escape_reserved_word("implements"), "implements_");
        assert_eq!(codegen.escape_reserved_word("interface"), "interface_");
    }

    #[test]
    fn test_escape_reserved_word_literals() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.escape_reserved_word("null"), "null_");
        assert_eq!(codegen.escape_reserved_word("true"), "true_");
        assert_eq!(codegen.escape_reserved_word("false"), "false_");
        assert_eq!(codegen.escape_reserved_word("undefined"), "undefined_");
    }

    #[test]
    fn test_escape_reserved_word_other() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.escape_reserved_word("enum"), "enum_");
        assert_eq!(codegen.escape_reserved_word("package"), "package_");
        assert_eq!(codegen.escape_reserved_word("debugger"), "debugger_");
        assert_eq!(codegen.escape_reserved_word("with"), "with_");
    }

    #[test]
    fn test_escape_reserved_word_non_reserved() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        // Regular words should pass through unchanged
        assert_eq!(codegen.escape_reserved_word("foo"), "foo");
        assert_eq!(codegen.escape_reserved_word("bar"), "bar");
        assert_eq!(codegen.escape_reserved_word("myFunction"), "myFunction");
        assert_eq!(codegen.escape_reserved_word("_private"), "_private");
        assert_eq!(codegen.escape_reserved_word("$special"), "$special");
    }

    #[test]
    fn test_escape_reserved_word_case_sensitive() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        // Uppercase versions are not reserved
        assert_eq!(codegen.escape_reserved_word("New"), "New");
        assert_eq!(codegen.escape_reserved_word("Delete"), "Delete");
        assert_eq!(codegen.escape_reserved_word("Class"), "Class");
        assert_eq!(codegen.escape_reserved_word("Function"), "Function");
    }

    #[test]
    fn test_escape_reserved_word_similar_but_not_reserved() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        // Words that look similar but aren't reserved
        assert_eq!(codegen.escape_reserved_word("new_value"), "new_value");
        assert_eq!(codegen.escape_reserved_word("delete_item"), "delete_item");
        assert_eq!(codegen.escape_reserved_word("returning"), "returning");
    }

    // =========================================================================
    // unique_wildcard tests
    // =========================================================================

    #[test]
    fn test_unique_wildcard_sequential() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.unique_wildcard(), "_0");
        assert_eq!(codegen.unique_wildcard(), "_1");
        assert_eq!(codegen.unique_wildcard(), "_2");
        assert_eq!(codegen.unique_wildcard(), "_3");
    }

    #[test]
    fn test_unique_wildcard_fresh_codegen() {
        // Each TsCodegen instance starts from 0
        let module = make_test_module(vec!["crate".to_string()]);

        let codegen1 = TsCodegen::new(&module);
        assert_eq!(codegen1.unique_wildcard(), "_0");
        assert_eq!(codegen1.unique_wildcard(), "_1");

        let codegen2 = TsCodegen::new(&module);
        assert_eq!(codegen2.unique_wildcard(), "_0"); // Starts fresh
    }

    // =========================================================================
    // unique_try tests
    // =========================================================================

    #[test]
    fn test_unique_try_sequential() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.unique_try(), "__try0");
        assert_eq!(codegen.unique_try(), "__try1");
        assert_eq!(codegen.unique_try(), "__try2");
        assert_eq!(codegen.unique_try(), "__try3");
    }

    #[test]
    fn test_unique_try_independent_from_wildcard() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        // Both counters are independent
        assert_eq!(codegen.unique_wildcard(), "_0");
        assert_eq!(codegen.unique_try(), "__try0");
        assert_eq!(codegen.unique_wildcard(), "_1");
        assert_eq!(codegen.unique_try(), "__try1");
        assert_eq!(codegen.unique_wildcard(), "_2");
        assert_eq!(codegen.unique_try(), "__try2");
    }

    // =========================================================================
    // output_path tests
    // =========================================================================

    #[test]
    fn test_output_path_crate_root() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);
        let base = Path::new("/out");

        assert_eq!(codegen.output_path(base), PathBuf::from("/out/index.ts"));
    }

    #[test]
    fn test_output_path_single_module() {
        let module = make_test_module(vec!["crate".to_string(), "utils".to_string()]);
        let codegen = TsCodegen::new(&module);
        let base = Path::new("/out");

        assert_eq!(codegen.output_path(base), PathBuf::from("/out/utils.ts"));
    }

    #[test]
    fn test_output_path_nested_module() {
        let module = make_test_module(vec![
            "crate".to_string(),
            "utils".to_string(),
            "helpers".to_string(),
        ]);
        let codegen = TsCodegen::new(&module);
        let base = Path::new("/out");

        assert_eq!(
            codegen.output_path(base),
            PathBuf::from("/out/utils/helpers.ts")
        );
    }

    #[test]
    fn test_output_path_deep_nesting() {
        let module = make_test_module(vec![
            "crate".to_string(),
            "a".to_string(),
            "b".to_string(),
            "c".to_string(),
            "d".to_string(),
        ]);
        let codegen = TsCodegen::new(&module);
        let base = Path::new("/project/dist");

        assert_eq!(
            codegen.output_path(base),
            PathBuf::from("/project/dist/a/b/c/d.ts")
        );
    }

    #[test]
    fn test_output_path_relative_base() {
        let module = make_test_module(vec!["crate".to_string(), "foo".to_string()]);
        let codegen = TsCodegen::new(&module);
        let base = Path::new("./output");

        assert_eq!(codegen.output_path(base), PathBuf::from("./output/foo.ts"));
    }

    // =========================================================================
    // next_comment_pos tests
    // =========================================================================

    #[test]
    fn test_next_comment_pos_increments() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        assert_eq!(codegen.next_comment_pos(), BytePos(1));
        assert_eq!(codegen.next_comment_pos(), BytePos(2));
        assert_eq!(codegen.next_comment_pos(), BytePos(3));
    }

    // =========================================================================
    // shim_tracker tests
    // =========================================================================

    #[test]
    fn test_shim_tracker_access() {
        let module = make_test_module(vec!["crate".to_string()]);
        let codegen = TsCodegen::new(&module);

        // Should start empty
        assert!(!codegen.shim_tracker().has_any_used());
    }
}
