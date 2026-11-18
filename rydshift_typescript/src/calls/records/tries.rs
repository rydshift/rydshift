//! The records of the standard library's impls of `Try`, `FromResidual` and `Residual`
//! (`result/try-records.ts`): of `Option`, `Result` and `ControlFlow`, which is held as a
//! `Result` is, and of a `Poll` of a `Result` or of an optional `Result`.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;
use rydshift_ir::types::tried::{Family, family};

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `bound`, an impl of `Try`, `FromResidual` or `Residual` of the standard
    /// library's. A result's `FromResidual` converts the error by the `From` it is bound by.
    pub(super) fn try_record(&self, bound: &Proof, span: SpanId) -> Option<JsExpression<'a>> {
        let Some(shape) = family(&bound.trait_ref.self_ty) else {
            self.error(
                span,
                "rydshift: an impl of `Try` of the standard library's of a type it has none for",
            );
            return None;
        };
        let made = |name: &str, types: &[&Type], arguments: Vec<JsExpression<'a>>| {
            self.js.call_typed(
                self.runtime_member(RuntimeValue::Tries, name),
                types.iter().map(|ty| self.compile_type(ty)).collect(),
                arguments,
            )
        };
        match bound.trait_ref.trait_id {
            TraitId::Std(StdTrait::Try) => Some(match shape {
                Family::Option(output) => made("tryOption", &[output], Vec::new()),
                Family::Result(output, error) => made("tryResult", &[output, error], Vec::new()),
                Family::PollResult(output, error) => {
                    made("tryPollResult", &[output, error], Vec::new())
                }
                Family::PollOptionResult(output, error) => {
                    made("tryPollOptionResult", &[output, error], Vec::new())
                }
            }),
            TraitId::Std(StdTrait::FromResidual) => {
                let conversion = match bound
                    .nested
                    .iter()
                    .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::From))
                {
                    Some(from) => self.trait_record(from, span)?,
                    None => self.js.undefined(),
                };
                let source = family(bound.trait_ref.arguments.first()?);
                let converted = move |name: &str, output: &Type, error: &Type| {
                    let source_error = match &source {
                        Some(Family::Result(_, source_error)) => *source_error,
                        Some(
                            Family::Option(_)
                            | Family::PollResult(..)
                            | Family::PollOptionResult(..),
                        )
                        | None => error,
                    };
                    made(name, &[output, error, source_error], vec![conversion])
                };
                Some(match shape {
                    Family::Option(output) => made("fromResidualOption", &[output], Vec::new()),
                    Family::Result(output, error) => converted("fromResidualResult", output, error),
                    Family::PollResult(output, error) => {
                        converted("fromResidualPollResult", output, error)
                    }
                    Family::PollOptionResult(output, error) => {
                        converted("fromResidualPollOptionResult", output, error)
                    }
                })
            }
            TraitId::Std(StdTrait::Residual) => {
                let output = bound.trait_ref.arguments.first()?;
                match shape {
                    Family::Option(_) => Some(made("residualOption", &[output], Vec::new())),
                    Family::Result(_, error) => {
                        Some(made("residualResult", &[error, output], Vec::new()))
                    }
                    Family::PollResult(..) | Family::PollOptionResult(..) => {
                        self.error(span, "rydshift: a `Residual` of a poll, which has none");
                        None
                    }
                }
            }
            TraitId::Std(_) | TraitId::User(_) => {
                self.error(span, "rydshift: a record of `Try` asked of another trait");
                None
            }
        }
    }
}
