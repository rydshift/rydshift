//! The record types of `Try`, `FromResidual` and `Residual`.

use oxc_ast::ast::TSType;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::tried::standard_projections;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::TsCodegen;
use crate::runtime::types::RuntimeType;

impl<'a> TsCodegen<'_, 'a> {
    /// What generic code makes, takes apart and makes again of a `Try` type, by `trait_id`, one
    /// of the three, of `bound`.
    pub(super) fn try_record_type(&self, trait_id: StdTrait, bound: &TraitRef) -> TSType<'a> {
        let self_ty = &bound.self_ty;
        // What the standard library's impls give is written as its type.
        let projected = |associated: StdAssociatedType| {
            self.compile_type(&standard_projections(&Type::Projection {
                trait_ref: Box::new(bound.clone()),
                associated: AssociatedTypeId::Std(associated),
            }))
        };
        let argument = || {
            bound.types().next().map_or_else(
                || self.js.ty_never(),
                |argument| self.compile_type(argument),
            )
        };
        let (record, arguments) = if trait_id == StdTrait::Try {
            (
                RuntimeType::TryRecord,
                vec![
                    self.compile_type(self_ty),
                    projected(StdAssociatedType::Output),
                    projected(StdAssociatedType::Residual),
                ],
            )
        } else if trait_id == StdTrait::FromResidual {
            (
                RuntimeType::FromResidualRecord,
                vec![self.compile_type(self_ty), argument()],
            )
        } else {
            (
                RuntimeType::ResidualRecord,
                vec![
                    argument(),
                    projected(StdAssociatedType::TryType),
                    self.compile_type(self_ty),
                ],
            )
        };
        self.runtime_type_with_arguments(record, arguments)
    }
}
