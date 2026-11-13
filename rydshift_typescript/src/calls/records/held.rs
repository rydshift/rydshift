//! The records of reading, seeking and writing as they cross between the program and the runtime:
//! the program holds `usize` and `u64` as it decides, and the runtime counts bytes exactly, a
//! number while safe and a bigint past 2^53, and seeks in bigints. A record the program calls, of
//! a bound, of the crate or of a trait object, takes and gives integers as the program holds them;
//! a record a runtime function is handed counts as the runtime does.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, ProofSource, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use crate::decisions::IntegerHolding;

/// A trait of reading, seeking or writing, whose records count or seek.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Counting {
    Read,
    BufRead,
    Seek,
    Write,
}

impl Counting {
    pub(crate) fn of(trait_id: TraitId) -> Option<Self> {
        match trait_id {
            TraitId::Std(StdTrait::IoRead) => Some(Self::Read),
            TraitId::Std(StdTrait::BufRead) => Some(Self::BufRead),
            TraitId::Std(StdTrait::Seek) => Some(Self::Seek),
            TraitId::Std(StdTrait::IoWrite) => Some(Self::Write),
            TraitId::Std(_) | TraitId::User(_) => None,
        }
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `bound` as a runtime function is handed it: the runtime's own of an impl of
    /// the standard library's, and one of the program's counted as the runtime counts.
    pub(crate) fn runtime_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let Some(counting) = Counting::of(bound.trait_ref.trait_id) else {
            return self.trait_record(bound, span);
        };
        if matches!(bound.source, ProofSource::Standard) {
            return match counting {
                Counting::Write => self.runtime_io_write_record(bound, span),
                Counting::Read | Counting::BufRead | Counting::Seek => {
                    self.runtime_io_read_record(bound, span)
                }
            };
        }
        let record = self.trait_record(bound, span)?;
        Some(self.exact_record(counting, record))
    }

    /// `record`, the program's, counted as the runtime counts. A program that holds `usize`
    /// exactly or as a number gives counts the runtime takes as they are.
    pub(crate) fn exact_record(
        &self,
        counting: Counting,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let adapter = match (counting, self.program.integers) {
            (Counting::Read, IntegerHolding::Bigint) => "exactReads",
            (Counting::Write, IntegerHolding::Bigint) => "exactWrites",
            (Counting::BufRead, IntegerHolding::Bigint) => "exactBufReads",
            (Counting::Seek, IntegerHolding::Number) => "exactSeeks",
            (
                Counting::Read | Counting::BufRead | Counting::Write,
                IntegerHolding::Exact | IntegerHolding::Number,
            )
            | (Counting::Seek, IntegerHolding::Exact | IntegerHolding::Bigint) => return record,
        };
        self.js
            .call(self.runtime_member(RuntimeValue::Io, adapter), [record])
    }

    /// `record`, the runtime's, taking and giving integers as the program holds them. A program
    /// that holds `usize` exactly holds a count as the runtime does.
    pub(super) fn held_record(
        &self,
        counting: Counting,
        record: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let adapter = match (counting, self.program.integers) {
            (Counting::Read, IntegerHolding::Bigint) => "wideReads",
            (Counting::Write, IntegerHolding::Bigint) => "wideWrites",
            (Counting::BufRead, IntegerHolding::Bigint) => "wideBufReads",
            (Counting::Read, IntegerHolding::Number) => "numberReads",
            (Counting::Write, IntegerHolding::Number) => "numberWrites",
            (Counting::BufRead, IntegerHolding::Number) => "numberBufReads",
            (Counting::Seek, IntegerHolding::Number) => "heldSeeks",
            (Counting::Read | Counting::BufRead | Counting::Write, IntegerHolding::Exact)
            | (Counting::Seek, IntegerHolding::Exact | IntegerHolding::Bigint) => return record,
        };
        self.js
            .call(self.runtime_member(RuntimeValue::Io, adapter), [record])
    }
}
