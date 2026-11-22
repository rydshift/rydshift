//! The record type of a unary operator, and what a bound's projection gives.

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;
use oxc_ast::ast::TSType;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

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
