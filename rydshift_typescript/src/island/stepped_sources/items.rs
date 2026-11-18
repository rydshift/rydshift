//! The `Items` of the source an adapter of a stepped iterator steps.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::wire::Crossing;

impl<'a> TsCodegen<'_, 'a> {
    /// The `Items` of iterators yielding `item` that may be the iterator `source`.
    pub(super) fn source_items(
        &self,
        item: &Type,
        source: Option<&Type>,
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let sources: Vec<&Type> = source.into_iter().collect();
        self.stepped_items(item, &sources, proofs, span)
    }

    /// The `Items` of the source of an adapter that names what its source yields, `named`.
    pub(super) fn source_items_named(
        &self,
        named: Option<&Type>,
        source: Option<&Type>,
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        match named {
            Some(item) => self.source_items(item, source, proofs, span),
            None => self.uncrossed(
                span,
                Crossing::Message(proofs),
                "an adapter without what its source yields",
            ),
        }
    }
}
