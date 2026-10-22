//! The record types of bounds whose methods borrow `Self` mutably or give a borrow of a place:
//! `Deref`, `DerefMut` and `IndexMut`.

use oxc_ast::ast::TSType;

use crate::codegen::traits::Codegen;
use crate::codegen::typescript::TsCodegen;
use crate::codegen::typescript::js::Param as JsParam;
use crate::codegen::typescript::runtime::RuntimeType;
use crate::codegen::typescript::runtime::ordering::TraitMethod;
use crate::codegen::typescript::runtime::records::RecordParameter;
use crate::ir::call::TraitId;
use crate::ir::generics::TraitRef;
use crate::ir::std_item::StdTrait;
use crate::ir::std_item::traits::supertrait_projection;
use crate::ir::types::{StdAssociatedType, Type};

impl<'a> TsCodegen<'_, 'a> {
    /// A mutable borrow of `self_ty`, or what a method gives as one: a reference object for a
    /// value-like type and the object itself otherwise, and either for a type parameter, which
    /// a method signature checks both ways, so the record of either fits.
    pub(super) fn mutable_target(&self, self_ty: &Type) -> TSType<'a> {
        if matches!(self_ty, Type::Parameter(_) | Type::Projection { .. }) {
            self.js.ty_union(vec![
                self.compile_type(self_ty),
                self.runtime_type_with_arguments(
                    RuntimeType::Ref,
                    vec![self.compile_type(self_ty)],
                ),
            ])
        } else {
            self.compile_type(&Type::Reference {
                mutable: true,
                pointee: Box::new(self_ty.clone()),
            })
        }
    }

    /// `Deref` or `DerefMut`: the method borrows `Self` and gives a borrow of its `Target`,
    /// which `DerefMut` shares with its supertrait.
    pub(super) fn deref_record_type(&self, bound: &TraitRef) -> TSType<'a> {
        let self_ty = &bound.self_ty;
        let mutable = bound.trait_id == TraitId::Std(StdTrait::DerefMut);
        let (method, borrowed) = if mutable {
            (TraitMethod::DerefMut, self.mutable_target(self_ty))
        } else {
            (
                TraitMethod::Deref,
                self.compile_type(&Type::Reference {
                    mutable: false,
                    pointee: Box::new(self_ty.clone()),
                }),
            )
        };
        self.place_record_type(
            method,
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(borrowed),
                optional: false,
            }],
            &supertrait_projection(bound, StdTrait::Deref, StdAssociatedType::Target),
            mutable,
        )
    }

    /// `IndexMut`: the method borrows `Self` mutably and gives a mutable borrow of the output
    /// of its supertrait `Index`.
    pub(super) fn index_mut_record_type(&self, bound: &TraitRef) -> TSType<'a> {
        let self_ty = &bound.self_ty;
        self.place_record_type(
            TraitMethod::IndexMut,
            vec![
                JsParam {
                    name: RecordParameter::Left.as_str().to_string(),
                    ty: Some(self.mutable_target(self_ty)),
                    optional: false,
                },
                JsParam {
                    name: RecordParameter::Right.as_str().to_string(),
                    ty: Some(self.compile_type(bound.arguments.first().unwrap_or(self_ty))),
                    optional: false,
                },
            ],
            &supertrait_projection(bound, StdTrait::Index, StdAssociatedType::Output),
            true,
        )
    }

    /// The record type of a place trait's one method, which gives a borrow of what the
    /// supertrait names, mutable or not.
    fn place_record_type(
        &self,
        method: TraitMethod,
        params: Vec<JsParam<'a>>,
        borrowed: &Type,
        mutable: bool,
    ) -> TSType<'a> {
        // What an equality binds the projection to decides how it is borrowed.
        let bound = self.projections.borrow().get(borrowed).cloned();
        let output = if mutable {
            self.mutable_target(bound.as_ref().unwrap_or(borrowed))
        } else {
            self.compile_type(&Type::Reference {
                mutable,
                pointee: Box::new(borrowed.clone()),
            })
        };
        self.js.ty_literal(vec![self.js.method_signature(
            method.as_str(),
            Vec::new(),
            params,
            output,
        )])
    }
}
