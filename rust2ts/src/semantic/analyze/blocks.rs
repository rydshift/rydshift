use crate::semantic::{ResolvedBlock, ResolvedStatement, ResolvedType, SemanticAnalyzer};
use syn;

impl<'a, 'id> SemanticAnalyzer<'a, 'id> {
    pub(crate) fn analyze_block(&mut self, block: &syn::Block) -> ResolvedBlock<'id> {
        let mut statements = Vec::new();
        let mut tail_expression = None;

        // Create a new scope for the block
        let mut block_scope = self.current_scope.new_child();
        std::mem::swap(&mut self.current_scope, &mut block_scope);

        let stmt_count = block.stmts.len();
        for (idx, stmt) in block.stmts.iter().enumerate() {
            let is_last = idx == stmt_count - 1;

            match stmt {
                syn::Stmt::Local(local) => {
                    // let binding
                    let resolved = self.analyze_local(local);
                    statements.push(resolved);
                }
                syn::Stmt::Item(item) => {
                    // inner item
                    let resolved_item = self.analyze_item(item);
                    statements.push(ResolvedStatement::Item(resolved_item));
                }
                syn::Stmt::Expr(expr, semi) => {
                    let resolved_expr = self.analyze_expr(expr);
                    if semi.is_some() {
                        // Expression statement with semicolon
                        statements.push(ResolvedStatement::Expression(Box::new(resolved_expr)));
                    } else if is_last {
                        // This is the tail expression (last expr without semicolon)
                        tail_expression = Some(Box::new(resolved_expr));
                    } else {
                        // Expr without semi in middle - treat as statement
                        statements.push(ResolvedStatement::Expression(Box::new(resolved_expr)));
                    }
                }
                syn::Stmt::Macro(_) => {
                    // Ignore macros for now
                }
            }
        }

        std::mem::swap(&mut self.current_scope, &mut block_scope);

        ResolvedBlock {
            statements,
            tail_expression,
        }
    }

    /// Analyze a local (let) statement
    fn analyze_local(&mut self, local: &syn::Local) -> ResolvedStatement<'id> {
        // Analyze the pattern - this creates the variable in the symbol table
        let pattern = self.analyze_pattern(&local.pat);

        // Analyze the initializer expression if present
        let initializer = local.init.as_ref().map(|init| {
            Box::new(self.analyze_expr(&init.expr))
        });

        // Get the type from the initializer, or use Unknown
        let resolved_type = initializer
            .as_ref()
            .map(|e| e.resolved_type.clone())
            .unwrap_or(ResolvedType::Unknown);

        ResolvedStatement::Let {
            pattern,
            resolved_type,
            initializer,
        }
    }
}
