//! The `clone` of a `Copy` record.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::item::Impl;
use rydshift_ir::symbol::SpanId;

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::records::RecordParameter;

impl<'a> TsCodegen<'_, 'a> {
    /// `clone` of a `Copy` record copies by shape. The impl's bounds are the environment.
    pub(super) fn copy_record_clone(
        &self,
        implementation: &Impl,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let mut copied = None;
        let mut statements = self.collect(|| {
            copied = Some(self.copy_value(
                self.js.ident(RecordParameter::Value.as_str()),
                &implementation.self_ty,
                &implementation.copy_parts,
                span,
            ));
        });
        let Some(copied) = copied else {
            self.error(span, "rydshift: a Copy record has no clone");
            return None;
        };
        statements.push(self.js.ret(Some(copied)));
        Some(self.js.arrow(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(&implementation.self_ty)),
                optional: false,
            }],
            Some(self.compile_type(&implementation.self_ty)),
            statements,
        ))
    }
}
