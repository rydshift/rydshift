//! What a sum or a product of an iterator's items hands the runtime.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::integer::IntMethod;
use super::super::runtime::iterator::{IterMethod, NumericOpsField};
use super::super::runtime::{DurationMethod, RuntimeValue};
use crate::ir::operator::Overflow;
use crate::ir::std_item::StdType;
use crate::ir::std_item::iter::IterFunction;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

pub(super) enum Numeric<'a> {
    /// The method of the runtime's `Iter` that computes it, and the operations on the numbers
    /// it adds or multiplies.
    Operations(IterMethod, JsExpression<'a>),
    /// A sum of durations, which the runtime's `Duration` computes.
    Durations,
}

impl<'a> TsCodegen<'_, 'a> {
    /// How the sum or the product `function` of an iterator computes `output`. A sum of options
    /// or of results is of what they hold, and ends at the first `None` or `Err`.
    pub(super) fn numeric_consumer(
        &self,
        function: IterFunction,
        output: &Type,
        span: SpanId,
    ) -> Option<Numeric<'a>> {
        let sum = function == IterFunction::Sum;
        let output = output.peel_references();
        let (method, number) = match output {
            Type::Std(StdType::Option, parts) => (
                if sum {
                    IterMethod::SumOptions
                } else {
                    IterMethod::ProductOptions
                },
                parts.first(),
            ),
            Type::Std(StdType::Result, parts) => (
                if sum {
                    IterMethod::SumResults
                } else {
                    IterMethod::ProductResults
                },
                parts.first(),
            ),
            Type::Std(StdType::Duration, _) if sum => return Some(Numeric::Durations),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Std(_, _) => (
                if sum {
                    IterMethod::Sum
                } else {
                    IterMethod::Product
                },
                Some(output),
            ),
        };
        let operations = match number {
            // In a crate without overflow checks, a sum or a product of integers wraps.
            Some(Type::Int(int)) if self.decided().overflow == Overflow::Wrapping => {
                let namespace = RuntimeValue::of_int(*int, self.krate.program.pointer_sized);
                let field = |field: NumericOpsField, member: &str| {
                    (
                        field.as_str().to_owned(),
                        self.runtime_member(namespace, member),
                    )
                };
                // A sum is handed what it adds with, and a product what it multiplies with.
                if sum {
                    self.js.object([
                        field(
                            NumericOpsField::SumIdentity,
                            NumericOpsField::SumIdentity.as_str(),
                        ),
                        field(NumericOpsField::Add, IntMethod::WrappingAdd.as_str()),
                    ])
                } else {
                    self.js.object([
                        field(
                            NumericOpsField::ProductIdentity,
                            NumericOpsField::ProductIdentity.as_str(),
                        ),
                        field(NumericOpsField::Mul, IntMethod::WrappingMul.as_str()),
                    ])
                }
            }
            Some(Type::Int(int)) => {
                self.runtime(RuntimeValue::of_int(*int, self.krate.program.pointer_sized))
            }
            Some(Type::Float(float)) => self.runtime(RuntimeValue::of_float(*float)),
            // Durations only add: a sum of options or results of them is of what they hold.
            Some(Type::Std(StdType::Duration, _)) if sum => {
                self.runtime_member(RuntimeValue::Duration, DurationMethod::SumRecord.as_str())
            }
            Some(
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Reference { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Std(_, _),
            )
            | None => {
                self.error(
                    span,
                    "rydshift: a sum or a product of what the resolver never hands on",
                );
                return None;
            }
        };
        Some(Numeric::Operations(method, operations))
    }
}
