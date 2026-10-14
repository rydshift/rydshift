//! What `flatten` and `flat_map` turn the items they flatten into iterators with.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::runtime::{OptionResultMethod, RuntimeValue};
use crate::ir::call::{Proof, TraitId};
use crate::ir::std_item::iter::IterFunction;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    /// What turns the items `flatten` or `flat_map` flattens into iterators, when they are not
    /// iterators themselves: the `iter` of an option or a result.
    pub(super) fn flattened_into(
        &self,
        function: IterFunction,
        impls: &[Proof],
    ) -> Option<JsExpression<'a>> {
        if !matches!(function, IterFunction::Flatten | IterFunction::FlatMap) {
            return None;
        }
        let flattened = impls
            .iter()
            .find(|proof| proof.trait_ref.trait_id == TraitId::Std(StdTrait::IntoIterator))?;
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
        Some(self.runtime_member(namespace, OptionResultMethod::Iter.as_str()))
    }
}
