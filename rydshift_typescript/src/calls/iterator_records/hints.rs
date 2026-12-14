//! The impl's own `next` and `size_hint` in an `Iterator` record.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::TraitId;
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdTrait;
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
        let (iterator, stepped) = self.iterator_receiver(self_ty, function);
        if !function.caller.tracks() {
            let call = self.js.call(callee, [stepped]);
            return self.js.arrow_expr(vec![iterator], call);
        }
        let at = JsParam {
            optional: true,
            ..self.caller_param()
        };
        let arguments = [stepped]
            .into_iter()
            .chain((0..layouts).map(|_| self.js.undefined()))
            // Or, where none is handed, the method's definition, as Rust's shim hands.
            .chain([self
                .forwarded_caller(function, true, span)
                .unwrap_or_else(|| self.js.ident(&at.name))]);
        let call = self.js.call(callee, arguments);
        self.js.arrow_expr(vec![iterator, at], call)
    }

    /// The first parameter of a member of an `Iterator` record of `self_ty`, and what `function`,
    /// the impl's, takes of it.
    pub(super) fn iterator_receiver(
        &self,
        self_ty: &Type,
        function: &Function,
    ) -> (JsParam<'a>, JsExpression<'a>) {
        let iterator = RecordParameter::Iterator.as_str();
        let stepped = self.js.ident(iterator);
        let lent = function
            .parameter_types()
            .first()
            .and_then(|receiver| self.lent_receiver(TraitId::Std(StdTrait::Iterator), receiver));
        let (ty, stepped) = match lent {
            Some(how) => (
                self.lent_parameter_type(self_ty),
                self.lent_argument(how, stepped),
            ),
            None => (self.compile_type(self_ty), stepped),
        };
        (
            JsParam {
                name: iterator.to_string(),
                ty: Some(ty),
                optional: false,
            },
            stepped,
        )
    }
}
