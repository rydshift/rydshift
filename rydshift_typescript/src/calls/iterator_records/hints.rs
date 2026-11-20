//! The impl's own `next` and `size_hint` in an `Iterator` record.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::item::Function;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::records::RecordParameter;

impl<'a> TsCodegen<'_, 'a> {
    /// `next(iterator)` or `sizeHint(iterator)` of a record: the impl's own, `callee`, which one
    /// that tracks its caller is handed where the standard library calls it, after the `layouts`
    /// layouts it is handed, none where a generic impl's factory holds them.
    pub(super) fn located_member(
        &self,
        self_ty: &Type,
        callee: JsExpression<'a>,
        function: &Function,
        layouts: usize,
        span: SpanId,
    ) -> JsExpression<'a> {
        if !function.caller.tracks() {
            return self.iterator_member(self_ty, |iterator| self.js.call(callee, [iterator]));
        }
        let iterator = RecordParameter::Iterator.as_str();
        let at = JsParam {
            optional: true,
            ..self.caller_param()
        };
        let arguments = [self.js.ident(iterator)]
            .into_iter()
            .chain((0..layouts).map(|_| self.js.undefined()))
            // Or, where none is handed, the method's definition, as Rust's shim hands.
            .chain([self
                .forwarded_caller(function, true, span)
                .unwrap_or_else(|| self.js.ident(&at.name))]);
        let call = self.js.call(callee, arguments);
        self.js.arrow_expr(
            vec![
                JsParam {
                    name: iterator.to_string(),
                    ty: Some(self.compile_type(self_ty)),
                    optional: false,
                },
                at,
            ],
            call,
        )
    }
}
