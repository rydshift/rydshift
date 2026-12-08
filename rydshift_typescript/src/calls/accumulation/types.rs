//! The types of the records of `Sum`, `Product`, `Extend` and `FromIterator`, and of the records
//! of `Iterator` and `IntoIterator` their methods are handed.

use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::types::{AssociatedTypeId, IntType, StdAssociatedType, Ty, Type};

use super::super::super::TsCodegen;
use super::super::super::js::{Param as JsParam, TypeParam};
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::trait_records::TraitMethod;
use super::{MADE, TAKEN, TAKEN_RECORD};

impl<'a> TsCodegen<'_, 'a> {
    /// The type of the record of `bound`, a bound by `Sum`, `Product`, `Extend` or
    /// `FromIterator`: its method, generic over what it takes.
    pub(crate) fn accumulation_record_type(&self, bound: &TraitRef) -> TSType<'a> {
        let self_ty = &bound.self_ty;
        let argument = bound.types().next().unwrap_or(self_ty);
        let type_param = |name: &str| TypeParam {
            default: None,
            name: name.to_string(),
            constraint: None,
        };
        let iterable = || JsParam {
            name: TAKEN_RECORD.to_string(),
            ty: Some(self.iterable_dictionary(argument)),
            optional: false,
        };
        // `extend` takes the value it extends first; `sum` and `product` take an iterator, and
        // the others an iterable, which makes the iterator `Made`.
        let (method, mut params, taken_record, output) =
            if bound.trait_id == TraitId::Std(StdTrait::Extend) {
                (
                    TraitMethod::Extend,
                    vec![JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(self.compile_type(&Type::Reference {
                            mutable: true,
                            pointee: Ty::new(self_ty.clone()),
                        })),
                        optional: false,
                    }],
                    iterable(),
                    Type::Unit,
                )
            } else if bound.trait_id == TraitId::Std(StdTrait::FromIterator) {
                (
                    TraitMethod::FromIter,
                    Vec::new(),
                    iterable(),
                    self_ty.clone(),
                )
            } else if bound.trait_id == TraitId::Std(StdTrait::Sum) {
                let record = self.iterator_record_param(argument);
                (TraitMethod::Sum, Vec::new(), record, self_ty.clone())
            } else {
                let record = self.iterator_record_param(argument);
                (TraitMethod::Product, Vec::new(), record, self_ty.clone())
            };
        let mut type_params = vec![type_param(TAKEN)];
        if method != TraitMethod::Sum && method != TraitMethod::Product {
            type_params.push(type_param(MADE));
        }
        params.extend([
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            taken_record,
        ]);
        // Each method takes where it is called, which an impl that tracks its caller reports.
        params.push(self.location_param());
        params.push(self.taken_glue());
        let mut members = vec![self.js.method_signature(
            method.as_str(),
            type_params,
            params,
            self.compile_type(&output),
        )];
        // `extend_one` and `extend_reserve`, where the impl writes its own.
        if method == TraitMethod::Extend {
            let target = || JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(&Type::Reference {
                    mutable: true,
                    pointee: Ty::new(self_ty.clone()),
                })),
                optional: false,
            };
            let taken = |name: &str, ty: &Type| JsParam {
                name: name.to_string(),
                ty: Some(self.compile_type(ty)),
                optional: false,
            };
            members.push(self.js.optional_method_signature(
                "extendOne",
                Vec::new(),
                vec![target(), taken("item", argument), self.location_param()],
                self.compile_type(&Type::Unit),
            ));
            members.push(self.js.optional_method_signature(
                "extendReserve",
                Vec::new(),
                vec![
                    target(),
                    taken("additional", &Type::Int(IntType::Usize)),
                    self.location_param(),
                ],
                self.compile_type(&Type::Unit),
            ));
        }
        self.js.ty_literal(members)
    }

    /// `takenRecord`, the record of `Iterator` of `Taken`, which yields `item`.
    fn iterator_record_param(&self, item: &Type) -> JsParam<'a> {
        JsParam {
            name: TAKEN_RECORD.to_string(),
            ty: Some(self.iterator_dictionary(TAKEN, item)),
            optional: false,
        }
    }

    /// The record of `Iterator` of the type `iterator` names, which yields `item`, as a bound's
    /// is: its `next`, its hint where it has one, and the glue of its items.
    pub(super) fn iterator_dictionary(&self, iterator: &str, item: &Type) -> TSType<'a> {
        // Its `next`, its hint, and each of the impl's own methods the runtime reaches.
        let mut members =
            self.iterator_record_members_of(&|| self.js.ty_ref(iterator, Vec::new()), item.clone());
        members.extend(
            self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Item))
                .map(|glue| {
                    self.js
                        .optional_property_signature(&glue, self.value_glue(item))
                }),
        );
        self.js.ty_literal(members)
    }

    /// The record of `IntoIterator` of the type `Taken`, which makes a `Made` that yields
    /// `item`: its `into_iter`, the record of what that makes, and the glue of both.
    pub(super) fn iterable_dictionary(&self, item: &Type) -> TSType<'a> {
        let made = AssociatedTypeId::Std(StdAssociatedType::IntoIter);
        let mut members = vec![self.js.property_signature(
            TraitMethod::IntoIter.as_str(),
            self.js.ty_function(
                vec![JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                    optional: false,
                }],
                self.js.ty_ref(MADE, Vec::new()),
            ),
            true,
        )];
        members.extend(self.associated_bound_member_name(&made, 0).map(|member| {
            self.js
                .property_signature(&member, self.iterator_dictionary(MADE, item), true)
        }));
        members.extend(self.associated_drop_member_name(&made).map(|glue| {
            self.js.optional_property_signature(
                &glue,
                self.js.ty_function(
                    vec![JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(self.js.ty_ref(MADE, Vec::new())),
                        optional: false,
                    }],
                    self.js.ty_void(),
                ),
            )
        }));
        // The glue of `Item`, the trait's own associated type, which the record carries too.
        members.extend(
            self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Item))
                .map(|glue| {
                    self.js
                        .optional_property_signature(&glue, self.value_glue(item))
                }),
        );
        self.js.ty_literal(members)
    }

    /// `(value: T) => void` for `ty`.
    fn value_glue(&self, ty: &Type) -> TSType<'a> {
        self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(ty)),
                optional: false,
            }],
            self.js.ty_void(),
        )
    }
}
