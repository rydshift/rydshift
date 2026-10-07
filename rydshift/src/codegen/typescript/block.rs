use crate::codegen::Codegen;
use crate::semantic::ResolvedBlock;
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    Argument, ArrowFunctionBody, Expression, FormalParameterKind, FormalParameters, Statement,
};
use oxc_span::SPAN;

use super::TsCodegen;

impl<'a> TsCodegen<'a> {
    /// Compile a block into its statements. Callers choose the surrounding block node.
    pub(crate) fn compile_block(&self, block: &ResolvedBlock) -> ArenaVec<'a, Statement<'a>> {
        self.compile_block_stmts(block)
    }

    pub(crate) fn compile_block_value(&self, block: &ResolvedBlock) -> Expression<'a> {
        if !block.statements.is_empty() {
            let mut statements = ArenaVec::from_iter_in(
                block
                    .statements
                    .iter()
                    .flat_map(|statement| self.compile_statement(statement)),
                self,
            );

            if let Some(tail) = &block.tail_expression {
                statements.push(Statement::new_return_statement(
                    SPAN,
                    Some(self.compile_expr(tail)),
                    self,
                ));
            }

            let arrow = Expression::new_arrow_function_expression(
                SPAN,
                false,
                None,
                FormalParameters::boxed(
                    SPAN,
                    FormalParameterKind::ArrowFormalParameters,
                    [],
                    None,
                    self,
                ),
                None,
                ArrowFunctionBody::new_function_body(SPAN, [], statements, self),
                self,
            );
            Expression::new_call_expression(
                SPAN,
                arrow,
                None,
                ArenaVec::<Argument<'a>>::new_in(self),
                false,
                self,
            )
        } else if let Some(tail) = &block.tail_expression {
            self.compile_expr(tail)
        } else {
            self.undefined_expr()
        }
    }
}
