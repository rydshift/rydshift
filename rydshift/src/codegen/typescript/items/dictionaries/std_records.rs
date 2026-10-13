//! The record type of a bound on a standard trait.

use crate::codegen::traits::Codegen;
use crate::codegen::typescript::TsCodegen;
use crate::codegen::typescript::js::Param as JsParam;
use crate::codegen::typescript::runtime::RuntimeType;
use crate::codegen::typescript::runtime::iterator::IteratorRecordMethod;
use crate::codegen::typescript::runtime::ordering::TraitMethod;
use crate::codegen::typescript::runtime::records::RecordParameter;
use crate::ir::call::TraitId;
use crate::ir::generics::TraitRef;
use crate::ir::std_item::fmt::FmtTrait;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::types::{AssociatedTypeId, StdAssociatedType, Type};
use oxc_ast::ast::TSType;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn std_record_type(&self, bound: &TraitRef) -> TSType<'a> {
        let self_ty = &bound.self_ty;
        let binary = |method: TraitMethod, output: Type| {
            self.js.ty_object(vec![(
                method.as_str().to_string(),
                self.js.ty_function(
                    vec![
                        JsParam {
                            name: RecordParameter::Left.as_str().to_string(),
                            ty: Some(self.compile_type(self_ty)),
                            optional: false,
                        },
                        JsParam {
                            name: RecordParameter::Right.as_str().to_string(),
                            ty: Some(self.compile_type(bound.arguments.first().unwrap_or(self_ty))),
                            optional: false,
                        },
                    ],
                    self.compile_type(&output),
                ),
                true,
            )])
        };
        match bound.trait_id {
            TraitId::Std(StdTrait::Clone | StdTrait::Copy) => {
                self.unary_record(TraitMethod::Clone, self_ty, self_ty)
            }
            TraitId::Std(StdTrait::PartialEq) => binary(TraitMethod::Eq, Type::Bool),
            TraitId::Std(StdTrait::PartialOrd) => binary(
                TraitMethod::PartialCmp,
                Type::Std(StdType::Option, vec![Type::Std(StdType::Ordering, vec![])]),
            ),
            TraitId::Std(StdTrait::Ord) => {
                binary(TraitMethod::Cmp, Type::Std(StdType::Ordering, vec![]))
            }
            TraitId::Std(StdTrait::Default) => self.js.ty_object(vec![(
                TraitMethod::Default.as_str().to_string(),
                self.js.ty_function(Vec::new(), self.compile_type(self_ty)),
                true,
            )]),
            TraitId::Std(StdTrait::From) => self.unary_record(
                TraitMethod::From,
                bound.arguments.first().unwrap_or(self_ty),
                self_ty,
            ),
            TraitId::Std(StdTrait::FromStr) => {
                let error = Type::Projection {
                    trait_ref: Box::new(bound.clone()),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Err),
                };
                self.unary_record(
                    TraitMethod::FromStr,
                    &Type::Str,
                    &Type::Std(StdType::Result, vec![self_ty.clone(), error]),
                )
            }
            TraitId::Std(StdTrait::Binary(op)) => match TraitMethod::of_binary(op) {
                Some(method) => binary(method, self.projection_output(bound)),
                None => self.js.ty_never(),
            },
            TraitId::Std(StdTrait::Unary(op)) => self.unary_record(
                TraitMethod::of_unary(op),
                self_ty,
                &self.projection_output(bound),
            ),
            // The target is a mutable borrow of `Self`: a reference object for a value-like
            // type and the object itself otherwise, and either for a type parameter. A method
            // signature checks its parameters both ways, so the record of one fits.
            TraitId::Std(StdTrait::Assign(op)) => match TraitMethod::of_assign(op) {
                Some(method) => {
                    let target = Type::Reference {
                        mutable: true,
                        pointee: Box::new(self_ty.clone()),
                    };
                    let target = if matches!(self_ty, Type::Parameter(_) | Type::Projection { .. })
                    {
                        self.js.ty_union(vec![
                            self.compile_type(self_ty),
                            self.runtime_type_with_arguments(
                                RuntimeType::Ref,
                                vec![self.compile_type(self_ty)],
                            ),
                        ])
                    } else {
                        self.compile_type(&target)
                    };
                    self.js.ty_literal(vec![self.js.method_signature(
                        method.as_str(),
                        Vec::new(),
                        vec![
                            JsParam {
                                name: RecordParameter::Left.as_str().to_string(),
                                ty: Some(target),
                                optional: false,
                            },
                            JsParam {
                                name: RecordParameter::Right.as_str().to_string(),
                                ty: Some(
                                    self.compile_type(bound.arguments.first().unwrap_or(self_ty)),
                                ),
                                optional: false,
                            },
                        ],
                        self.js.ty_undefined(),
                    )])
                }
                None => self.js.ty_never(),
            },
            TraitId::Std(StdTrait::Index) => {
                binary(TraitMethod::Index, self.projection_output(bound))
            }
            TraitId::Std(StdTrait::IndexMut) => {
                let output = Type::Reference {
                    mutable: true,
                    pointee: Box::new(self.projection_output(bound)),
                };
                binary(TraitMethod::IndexMut, output)
            }
            TraitId::Std(StdTrait::Fmt(
                FmtTrait::Display
                | FmtTrait::Debug
                | FmtTrait::Octal
                | FmtTrait::LowerHex
                | FmtTrait::UpperHex
                | FmtTrait::Binary
                | FmtTrait::LowerExp
                | FmtTrait::UpperExp,
            )) => {
                let formatter = self.runtime_type(RuntimeType::Formatter);
                self.js.ty_object(vec![(
                    TraitMethod::Fmt.as_str().to_string(),
                    self.js.ty_function(
                        vec![
                            JsParam {
                                name: RecordParameter::Value.as_str().to_string(),
                                ty: Some(self.compile_type(self_ty)),
                                optional: false,
                            },
                            JsParam {
                                name: RecordParameter::Formatter.as_str().to_string(),
                                ty: Some(formatter),
                                optional: false,
                            },
                        ],
                        self.js.ty_unknown(),
                    ),
                    true,
                )])
            }
            TraitId::Std(StdTrait::Hash) => self.js.ty_object(vec![(
                TraitMethod::Hash.as_str().to_string(),
                self.js.ty_function(
                    vec![
                        JsParam {
                            name: RecordParameter::Value.as_str().to_string(),
                            ty: Some(self.compile_type(self_ty)),
                            optional: false,
                        },
                        JsParam {
                            name: RecordParameter::Right.as_str().to_string(),
                            ty: Some(self.runtime_type(RuntimeType::Hasher)),
                            optional: false,
                        },
                    ],
                    self.js.ty_undefined(),
                ),
                true,
            )]),
            TraitId::Std(StdTrait::Hasher) => self.js.ty_object(Vec::new()),
            TraitId::Std(StdTrait::Iterator) => {
                let item = Type::Projection {
                    trait_ref: Box::new(bound.clone()),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Item),
                };
                let next_ty = self.js.ty_function(
                    vec![JsParam {
                        name: RecordParameter::Iterator.as_str().to_string(),
                        ty: Some(self.compile_type(self_ty)),
                        optional: false,
                    }],
                    self.compile_type(&Type::Std(StdType::Option, vec![item])),
                );
                self.js.ty_object(vec![(
                    IteratorRecordMethod::Next.as_str().to_string(),
                    next_ty,
                    true,
                )])
            }
            TraitId::Std(StdTrait::Future) => {
                let output = Type::Projection {
                    trait_ref: Box::new(bound.clone()),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Output),
                };
                let pinned = Type::Reference {
                    mutable: true,
                    pointee: Box::new(self_ty.clone()),
                };
                let context = Type::Reference {
                    mutable: true,
                    pointee: Box::new(Type::Std(StdType::Context, Vec::new())),
                };
                self.js.ty_object(vec![(
                    TraitMethod::Poll.as_str().to_string(),
                    self.js.ty_function(
                        vec![
                            JsParam {
                                name: RecordParameter::Value.as_str().to_string(),
                                ty: Some(self.js.ty_union(vec![
                                    self.compile_type(self_ty),
                                    self.compile_type(&pinned),
                                ])),
                                optional: false,
                            },
                            JsParam {
                                name: RecordParameter::Right.as_str().to_string(),
                                ty: Some(self.compile_type(&context)),
                                optional: false,
                            },
                        ],
                        self.compile_type(&Type::Std(StdType::Poll, vec![output])),
                    ),
                    true,
                )])
            }
            // These traits have no runtime dictionary.
            TraitId::Std(
                StdTrait::Eq
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Deref
                | StdTrait::DerefMut
                | StdTrait::Into
                | StdTrait::TryFrom
                | StdTrait::TryInto
                | StdTrait::IntoIterator
                | StdTrait::FromIterator
                | StdTrait::Drop
                | StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
                | StdTrait::Error
                | StdTrait::Destruct,
            ) => self.js.ty_never(),
            // This function only types standard dictionaries.
            TraitId::User(_) => self.js.ty_never(),
        }
    }

    fn unary_record(&self, method: TraitMethod, input: &Type, output: &Type) -> TSType<'a> {
        self.js.ty_object(vec![(
            method.as_str().to_string(),
            self.js.ty_function(
                vec![JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.compile_type(input)),
                    optional: false,
                }],
                self.compile_type(output),
            ),
            true,
        )])
    }

    fn projection_output(&self, bound: &TraitRef) -> Type {
        Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: AssociatedTypeId::Std(StdAssociatedType::Output),
        }
    }
}
