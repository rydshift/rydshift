//! The record type of a bound by `SliceIndex`: what an index reaches of the slice or text it
//! indexes, borrowed and lent.

use oxc_ast::ast::TSType;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::types::{Ty, Type};

use crate::TsCodegen;
use crate::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn slice_index_record_type(&self, bound: &TraitRef) -> TSType<'a> {
        let self_ty = &bound.self_ty;

        let container = bound.types().next().unwrap_or(self_ty);
        // An `Output` the item's bounds fix is that type, whose place a mutable borrow
        // of it is.
        let projected = self.projection_output(bound);
        let output = self
            .projections
            .borrow()
            .get(&projected)
            .cloned()
            .unwrap_or(projected);
        let borrowed = |mutable: bool, ty: &Type| {
            self.compile_type(&Type::Reference {
                mutable,
                pointee: Ty::new(ty.clone()),
            })
        };
        // One the item neither fixes nor names is whatever the index reaches, which the
        // item never reads as a type of its own.
        let named = match &output {
            Type::Projection { trait_ref, .. } => {
                matches!(trait_ref.self_ty, Type::TraitObject(_))
                    || self
                        .projection_names
                        .borrow()
                        .contains_key(&self.projection_key(&output))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Parameter(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Host(_) => true,
        };
        let (reached, lent) = if named {
            (borrowed(false, &output), borrowed(true, &output))
        } else {
            (self.js.ty_unknown(), self.js.ty_unknown())
        };
        self.runtime_type_with_arguments(
            RuntimeType::SliceIndexRecord,
            vec![
                borrowed(false, container),
                borrowed(true, container),
                self.compile_type(self_ty),
                reached,
                lent,
            ],
        )
    }
}
