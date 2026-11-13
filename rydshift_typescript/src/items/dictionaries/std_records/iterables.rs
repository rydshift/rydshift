//! The record type of an `IntoIterator` bound: what makes the iterator, the record of the
//! iterator it makes, and the glue of its items.

use oxc_ast::ast::TSType;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn iterable_record_type(&self, bound: &TraitRef) -> TSType<'a> {
        let self_ty = &bound.self_ty;
        let projection = |associated: StdAssociatedType| Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: AssociatedTypeId::Std(associated),
        };
        let made = projection(StdAssociatedType::IntoIter);
        let into_iter = self.js.property_signature(
            TraitMethod::IntoIter.as_str(),
            self.js.ty_function(
                vec![JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.compile_type(self_ty)),
                    optional: false,
                }],
                self.compile_type(&made),
            ),
            true,
        );
        let stepped = self
            .associated_bound_member_name(&AssociatedTypeId::Std(StdAssociatedType::IntoIter), 0)
            .map(|member| {
                let item = projection(StdAssociatedType::Item);
                // The record carries the glue of the items, as an `Iterator` bound's does.
                let mut members = self.iterator_record_members(&made, item.clone());
                members.extend(
                    self.associated_drop_member_name(&AssociatedTypeId::Std(
                        StdAssociatedType::Item,
                    ))
                    .map(|glue| {
                        self.js.optional_property_signature(
                            &glue,
                            self.js.ty_function(
                                vec![JsParam {
                                    name: RecordParameter::Value.as_str().to_string(),
                                    ty: Some(self.compile_type(&item)),
                                    optional: false,
                                }],
                                self.js.ty_void(),
                            ),
                        )
                    }),
                );
                self.js
                    .property_signature(&member, self.js.ty_literal(members), true)
            });
        // The record carries the glue of `Item` too, the trait's own associated type.
        let item_glue = self
            .associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Item))
            .map(|glue| {
                self.js.optional_property_signature(
                    &glue,
                    self.js.ty_function(
                        vec![JsParam {
                            name: RecordParameter::Value.as_str().to_string(),
                            ty: Some(self.compile_type(&projection(StdAssociatedType::Item))),
                            optional: false,
                        }],
                        self.js.ty_void(),
                    ),
                )
            });
        self.js.ty_literal(
            std::iter::once(into_iter)
                .chain(stepped)
                .chain(item_glue)
                .collect(),
        )
    }
}
