//! An impl's own short-circuiting fold, `Iterator::try_fold`, `try_for_each`, `try_find` or
//! `try_reduce`, or `DoubleEndedIterator::try_rfold`, whose result the runtime's hands as a
//! `ControlFlow`: its function and the member of its impl's record are written alike.

use std::cell::RefCell;

use oxc_ast::ast::TSType;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::item::Function;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::Type;
use rydshift_ir::types::folded::{Folded, folded};

use crate::runtime::types::RuntimeType;

use super::super::TsCodegen;
impl TsCodegen<'_, '_> {
    /// The result parameter and accumulated type of `function` where it overrides
    /// `Iterator::try_fold` or `DoubleEndedIterator::try_rfold`, whose result the runtime's
    /// hands as a `ControlFlow`.
    pub(crate) fn try_fold_override(&self, function: &Function) -> Option<(GenericParamId, Type)> {
        let name = self.krate.symbols.get(function.symbol)?.name.as_str();
        if !matches!(
            name,
            "try_fold" | "try_rfold" | "try_for_each" | "try_find" | "try_reduce"
        ) {
            return None;
        }
        // `try_find` and `try_reduce` give what their default makes of their closure's result,
        // their first own type parameter: the closure's flow goes on with whether an item is
        // found, or with the items reduced.
        if matches!(name, "try_find" | "try_reduce") {
            let result = function
                .generics
                .params
                .iter()
                .find(|param| matches!(param.kind, GenericParamKind::Type))?;
            let accumulated = if name == "try_find" {
                Type::Bool
            } else {
                let Some(Folded::Flow(Type::Std(StdType::Option, items))) =
                    folded(&function.output, &result.id)
                else {
                    return None;
                };
                items.first()?.clone()
            };
            return Some((result.id.clone(), accumulated));
        }
        match &function.output {
            // `try_for_each` folds nothing.
            Type::Parameter(result) if name == "try_for_each" => Some((result.clone(), Type::Unit)),
            Type::Parameter(result) => function
                .parameter_types()
                .get(1)
                .map(|initial| (result.clone(), initial.as_ref().clone())),
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Projection { .. }
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(_, _) => None,
        }
    }
}

/// While it lives, what is written is of `function`'s `try_fold` override; then what was before.
pub(crate) struct TryFoldScope<'c> {
    cell: &'c RefCell<Option<(GenericParamId, Type)>>,
    outer: Option<(GenericParamId, Type)>,
}

impl Drop for TryFoldScope<'_> {
    fn drop(&mut self) {
        self.cell.replace(self.outer.take());
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The type of `ty` where it is a projection of the result of a short-circuiting fold being
    /// written: the result parameter, which names what stops its flow, or the flow of the same
    /// stop that goes on with what the projection names.
    pub(crate) fn folded_type(&self, ty: &Type) -> Option<TSType<'a>> {
        let (result, _) = self.try_fold.borrow().clone()?;
        let stop = || self.js.ty_ref(&self.generic_parameter(&result), Vec::new());
        Some(match folded(ty, &result)? {
            Folded::Residual => stop(),
            Folded::Flow(output) => self.runtime_type_with_arguments(
                RuntimeType::ControlFlow,
                vec![stop(), self.compile_type(output)],
            ),
        })
    }
}

impl TsCodegen<'_, '_> {
    /// Writes what follows as of `function`'s `try_fold` override, where it is one, until the
    /// scope ends.
    pub(crate) fn try_fold_scope(&self, function: &Function) -> TryFoldScope<'_> {
        TryFoldScope {
            outer: self.try_fold.replace(self.try_fold_override(function)),
            cell: &self.try_fold,
        }
    }
}
