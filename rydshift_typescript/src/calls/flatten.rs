//! What `flatten` and `flat_map` turn the items they flatten into iterators with.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::js::Param as JsParam;
use super::super::runtime::RuntimeValue;
use super::super::runtime::option_result::OptionResultMethod;
use super::super::runtime::records::RecordParameter;

impl<'a> TsCodegen<'_, 'a> {
    /// What turns the items `flatten` or `flat_map` flattens into iterators, when they are not
    /// iterators of the runtime's themselves: the `iter` of an option or a result, and the
    /// `into_iter` of a value of the program's or of one generic code is handed.
    pub(super) fn flattened_into(
        &self,
        function: IterFunction,
        impls: &[Proof],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if !function.flattens() {
            return None;
        }
        let flattened = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator))?;
        self.iterable_into(flattened, span)
    }

    /// What turns a value the proof `flattened` of `IntoIterator` is of into an iterator, when
    /// it is not an iterator of the runtime's itself.
    pub(crate) fn iterable_into(
        &self,
        flattened: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        if matches!(
            flattened.trait_ref.self_ty,
            Type::Adt(..) | Type::Parameter(_) | Type::Projection { .. }
        ) {
            let value = RecordParameter::Value.as_str();
            let made = self.iterated_value(self.js.ident(value), flattened, &[], span)?;
            return Some(self.js.arrow_expr(
                vec![JsParam {
                    name: value.to_string(),
                    ty: Some(self.compile_type(&flattened.trait_ref.self_ty)),
                    optional: false,
                }],
                made,
            ));
        }
        let namespace = match flattened.trait_ref.self_ty.peel_references() {
            Type::Std(StdType::Option, _) => RuntimeValue::Option,
            Type::Std(StdType::Result, _) => RuntimeValue::Result,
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
            | Type::Std(_, _)
            | Type::Parameter(_)
            | Type::Projection { .. } => return None,
        };
        Some(self.runtime_member(namespace, OptionResultMethod::Iter.as_str()))
    }
}
