//! What the codec of a stepped iterator in a worker's message is handed of the items it yields:
//! their codec, drop and clone, and the adapter whose sources yield other items, or that the
//! runtime holds as a class of its own, that may be among the iterators yielding them, each handed
//! the same of its sources' items (`stepped_sources.rs`).

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::crossing::{Crossing as IntegerCrossing, CrossingStep, IntegerSite};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::island::IslandMember;
use super::wire::Crossing;

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime's `items` of a stepped iterator yielding `item` that is one of the iterators
    /// `sources`, from the records the message's `proofs` keep.
    pub(super) fn stepped_items(
        &self,
        item: &Type,
        sources: &[&Type],
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut adapted = Vec::new();
        for source in sources {
            self.adapted_by(source, item, proofs, span, &mut adapted);
        }
        self.js.call(
            self.island_member(IslandMember::Items),
            [
                self.crossing_wire(item, Crossing::Message(proofs), span),
                self.drop_function(item)
                    .unwrap_or_else(|| self.js.undefined()),
                self.kept_record(proofs, StdTrait::Clone, item, span),
                self.js.array(adapted),
            ],
        )
    }

    /// What makes a pair the runtime counts, its count a `usize`, the pair the crate holds.
    pub(super) fn counted_crossing(&self, span: SpanId) -> JsExpression<'a> {
        let site = IntegerSite {
            steps: vec![CrossingStep::Field { index: 0, of: 2 }],
            int: IntType::Usize,
        };
        self.crossing_function(|held| {
            self.crossed(held, &[&site], 0, IntegerCrossing::OutOfRuntime, span)
        })
    }
}
