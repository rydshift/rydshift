use super::JsCodegen;
use crate::codegen::Codegen;
use crate::semantic::ResolvedExpression;
use oxc_allocator::ArenaVec;
use oxc_ast::ast::{
    ArrowFunctionBody, Expression, FormalParameter, FormalParameterKind, FormalParameters,
};
use oxc_span::SPAN;

impl<'a> JsCodegen<'a> {
    pub(crate) fn compile_closure(
        &self,
        params: &[crate::semantic::ResolvedPattern],
        body: &ResolvedExpression,
    ) -> Expression<'a> {
        let compiled_params = ArenaVec::from_iter_in(
            params.iter().map(|param| {
                FormalParameter::new(
                    SPAN,
                    [],
                    self.compile_pattern(param),
                    None,
                    None,
                    false,
                    None,
                    false,
                    false,
                    self,
                )
            }),
            self,
        );

        Expression::new_arrow_function_expression(
            SPAN,
            false,
            None,
            FormalParameters::boxed(
                SPAN,
                FormalParameterKind::ArrowFormalParameters,
                compiled_params,
                None,
                self,
            ),
            None,
            ArrowFunctionBody::from(self.compile_expr(body)),
            self,
        )
    }
}
