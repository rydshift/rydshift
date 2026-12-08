//! The record type of a bound on `Future`: its `poll`.

use oxc_ast::ast::TSType;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdType;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Ty, Type, Tys};

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    /// `poll`, of the future or the pinned borrow of it, with the context and where it is called.
    pub(super) fn future_record_type(&self, bound: &TraitRef) -> TSType<'a> {
        let output = Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: AssociatedTypeId::Std(StdAssociatedType::Output),
        };
        let pinned = Type::Reference {
            mutable: true,
            pointee: Ty::new(bound.self_ty.clone()),
        };
        let context = Type::Reference {
            mutable: true,
            pointee: Ty::new(Type::Std(StdType::Context, Tys::new(Vec::new()))),
        };
        self.js.ty_object(vec![(
            TraitMethod::Poll.as_str().to_string(),
            self.js.ty_function(
                vec![
                    JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(self.js.ty_union(vec![
                            self.compile_type(&bound.self_ty),
                            self.compile_type(&pinned),
                        ])),
                        optional: false,
                    },
                    JsParam {
                        name: RecordParameter::Right.as_str().to_string(),
                        ty: Some(self.compile_type(&context)),
                        optional: false,
                    },
                    self.location_param(),
                ],
                self.compile_type(&Type::Std(StdType::Poll, Tys::new(vec![output]))),
            ),
            true,
        )])
    }
}
