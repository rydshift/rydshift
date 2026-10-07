use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    ArrowFunctionBody, Expression, FormalParameterKind, FormalParameters, Statement,
};
use oxc_span::SPAN;

use crate::codegen::Codegen;
use crate::semantic::ResolvedBlock;

use super::JsCodegen;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_block(&self, block: &ResolvedBlock) -> ArenaVec<'a, Statement<'a>> {
        self.compile_block_stmts(block)
    }

    pub(crate) fn compile_block_value(&self, block: &ResolvedBlock) -> Expression<'a> {
        if !block.statements.is_empty() {
            let mut statements = ArenaVec::new_in(self);
            for statement in &block.statements {
                statements.extend(self.compile_statement(statement));
            }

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
            Expression::new_call_expression(SPAN, arrow, None, [], false, self)
        } else if let Some(tail) = &block.tail_expression {
            self.compile_expr(tail)
        } else {
            self.undefined_expr()
        }
    }
}
