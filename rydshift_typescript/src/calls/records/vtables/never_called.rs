//! The records of a trait object's impls whose methods Rust never calls: each takes the value by
//! value, and an unsized object is none, so each throws where it is called.

use oxc_ast::ast::Expression as JsExpression;

use crate::TsCodegen;
use crate::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// `{ method }` of an operator of a trait object of it, which Rust never calls: an operator
    /// takes its operand by value, and an unsized object is none.
    pub(super) fn unmoved_record(&self, method: TraitMethod) -> JsExpression<'a> {
        self.never_called_record(
            method,
            "rydshift: an operator applied to a trait object, which Rust cannot move",
        )
    }

    /// `{ method }`, which throws `message` where it is called, as Rust never calls it.
    pub(super) fn never_called_record(
        &self,
        method: TraitMethod,
        message: &str,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let thrown = js.throw_stmt(js.construct(js.ident("TypeError"), [js.string(message)]));
        js.object([(
            method.as_str().to_string(),
            js.arrow(Vec::new(), Some(js.ty_never()), vec![thrown]),
        )])
    }
}
