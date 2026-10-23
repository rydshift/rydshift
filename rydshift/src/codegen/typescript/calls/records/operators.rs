//! Records of the operator traits for the types the runtime has a namespace for.

use oxc_ast::ast::Expression as JsExpression;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::RuntimeValue;
use super::super::super::runtime::integer::IntMethod;
use super::super::super::runtime::javascript::ReferenceField;
use super::super::super::runtime::ordering::{TraitMethod, TraitRecordMember};
use super::super::super::runtime::records::RecordParameter;
use crate::codegen::traits::Codegen;
use crate::ir::call::{Proof, TraitId};
use crate::ir::operator::{BinaryOp, Overflow, UnaryOp};
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::types::{FloatType, Type};
use crate::translation::Single;

/// The function of an integer's namespace that `op` is in a crate without overflow checks,
/// where the operators of the standard library wrap; none where it is the same either way.
fn wrapping_function(op: BinaryOp) -> Option<IntMethod> {
    let wrapping = IntMethod::of_operator(op, Overflow::Wrapping)?;
    (Some(wrapping) != IntMethod::of_operator(op, Overflow::Checked)).then_some(wrapping)
}

impl<'a> TsCodegen<'_, 'a> {
    /// The record of an operator trait or of `Index` for a number, a bool, text or a time value: a
    /// member of the type's namespace. The runtime has none for a compound assignment, which
    /// is the operator applied to what the target holds.
    pub(super) fn operator_record(&self, bound: &Proof) -> Option<JsExpression<'a>> {
        let namespace = match bound.trait_ref.self_ty.peel_references() {
            Type::Int(int) => RuntimeValue::of_int(*int, self.krate.program.pointer_sized),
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
        // In a crate without overflow checks, an integer's operator wraps.
        let wrapping = matches!(bound.trait_ref.self_ty.peel_references(), Type::Int(_))
            && self.decided().overflow == Overflow::Wrapping;
        let wrapping_op = |op: BinaryOp| wrapping.then(|| wrapping_function(op)).flatten();
        if let TraitId::Std(StdTrait::Binary(op)) = trait_id
            && let (Some(function), Some(method)) = (wrapping_op(op), TraitMethod::of_binary(op))
        {
            return Some(js.object([(
                method.as_str().to_string(),
                self.runtime_member(namespace, function.as_str()),
            )]));
        }
        if trait_id == TraitId::Std(StdTrait::Unary(UnaryOp::Neg)) && wrapping {
            return Some(js.object([(
                TraitMethod::Neg.as_str().to_string(),
                self.runtime_member(namespace, IntMethod::WrappingNeg.as_str()),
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
        let combine_function = match wrapping_op(op) {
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
