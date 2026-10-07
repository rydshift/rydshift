use super::TsCodegen;
use crate::codegen::Codegen;
use crate::codegen::typescript::types::TypeCompiler;
use crate::registry::{ResolvedType, SymbolInfo};
use crate::semantic::{ResolvedExpression, ResolvedPattern};
use oxc_allocator::{ArenaVec, GetAllocator};
use oxc_ast::ast::{
    ArrowFunctionBody, Expression, FormalParameter, FormalParameterKind, FormalParameters,
    TSTypeAnnotation,
};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    pub(crate) fn compile_closure(
        &self,
        params: &[ResolvedPattern],
        body: &ResolvedExpression,
    ) -> Expression<'a> {
        let type_compiler = TypeCompiler::with_shim_tracker(self.allocator(), self.shim_tracker());
        let compiled_params: ArenaVec<'a, FormalParameter<'a>> = ArenaVec::from_iter_in(
            params.iter().map(|param| {
                let type_annotation = if let ResolvedPattern::Identifier { id, .. } = param
                    && let Some(SymbolInfo::Variable { ty, .. }) = self.module.symbol_table.get(*id)
                    && !matches!(ty, ResolvedType::Unknown)
                {
                    Some(TSTypeAnnotation::boxed(
                        SPAN,
                        type_compiler.compile(ty),
                        self,
                    ))
                } else {
                    self.pattern_type_annotation(param)
                };
                FormalParameter::new(
                    SPAN,
                    [],
                    self.compile_pattern_with_type(param, &type_compiler),
                    type_annotation,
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
