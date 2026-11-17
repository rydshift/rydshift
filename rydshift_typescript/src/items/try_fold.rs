//! An impl's own `Iterator::try_fold` or `DoubleEndedIterator::try_rfold`, whose result the
//! runtime's hands as a `ControlFlow`: its function and the member of its impl's record are
//! written alike.

use std::cell::RefCell;

use rydshift_ir::generics::GenericParamId;
use rydshift_ir::item::Function;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
impl TsCodegen<'_, '_> {
    /// The result parameter and accumulated type of `function` where it overrides
    /// `Iterator::try_fold` or `DoubleEndedIterator::try_rfold`, whose result the runtime's
    /// hands as a `ControlFlow`.
    pub(crate) fn try_fold_override(&self, function: &Function) -> Option<(GenericParamId, Type)> {
        let is_try_fold = self
            .krate
            .symbols
            .get(function.symbol)
            .is_some_and(|symbol| matches!(symbol.name.as_str(), "try_fold" | "try_rfold"));
        if !is_try_fold {
            return None;
        }
        match &function.output {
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
