use super::TsCodegen;
use crate::codegen::Codegen;
use crate::semantic::ResolvedExpression;
use oxc_ast::ast::{Expression, ObjectPropertyKind, PropertyKey, PropertyKind};
use oxc_span::SPAN;

impl<'a> TsCodegen<'a> {
    /// Compile prelude enum variants (Some, None, Ok, Err).
    pub(crate) fn compile_prelude_enum_variant(
        &self,
        enum_name: &str,
        variant_name: &str,
        args: &[ResolvedExpression],
    ) -> Expression<'a> {
        match (enum_name, variant_name) {
            ("Option", "Some") => args
                .first()
                .map_or_else(|| self.undefined_expr(), |arg| self.compile_expr(arg)),
            ("Option", "None") => Expression::new_null_literal(SPAN, self),
            ("Result", "Ok") => self.make_ok_result(
                args.first()
                    .map_or_else(|| self.undefined_expr(), |arg| self.compile_expr(arg)),
            ),
            ("Result", "Err") => {
                let error_expression = args
                    .first()
                    .map_or_else(|| self.undefined_expr(), |arg| self.compile_expr(arg));
                self.as_const(Expression::new_object_expression(
                    SPAN,
                    [
                        ObjectPropertyKind::new_object_property(
                            SPAN,
                            PropertyKind::Init,
                            PropertyKey::new_static_identifier(SPAN, "ok", self),
                            Expression::new_boolean_literal(SPAN, false, self),
                            false,
                            false,
                            false,
                            self,
                        ),
                        ObjectPropertyKind::new_object_property(
                            SPAN,
                            PropertyKind::Init,
                            PropertyKey::new_static_identifier(SPAN, "error", self),
                            error_expression,
                            false,
                            false,
                            false,
                            self,
                        ),
                    ],
                    self,
                ))
            }
            _ => self.undefined_expr(),
        }
    }
}
