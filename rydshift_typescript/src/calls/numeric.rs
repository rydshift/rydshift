//! What a sum or a product of an iterator's items hands the runtime.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::integer::IntMethod;
use super::super::runtime::iterator::{IterMethod, NumericOpsField};
use super::super::runtime::methods::DurationMethod;

pub(super) enum Numeric<'a> {
    /// The method of the runtime's `Iter` that computes it, and the operations on the numbers
    /// it adds or multiplies.
    Operations(IterMethod, JsExpression<'a>),
    /// A sum of durations, of options or of results of them, which this function of the
    /// runtime's `Duration` computes as Rust's `sum_durations!` does.
    Durations(DurationMethod),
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
        let duration =
            |parts: &[Type]| matches!(parts.first(), Some(Type::Std(StdType::Duration, _)));
        let (method, number) = match output {
            Type::Std(StdType::Option, parts) if sum && duration(parts) => {
                return Some(Numeric::Durations(DurationMethod::SumSome));
            }
            Type::Std(StdType::Result, parts) if sum && duration(parts) => {
                return Some(Numeric::Durations(DurationMethod::SumOk));
            }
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
            Type::Std(StdType::Duration, _) if sum => {
                return Some(Numeric::Durations(DurationMethod::Sum));
            }
            Type::Unit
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
        // What adds and multiplies, of an integer's namespace: a sum is handed what it adds with,
        // and a product what it multiplies with.
        let folded = |int: IntType, add: IntMethod, mul: IntMethod| {
            let namespace = RuntimeValue::of_int(int, self.program.integers);
            let field = |field: NumericOpsField, member: &str| {
                (
                    field.as_str().to_owned(),
                    self.runtime_member(namespace, member),
                )
            };
            if sum {
                self.js.object([
                    field(
                        NumericOpsField::SumIdentity,
                        NumericOpsField::SumIdentity.as_str(),
                    ),
                    field(NumericOpsField::Add, add.as_str()),
                ])
            } else {
                self.js.object([
                    field(
                        NumericOpsField::ProductIdentity,
                        NumericOpsField::ProductIdentity.as_str(),
                    ),
                    field(NumericOpsField::Mul, mul.as_str()),
                ])
            }
        };
        let operations = match number {
            // In a crate without overflow checks, a sum or a product of integers wraps, and a
            // `Wrapping`'s does in any crate, as its operators do.
            Some(Type::Int(int)) if !self.decided().overflow.checks() => {
                folded(*int, IntMethod::WrappingAdd, IntMethod::WrappingMul)
            }
            Some(Type::Std(StdType::Wrapping, parts))
                if let Some(Type::Int(int)) = parts.first() =>
            {
                folded(*int, IntMethod::WrappingAdd, IntMethod::WrappingMul)
            }
            Some(Type::Std(StdType::Saturating, parts))
                if let Some(Type::Int(int)) = parts.first() =>
            {
                folded(*int, IntMethod::SaturatingAdd, IntMethod::SaturatingMul)
            }
            Some(Type::Int(int)) => self.runtime(RuntimeValue::of_int(*int, self.program.integers)),
            Some(Type::Float(float)) => self.runtime(RuntimeValue::of_float(*float)),
            Some(
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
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
