//! The parts of an iterator a worker's message copies that the runtime makes of the program's
//! types or its own functions: a search of text, an escape, what a flattening adapter makes each
//! item into, an iterator of the program's and a reader's iterators.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Ty, Type};

use super::super::TsCodegen;
use super::super::decisions::IntegerHolding;
use super::super::runtime::RuntimeValue;
use super::super::runtime::island::IslandMember;
use super::super::runtime::island_iterators::IslandIterator;
use super::super::runtime::iterator::IteratorMethod;
use super::wire::{Crossing, untyped};

/// Which of a reader's iterators one is.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Reading {
    Bytes,
    Lines,
    Split,
}

fn referenced(item: &Type) -> Type {
    Type::Reference {
        mutable: false,
        pointee: Ty::new(item.clone()),
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// What a search of text that yields `item` may be: a split, or the matches beside where
    /// each starts.
    pub(super) fn text_pieces(&self, item: &Type, span: SpanId) -> Option<JsExpression<'a>> {
        let text = referenced(&Type::Str);
        if *item == text {
            return Some(
                self.js
                    .call(self.island_member(IslandMember::TextSplits), []),
            );
        }
        let Type::Tuple(pair) = item else {
            return None;
        };
        let [Type::Int(IntType::Usize), matched] = pair.as_slice() else {
            return None;
        };
        if *matched != text {
            return None;
        }
        Some(match self.program.integers {
            IntegerHolding::Number => self
                .js
                .call(self.island_member(IslandMember::MatchIndices), []),
            IntegerHolding::Bigint => self
                .js
                .call(self.island_member(IslandMember::MatchIndicesWide), []),
            IntegerHolding::Exact => self.js.call(
                self.island_member(IslandMember::MatchIndicesCrossed),
                [self.counted_crossing(span)],
            ),
        })
    }

    /// An escape of text or of bytes: a flat map of its characters or bytes by the runtime's
    /// function `escape`, each made into what it has left of its escape.
    pub(super) fn escapes(
        &self,
        unit: Type,
        escape: IslandIterator,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let made = self.js.object([
            (
                "into".to_owned(),
                self.island_iterator(IslandIterator::IterableItself),
            ),
            ("dropInner".to_owned(), self.js.undefined()),
            ("holds".to_owned(), self.js.undefined()),
        ]);
        Some(self.iterator_codec(
            IslandIterator::FlatMapped,
            vec![
                self.stepped_items(&unit, &[], proofs, span),
                self.iterator_codec(IslandIterator::Fixed, vec![self.island_iterator(escape)]),
                self.stepped_items(&unit, &[], proofs, span),
                made,
                self.js.call(self.island_iterator(IslandIterator::CloneShared), []),
            ],
        ))
    }

    /// What a flattening adapter is made again with, of each item an `iterable` it makes into an
    /// iterator yielding `item`: its `IntoIterator`, the glue of what that yields where the
    /// runtime's `flatten` drops it, and what each holds.
    pub(super) fn flattened_made(
        &self,
        iterable: Option<&Type>,
        item: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> JsExpression<'a> {
        let proof = iterable.and_then(|iterable| {
            proofs.iter().find(|proof| {
                proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator)
                    && proof.trait_ref.self_ty == *iterable
            })
        });
        let into = proof.and_then(|proof| self.iterable_into(proof, span));
        let drop_inner = if into.is_some() {
            None
        } else {
            self.drop_function(item)
        };
        let holds = iterable.and_then(|iterable| self.holds(iterable));
        self.js.object([
            (
                "into".to_owned(),
                into.unwrap_or_else(|| self.island_iterator(IslandIterator::IterableItself)),
            ),
            (
                "dropInner".to_owned(),
                drop_inner.unwrap_or_else(|| self.js.undefined()),
            ),
            (
                "holds".to_owned(),
                holds.unwrap_or_else(|| self.js.undefined()),
            ),
        ])
    }

    /// An iterator of the program's, made again stepping through the record of its `Iterator`
    /// impl, which the message kept.
    pub(super) fn program_iterator_codec(
        &self,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let proof = proofs.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                && proof.trait_ref.self_ty == *ty
        })?;
        let record = self.iterator_record(proof, span)?;
        let iterator = self.names.borrow_mut().fresh("iterator");
        let mut made = vec![self.js.ident(&iterator), record];
        made.extend(self.drop_function(ty));
        let make = self.js.arrow_expr(
            vec![untyped(&iterator)],
            self.js.call(
                self.runtime_member(
                    RuntimeValue::Iter,
                    IteratorMethod::from_record(self.program.integers).as_str(),
                ),
                made,
            ),
        );
        Some(self.iterator_codec(
            IslandIterator::ProgramIter,
            vec![
                self.crossing_wire(ty, Crossing::Message(proofs), span),
                make,
                self.kept_record(proofs, StdTrait::Clone, ty, span),
            ],
        ))
    }

    /// A reader's iterator: the reader, made again reading through the record of its `Read` or
    /// `BufRead` the message kept.
    pub(super) fn reader_iterator(
        &self,
        kind: Reading,
        reader: &Type,
        proofs: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let trait_id = if kind == Reading::Bytes {
            StdTrait::IoRead
        } else {
            StdTrait::BufRead
        };
        let proof = proofs.iter().find(|proof| {
            proof.trait_ref.trait_id == TraitId::Std(trait_id) && proof.trait_ref.self_ty == *reader
        })?;
        let record = self.runtime_record(proof, span)?;
        let wire = self.crossing_wire(reader, Crossing::Message(proofs), span);
        let reach = self.reach(reader);
        let dropped = self
            .drop_function(reader)
            .unwrap_or_else(|| self.js.undefined());
        Some(match kind {
            Reading::Bytes => self.iterator_codec(
                IslandIterator::ReaderBytes,
                vec![
                    wire,
                    record,
                    reach,
                    self.reader_hint(reader)
                        .unwrap_or_else(|| self.js.undefined()),
                    dropped,
                ],
            ),
            Reading::Lines => self.iterator_codec(
                IslandIterator::ReaderLines,
                vec![wire, record, reach, self.text_holding(), dropped],
            ),
            Reading::Split => self.iterator_codec(
                IslandIterator::ReaderSplit,
                vec![wire, record, reach, dropped],
            ),
        })
    }
}
