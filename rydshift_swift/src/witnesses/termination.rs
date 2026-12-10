//! The witness of `Termination` of a standard type: the `ExitCode` a value ends the process
//! with, as `main` reports the value it returns.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

impl SwiftCodegen<'_> {
    /// The runtime's witness of `proof`, `Termination` of `()`, `!`, an `ExitCode` or a
    /// `Result`, whose own reports its value by the `Termination` and its error by the `Debug`
    /// its impl is bound by.
    pub(super) fn termination_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let process = || runtime_type(Runtime::Process, Vec::new());
        match &proof.trait_ref.self_ty {
            Type::Unit => Some(process().member("TerminationUnit", Vec::new())),
            Type::Never => Some(process().member("TerminationNever", Vec::new())),
            Type::Std(StdType::ExitCode, _) => {
                Some(process().member("TerminationExitCode", Vec::new()))
            }
            Type::Std(StdType::Result, parts) => {
                let nested = |trait_id: StdTrait| {
                    proof
                        .nested
                        .iter()
                        .find(|nested| nested.trait_ref.trait_id == TraitId::Std(trait_id))
                };
                let ([held, failure], Some(reported), Some(shown)) = (
                    parts.as_slice(),
                    nested(StdTrait::Termination),
                    nested(StdTrait::Fmt(FmtTrait::Debug)),
                ) else {
                    self.error(
                        span,
                        "rydshift: a `Result`'s `Termination` without what its impl is bound by",
                    );
                    return None;
                };
                Some(process().member(
                    "TerminationResult",
                    vec![
                        self.swift_type(held, Some(span))?,
                        self.swift_type(failure, Some(span))?,
                        self.witness_type(reported, span)?,
                        self.witness_type(shown, span)?,
                    ],
                ))
            }
            Type::Bool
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
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => {
                self.error(span, "rydshift: a `Termination` of a type the standard library has no impl of it for");
                None
            }
        }
    }
}
