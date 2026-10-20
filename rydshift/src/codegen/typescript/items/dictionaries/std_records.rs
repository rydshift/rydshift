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
use crate::ir::types::{AssociatedTypeId, IntType, StdAssociatedType, Type};
use oxc_ast::ast::{TSSignature, TSType};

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
            TraitId::Std(StdTrait::Into) => self.unary_record(
                TraitMethod::Into,
                self_ty,
                bound.arguments.first().unwrap_or(self_ty),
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
            TraitId::Std(StdTrait::Iterator) => self.js.ty_literal(self.iterator_record_members(
                self_ty,
                Type::Projection {
                    trait_ref: Box::new(bound.clone()),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Item),
                },
            )),
            // `into_iter`, and the record of `Iterator` of what it makes, which yields `Item`.
            TraitId::Std(StdTrait::IntoIterator) => {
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
                    .associated_bound_member_name(
                        &AssociatedTypeId::Std(StdAssociatedType::IntoIter),
                        0,
                    )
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
                self.js
                    .ty_literal(std::iter::once(into_iter).chain(stepped).collect())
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
                | StdTrait::TryFrom
                | StdTrait::TryInto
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

    /// The members of the record of `Iterator` of `iterator`, which yields `item`: its `next`,
    /// and its own `size_hint` where it overrides it.
    fn iterator_record_members(&self, iterator: &Type, item: Type) -> Vec<TSSignature<'a>> {
        let taking_iterator = |output: TSType<'a>| {
            self.js.ty_function(
                vec![JsParam {
                    name: RecordParameter::Iterator.as_str().to_string(),
                    ty: Some(self.compile_type(iterator)),
                    optional: false,
                }],
                output,
            )
        };
        vec![
            self.js.property_signature(
                IteratorRecordMethod::Next.as_str(),
                taking_iterator(self.compile_type(&Type::Std(StdType::Option, vec![item]))),
                true,
            ),
            self.js.optional_property_signature(
                IteratorRecordMethod::SizeHint.as_str(),
                taking_iterator(self.compile_type(&size_hint_type())),
            ),
        ]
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

/// `(usize, Option<usize>)`, what `Iterator::size_hint` gives.
pub(in crate::codegen::typescript) fn size_hint_type() -> Type {
    let usize = Type::Int(IntType::Usize);
    Type::Tuple(vec![usize.clone(), Type::Std(StdType::Option, vec![usize])])
}
