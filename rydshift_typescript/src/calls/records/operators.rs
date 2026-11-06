//! Records of the operator traits for the types the runtime has a namespace for.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::operator::{BinaryOp, Overflow, UnaryOp};
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{FloatType, Type};

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::integer::IntMethod;
use super::super::super::runtime::javascript::ReferenceField;
use super::super::super::runtime::ordering::{TraitMethod, TraitRecordMember};
use super::super::super::runtime::records::RecordParameter;
use crate::decisions::Single;

/// How the integer an operator works on is held: as itself, or as a `Wrapping` or a `Saturating`
/// of it, whose operators are the integer's wrapping and saturating functions.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Held {
    Plain,
    Wrapping,
    Saturating,
}

/// The function of an integer's namespace that `op` is in a crate without overflow checks,
/// where the operators of the standard library wrap; none where it is the same either way.
fn wrapping_function(op: BinaryOp) -> Option<IntMethod> {
    let wrapping = IntMethod::of_operator(op, Overflow::Wrapping)?;
    (Some(wrapping) != IntMethod::of_operator(op, Overflow::Checked)).then_some(wrapping)
}

/// The function of the integer's namespace that a wrapper's `op` is: `Wrapping`'s wraps, and
/// `Saturating`'s saturates but for its `%`. None where it is the integer's own operator, as each
/// bit operator is.
const fn wrapper_function(held: Held, op: BinaryOp) -> Option<IntMethod> {
    match (held, op) {
        (Held::Wrapping, BinaryOp::Add) => Some(IntMethod::WrappingAdd),
        (Held::Wrapping, BinaryOp::Sub) => Some(IntMethod::WrappingSub),
        (Held::Wrapping, BinaryOp::Mul) => Some(IntMethod::WrappingMul),
        (Held::Wrapping, BinaryOp::Div) => Some(IntMethod::WrappingDiv),
        (Held::Wrapping, BinaryOp::Rem) => Some(IntMethod::WrappingRem),
        (Held::Wrapping, BinaryOp::Shl) => Some(IntMethod::WrappingShl),
        (Held::Wrapping, BinaryOp::Shr) => Some(IntMethod::WrappingShr),
        (Held::Saturating, BinaryOp::Add) => Some(IntMethod::SaturatingAdd),
        (Held::Saturating, BinaryOp::Sub) => Some(IntMethod::SaturatingSub),
        (Held::Saturating, BinaryOp::Mul) => Some(IntMethod::SaturatingMul),
        (Held::Saturating, BinaryOp::Div) => Some(IntMethod::SaturatingDiv),
        (Held::Plain, _)
        | (
            Held::Wrapping | Held::Saturating,
            BinaryOp::Rem
            | BinaryOp::Shl
            | BinaryOp::Shr
            | BinaryOp::BitAnd
            | BinaryOp::BitOr
            | BinaryOp::BitXor
            | BinaryOp::Eq
            | BinaryOp::Ne
            | BinaryOp::Lt
            | BinaryOp::Le
            | BinaryOp::Gt
            | BinaryOp::Ge,
        ) => None,
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of an operator trait or of `Index` for a number, a bool, text or a time value: a
    /// member of the type's namespace. A `NonZero`'s operators are those of the integer it holds,
    /// and a `Wrapping`'s and a `Saturating`'s its wrapping and saturating functions. The runtime
    /// has none for a compound assignment, which is the operator applied to what the target holds.
    pub(super) fn operator_record(&self, bound: &Proof) -> Option<JsExpression<'a>> {
        let (operand, held) = match bound.trait_ref.self_ty.peel_references() {
            Type::Std(StdType::NonZero, parts) => (parts.first()?, Held::Plain),
            Type::Std(StdType::Wrapping, parts) => (parts.first()?, Held::Wrapping),
            Type::Std(StdType::Saturating, parts) => (parts.first()?, Held::Saturating),
            other => (other, Held::Plain),
        };
        let namespace = match operand {
            Type::Int(int) => RuntimeValue::of_int(*int, self.program.integers),
            // An `f32` computed as an `f64` has the operators of one, which round nothing.
            Type::Float(FloatType::F32) if self.decided().single == Single::Double => {
                RuntimeValue::of_float(FloatType::F64)
            }
            Type::Float(float) => RuntimeValue::of_float(*float),
            Type::Bool => RuntimeValue::Bool,
            Type::Str | Type::Std(StdType::String, _) => RuntimeValue::Str,
            Type::Std(StdType::Duration, _) => RuntimeValue::Duration,
            Type::Std(StdType::Instant, _) => RuntimeValue::Instant,
            Type::Std(StdType::SystemTime, _) => RuntimeValue::SystemTime,
            Type::Unit
            | Type::Never
            | Type::Char
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(_, _)
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => return None,
        };
        let js = &self.js;
        let trait_id = bound.trait_ref.trait_id;
        // In a crate without overflow checks, an integer's operator wraps; a wrapper's is its
        // own whatever the crate checks.
        let wrapping = matches!(operand, Type::Int(_))
            && held == Held::Plain
            && !self.decided().overflow.checks();
        let function_of = |op: BinaryOp| {
            wrapper_function(held, op).or_else(|| wrapping.then(|| wrapping_function(op)).flatten())
        };
        if let TraitId::Std(StdTrait::Binary(op)) = trait_id
            && let (Some(function), Some(method)) = (function_of(op), TraitMethod::of_binary(op))
        {
            return Some(js.object([(
                method.as_str().to_string(),
                self.runtime_member(namespace, function.as_str()),
            )]));
        }
        let negation = match held {
            Held::Wrapping => Some(IntMethod::WrappingNeg),
            Held::Saturating => Some(IntMethod::SaturatingNeg),
            Held::Plain => wrapping.then_some(IntMethod::WrappingNeg),
        };
        if trait_id == TraitId::Std(StdTrait::Unary(UnaryOp::Neg))
            && let Some(function) = negation
        {
            return Some(js.object([(
                TraitMethod::Neg.as_str().to_string(),
                self.runtime_member(namespace, function.as_str()),
            )]));
        }
        if let TraitId::Std(StdTrait::Binary(op)) = trait_id {
            let member = TraitRecordMember::of_binary(op)?;
            return Some(self.runtime_member(namespace, member.as_str()));
        }
        if let TraitId::Std(StdTrait::Unary(op)) = trait_id {
            let member = TraitRecordMember::of_unary(op);
            return Some(self.runtime_member(namespace, member.as_str()));
        }
        if trait_id == TraitId::Std(StdTrait::Index) {
            return Some(self.runtime_member(namespace, TraitRecordMember::Index.as_str()));
        }
        let TraitId::Std(StdTrait::Assign(op)) = trait_id else {
            return None;
        };
        let (record, combine, assign) = (
            TraitRecordMember::of_binary(op)?,
            TraitMethod::of_binary(op)?,
            TraitMethod::of_assign(op)?,
        );
        let target = RecordParameter::Left.as_str();
        let operand = RecordParameter::Right.as_str();
        let self_ty = bound.trait_ref.self_ty.peel_references();
        let combine_function = match function_of(op) {
            Some(function) => self.runtime_member(namespace, function.as_str()),
            None => js.member(
                self.runtime_member(namespace, record.as_str()),
                combine.as_str(),
            ),
        };
        let combined = js.call(
            combine_function,
            [
                js.member(js.ident(target), ReferenceField::Value.as_str()),
                js.ident(operand),
            ],
        );
        let store = js.assign(
            js.target_member(js.ident(target), ReferenceField::Value.as_str()),
            combined,
        );
        let function = js.arrow(
            vec![
                JsParam {
                    name: target.to_string(),
                    ty: Some(self.compile_type(&Type::Reference {
                        mutable: true,
                        pointee: Box::new(self_ty.clone()),
                    })),
                    optional: false,
                },
                JsParam {
                    name: operand.to_string(),
                    ty: Some(
                        self.compile_type(bound.trait_ref.arguments.first().unwrap_or(self_ty)),
                    ),
                    optional: false,
                },
            ],
            Some(js.ty_undefined()),
            vec![js.expr_stmt(store)],
        );
        Some(js.object([(assign.as_str().to_string(), function)]))
    }
}
