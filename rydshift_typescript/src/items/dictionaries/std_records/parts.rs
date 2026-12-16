//! The record types of a unary operator, `Clone`, `ToOwned` and `Error`, and what a bound's
//! projection gives.

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;
use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Ty, Type, Tys};

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn clone_record_type(&self, ty: &Type) -> TSType<'a> {
        let clone = self.unary_record(TraitMethod::Clone, ty, ty, true);
        // A method, which checks its target bivariantly: the target of a type parameter is either
        // form of a `&mut`, of a concrete type the form it is held in.
        let clone_from = self.js.ty_literal(vec![self.js.optional_method_signature(
            TraitMethod::CloneFrom.as_str(),
            Vec::new(),
            vec![
                // The place it clones into, as a `&mut` of it is held: a reference, or the
                // object a value held as one is.
                JsParam {
                    name: "target".to_string(),
                    ty: Some(self.mutable_target(ty)),
                    optional: false,
                },
                JsParam {
                    name: "source".to_string(),
                    ty: Some(self.compile_type(ty)),
                    optional: false,
                },
                self.location_param(),
            ],
            self.js.ty_undefined(),
        )]);
        self.js.ty_intersection(vec![clone, clone_from])
    }

    /// `to_owned`, the impl's own `clone_into` where it writes one, and the record of `Owned`'s
    /// `Borrow` of `Self` at its member.
    pub(super) fn to_owned_record_type(&self, bound: &TraitRef, self_ty: &Type) -> TSType<'a> {
        let owned = Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: AssociatedTypeId::Std(StdAssociatedType::Owned),
        };
        let Some(member) =
            self.associated_bound_member_name(&AssociatedTypeId::Std(StdAssociatedType::Owned), 0)
        else {
            return self.js.ty_never();
        };
        let borrowed = TraitRef::of_types(
            TraitId::Std(StdTrait::View(ViewTrait::Borrow)),
            owned.clone(),
            vec![self_ty.clone()],
        );
        // A method, which checks its target bivariantly, as `cloneFrom`'s.
        let clone_into = self.js.ty_literal(vec![self.js.optional_method_signature(
            TraitMethod::CloneInto.as_str(),
            Vec::new(),
            vec![
                JsParam {
                    name: "value".to_string(),
                    ty: Some(self.compile_type(self_ty)),
                    optional: false,
                },
                JsParam {
                    name: "target".to_string(),
                    ty: Some(self.mutable_target(&owned)),
                    optional: false,
                },
            ],
            self.js.ty_undefined(),
        )]);
        self.js.ty_intersection(vec![
            self.unary_record(TraitMethod::ToOwned, self_ty, &owned, false),
            clone_into,
            self.js.ty_literal(vec![self.js.property_signature(
                &member,
                self.std_dictionary_type(&borrowed),
                true,
            )]),
        ])
    }

    /// The error that caused the value's, as a trait object, and the deprecated description and
    /// cause.
    pub(super) fn error_record_type(&self, self_ty: &Type) -> TSType<'a> {
        let value = Type::Reference {
            mutable: false,
            pointee: Ty::new(self_ty.clone()),
        };
        let caused = Type::Std(
            StdType::Option,
            Tys::new(vec![Type::Reference {
                mutable: false,
                pointee: Ty::new(Type::TraitObject(Box::new(TraitObject {
                    trait_id: TraitId::Std(StdTrait::Error),
                    arguments: Vec::new(),
                    associated: Vec::new(),
                }))),
            }]),
        );
        let text = Type::Reference {
            mutable: false,
            pointee: Ty::new(Type::Str),
        };
        self.js.ty_intersection(vec![
            self.unary_record(TraitMethod::Source, &value, &caused, false),
            self.unary_record(TraitMethod::Description, &value, &text, false),
            self.unary_record(TraitMethod::Cause, &value, &caused, false),
        ])
    }

    /// The record type of a one-operand method; one an impl may track its caller by takes where
    /// it is called last.
    pub(super) fn unary_record(
        &self,
        method: TraitMethod,
        input: &Type,
        output: &Type,
        located: bool,
    ) -> TSType<'a> {
        let mut params = vec![JsParam {
            name: RecordParameter::Value.as_str().to_string(),
            ty: Some(self.compile_type(input)),
            optional: false,
        }];
        params.extend(located.then(|| self.location_param()));
        // In an object's vtable the method checks its value bivariantly, and so holds the
        // record of whatever type the object was made of.
        if self.erasing_objects() {
            return self.js.ty_literal(vec![self.js.method_signature(
                method.as_str(),
                Vec::new(),
                params,
                self.compile_type(output),
            )]);
        }
        self.js.ty_object(vec![(
            method.as_str().to_string(),
            self.js.ty_function(params, self.compile_type(output)),
            true,
        )])
    }

    pub(super) fn projection_output(&self, bound: &TraitRef) -> Type {
        Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: AssociatedTypeId::Std(StdAssociatedType::Output),
        }
    }
}
