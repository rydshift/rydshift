//! The record of `Termination` of a standard type: the status a value ends the process with, as
//! `main` reports the value it returns.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::process::ProcessMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `bound`, `Termination` of `()`, an `ExitCode`, `!` or a `Result`: a
    /// `Result`'s reports its value by the record of the `Termination` it is bound by, and its
    /// error by its `Debug`.
    pub(super) fn termination_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let process =
            |method: ProcessMethod| self.runtime_member(RuntimeValue::Process, method.as_str());
        Some(match &bound.trait_ref.self_ty {
            Type::Unit => process(ProcessMethod::TerminationUnit),
            Type::Never => process(ProcessMethod::TerminationNever),
            Type::Std(StdType::ExitCode, _) => process(ProcessMethod::TerminationExitCode),
            Type::Std(StdType::Result, _) => {
                let nested = |trait_id: StdTrait| {
                    bound
                        .nested
                        .iter()
                        .find(|proof| proof.trait_ref.trait_id == TraitId::Std(trait_id))
                };
                let (Some(reported), Some(shown)) = (
                    nested(StdTrait::Termination),
                    nested(StdTrait::Fmt(FmtTrait::Debug)),
                ) else {
                    self.error(
                        span,
                        "rydshift: a `Result`'s `Termination` without what its impl is bound by",
                    );
                    return None;
                };
                self.js.call(
                    process(ProcessMethod::TerminationResult),
                    [
                        self.trait_record(reported, span)?,
                        self.fmt_record_for_bound(shown, span)?,
                    ],
                )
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
                return None;
            }
        })
    }
}
