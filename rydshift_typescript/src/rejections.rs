//! The errors generation reports, each at the Rust it is about.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::symbol::{SpanId, SymbolId};

use crate::TsCodegen;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn error(&self, span: SpanId, message: impl Into<String>) {
        self.failed.set(true);
        self.diagnostics.error(span, message.into());
    }

    pub(crate) fn error_unplaced(&self, message: impl Into<String>) {
        self.failed.set(true);
        self.diagnostics.error_unplaced(message.into());
    }

    /// Where the item `symbol` is declared. An id the IR hands on always names an item, so one
    /// that does not is reported as a defect.
    pub(crate) fn symbol_span(&self, symbol: SymbolId) -> Option<SpanId> {
        let span = self.krate.symbols.get(symbol).map(|declared| declared.span);
        if span.is_none() {
            self.error_unplaced("rydshift: an item the IR names has no symbol");
        }
        span
    }

    pub(crate) fn rejected(&self, span: SpanId, message: impl Into<String>) -> JsExpression<'a> {
        self.error(span, message);
        self.js.undefined()
    }
}
