//! What the codec of a stepped iterator in a worker's message is handed of the items it yields:
//! their codec, drop and clone, and the adapters whose sources yield other items that may be
//! among the iterators yielding them, each handed the same of its sources' items.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::crossing::{Crossing as IntegerCrossing, CrossingStep, IntegerSite};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::decisions::IntegerHolding;
use super::super::runtime::island::IslandMember;
use super::wire::Crossing;

impl<'a> TsCodegen<'_, 'a> {
    /// The runtime's `items` of a stepped iterator yielding `item`, from the records the
    /// message's `proofs` keep.
    pub(super) fn stepped_items(
        &self,
        item: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let member = |member: IslandMember, parts: Vec<JsExpression<'a>>| {
            self.js.call(self.island_member(member), parts)
        };
        let proved = |trait_id: StdTrait| {
            proofs.iter().any(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(trait_id)
                    && proof.trait_ref.self_ty == *item
            })
        };
        let mut adapted = Vec::new();
        // A pair is what a zip yields, and with a `usize` first what an enumeration does.
        if let Type::Tuple(parts) = item
            && let [first, second] = parts.as_slice()
        {
            adapted.push(member(
                IslandMember::Zipped,
                vec![
                    self.stepped_items(first, proofs, span),
                    self.stepped_items(second, proofs, span),
                ],
            ));
            if *first == Type::Int(IntType::Usize) {
                let source = self.stepped_items(second, proofs, span);
                adapted.push(match self.program.integers {
                    IntegerHolding::Number => member(IslandMember::Enumerated, vec![source]),
                    IntegerHolding::Bigint => member(IslandMember::EnumeratedWide, vec![source]),
                    // The runtime counts by number, and its items cross into the crate, as those
                    // of its iterator of text's characters by where each starts do.
                    IntegerHolding::Exact => member(
                        IslandMember::EnumeratedCrossed,
                        vec![source, self.counted_crossing(span)],
                    ),
                });
                if self.program.integers == IntegerHolding::Exact && *second == Type::Char {
                    adapted.push(member(
                        IslandMember::CharIndicesCrossed,
                        vec![self.counted_crossing(span)],
                    ));
                }
                // What a search of text matches, each beside the byte it starts at.
                if let Type::Reference {
                    mutable: false,
                    pointee,
                } = second
                    && **pointee == Type::Str
                {
                    adapted.push(match self.program.integers {
                        IntegerHolding::Number => member(IslandMember::MatchIndices, Vec::new()),
                        IntegerHolding::Bigint => {
                            member(IslandMember::MatchIndicesWide, Vec::new())
                        }
                        IntegerHolding::Exact => member(
                            IslandMember::MatchIndicesCrossed,
                            vec![self.counted_crossing(span)],
                        ),
                    });
                }
            }
        }
        // Pieces of text are what a split of it yields.
        if let Type::Reference {
            mutable: false,
            pointee,
        } = item
            && **pointee == Type::Str
        {
            adapted.push(member(IslandMember::TextSplits, Vec::new()));
        }
        // What clones or copies its source's items is kept the record of the item's `Clone` or
        // `Copy`, and yields what that source yields a reference to.
        let referenced = Type::Reference {
            mutable: false,
            pointee: Box::new(item.clone()),
        };
        if proved(StdTrait::Clone) {
            adapted.push(member(
                IslandMember::ClonedItems,
                vec![
                    self.stepped_items(&referenced, proofs, span),
                    self.kept_record(proofs, StdTrait::Clone, item, span),
                ],
            ));
        }
        if proved(StdTrait::Copy) {
            let copy = self
                .copy_function(item, proofs, span)
                .unwrap_or_else(|| self.js.undefined());
            adapted.push(member(
                IslandMember::CopiedItems,
                vec![self.stepped_items(&referenced, proofs, span), copy],
            ));
        }
        member(
            IslandMember::Items,
            vec![
                self.crossing_wire(item, Crossing::Message(proofs), span),
                self.drop_function(item)
                    .unwrap_or_else(|| self.js.undefined()),
                self.kept_record(proofs, StdTrait::Clone, item, span),
                self.js.array(adapted),
            ],
        )
    }

    /// What makes a pair the runtime counts, its count a `usize`, the pair the crate holds.
    fn counted_crossing(&self, span: SpanId) -> JsExpression<'a> {
        let site = IntegerSite {
            steps: vec![CrossingStep::Field { index: 0, of: 2 }],
            int: IntType::Usize,
        };
        self.crossing_function(|held| {
            self.crossed(held, &[&site], 0, IntegerCrossing::OutOfRuntime, span)
        })
    }
}
