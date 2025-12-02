//! Statement code generation - translates ResolvedStatement to SWC Stmt

use crate::semantic::{ResolvedBlock, ResolvedStatement, ResolvedType};
use convert_case::{Case, Casing};
use swc_common::{DUMMY_SP, SyntaxContext};
use swc_ecma_ast::{
    Decl, ExprStmt, Ident, Pat, ReturnStmt, Stmt, VarDecl, VarDeclKind, VarDeclarator,
};

use super::Codegen;

impl<'a, 'id> Codegen<'a, 'id> {
    /// Compile a resolved statement into an SWC statement
    pub(crate) fn compile_stmt(&self, stmt: &ResolvedStatement<'id>) -> Vec<Stmt> {
        match stmt {
            ResolvedStatement::Let {
                pattern,
                initializer,
                ..
            } => self.compile_let_stmt(pattern, initializer.as_deref()),
            ResolvedStatement::Expression(expr) => {
                vec![Stmt::Expr(ExprStmt {
                    span: DUMMY_SP,
                    expr: Box::new(self.compile_expr(expr)),
                })]
            }
            ResolvedStatement::Item(_) => {
                // Items are handled separately at the module level
                vec![]
            }
        }
    }

    fn compile_let_stmt(
        &self,
        pattern: &crate::semantic::ResolvedPattern<'id>,
        initializer: Option<&crate::semantic::ResolvedExpression<'id>>,
    ) -> Vec<Stmt> {
        let pat = self.compile_pattern(pattern);
        let init = initializer.map(|e| Box::new(self.compile_expr(e)));

        // Use `const` for immutable bindings, `let` for mutable
        // Rust: `let x` -> TS: `const x`
        // Rust: `let mut x` -> TS: `let x`
        let kind = if self.is_pattern_mutable(pattern) {
            VarDeclKind::Let
        } else {
            VarDeclKind::Const
        };

        vec![Stmt::Decl(Decl::Var(Box::new(VarDecl {
            span: DUMMY_SP,
            kind,
            declare: false,
            decls: vec![VarDeclarator {
                span: DUMMY_SP,
                name: pat,
                init,
                definite: false,
            }],
            ctxt: SyntaxContext::empty(),
        })))]
    }

    /// Check if a pattern contains any mutable bindings
    fn is_pattern_mutable(&self, pattern: &crate::semantic::ResolvedPattern<'id>) -> bool {
        match pattern {
            crate::semantic::ResolvedPattern::Identifier { is_mut, .. } => *is_mut,
            crate::semantic::ResolvedPattern::Tuple(patterns) => {
                patterns.iter().any(|p| self.is_pattern_mutable(p))
            }
            crate::semantic::ResolvedPattern::Struct { fields, .. } => {
                fields.iter().any(|(_, p)| self.is_pattern_mutable(p))
            }
            crate::semantic::ResolvedPattern::Or(patterns) => {
                patterns.iter().any(|p| self.is_pattern_mutable(p))
            }
            crate::semantic::ResolvedPattern::At { subpattern, .. } => {
                self.is_pattern_mutable(subpattern)
            }
            _ => false,
        }
    }
    /// Compile a block's statements into a vector of SWC statements
    pub(crate) fn compile_block_stmts(&self, block: &ResolvedBlock<'id>) -> Vec<Stmt> {
        let mut stmts: Vec<Stmt> = block
            .statements
            .iter()
            .flat_map(|stmt| self.compile_stmt(stmt))
            .collect();

        // Add the tail expression as a return statement
        if let Some(tail) = &block.tail_expression {
            if tail.resolved_type == ResolvedType::Unit {
                stmts.push(Stmt::Expr(ExprStmt {
                    span: DUMMY_SP,
                    expr: Box::new(self.compile_expr(tail)),
                }));
            } else {
                stmts.push(Stmt::Return(ReturnStmt {
                    span: DUMMY_SP,
                    arg: Some(Box::new(self.compile_expr(tail))),
                }));
            }
        }

        stmts
    }
}