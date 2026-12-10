//! The witnesses of the library's readers' derives and impls: a cursor's `Debug`, `Clone` and
//! `PartialEq`, a `SeekFrom`'s, those of the unit structs `Empty` and `Sink`, and the `Debug` of
//! `Repeat`, `Take` and `Chain`, those of the buffered readers and writers and the error of a
//! writer given back, and the `Debug` of a buffer filled from its start and of its cursor.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::Witnessed;
use crate::SwiftCodegen;
use crate::runtime::{Reading, Runtime};
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The witness of `witnessed` of `ty`, one of the library's readers, given what its impl is
    /// bound by.
    pub(super) fn reader_value_witness(
        &self,
        witnessed: Witnessed,
        ty: &Type,
        proof: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let name = witnessed.name();
        let nested = |index: usize| -> Option<SwiftType> {
            let Some(inner) = proof.nested.get(index) else {
                self.error(
                    span,
                    "rydshift: an impl of a reader of the library's without its parameter's",
                );
                return None;
            };
            self.witness_type(inner, span)
        };
        let own = |witnesses: Vec<SwiftType>| {
            Some(self.swift_type(ty, Some(span))?.member(name, witnesses))
        };
        let debug = witnessed == Witnessed::Format(FmtTrait::Debug);
        // The runtime's `Debug` of a reader or writer of what it wraps, over that one's, which a
        // buffered writer's impl bounds beside `Write`.
        let runtime = |made: Reading| {
            let Some(inner) = proof.nested.iter().find(|inner| {
                inner.trait_ref.trait_id == TraitId::Std(StdTrait::Fmt(FmtTrait::Debug))
            }) else {
                self.error(
                    span,
                    "rydshift: a reader's or writer's `Debug` without the `Debug` of what it wraps",
                );
                return None;
            };
            Some(Runtime::Reading(made).ty(vec![self.witness_type(inner, span)?]))
        };
        match ty {
            Type::Std(StdType::Cursor, _)
                if debug || matches!(witnessed, Witnessed::Clone | Witnessed::PartialEq) =>
            {
                own(vec![nested(0)?])
            }
            Type::Std(StdType::SeekFrom, _)
                if debug
                    || matches!(
                        witnessed,
                        Witnessed::Clone | Witnessed::Copy | Witnessed::PartialEq
                    ) =>
            {
                own(Vec::new())
            }
            Type::Std(StdType::IoEmpty | StdType::IoSink, _)
                if debug || matches!(witnessed, Witnessed::Clone | Witnessed::Copy) =>
            {
                Some(
                    Runtime::Reading(Reading::UnitReaders)
                        .ty(vec![self.swift_type(ty, Some(span))?])
                        .member(name, Vec::new()),
                )
            }
            Type::Std(StdType::IoRepeat, _) if debug => own(Vec::new()),
            // A buffer filled from its start, and its cursor, write their state.
            Type::Std(StdType::BorrowedBuf | StdType::BorrowedCursor, _) if debug => {
                own(Vec::new())
            }
            Type::Std(StdType::IoTake, _) if debug => own(vec![nested(0)?]),
            Type::Std(StdType::IoChain, _) if debug => own(vec![nested(0)?, nested(1)?]),
            Type::Std(StdType::BufReader, _) if debug => runtime(Reading::BufReaderDebug),
            Type::Std(StdType::BufWriter, _) if debug => runtime(Reading::BufWriterDebug),
            Type::Std(StdType::LineWriter, _) if debug => runtime(Reading::LineWriterDebug),
            Type::Std(StdType::IntoInnerError, _) if debug => runtime(Reading::IntoInnerErrorDebug),
            // An error of a writer given back is written as its error.
            Type::Std(StdType::IntoInnerError, _)
                if witnessed == Witnessed::Format(FmtTrait::Display) =>
            {
                own(Vec::new())
            }
            Type::Std(..)
            | Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => {
                self.error(
                    span,
                    "rydshift: rustc selected a standard witness for a trait the reader does not implement",
                );
                None
            }
        }
    }
}
