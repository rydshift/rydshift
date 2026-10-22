//! The record type of a bound on a standard trait.

use crate::codegen::traits::Codegen;
use crate::codegen::typescript::TsCodegen;
use crate::codegen::typescript::js::Param as JsParam;
use crate::codegen::typescript::runtime::RuntimeType;
use crate::codegen::typescript::runtime::dynamic::AnyMember;
use crate::codegen::typescript::runtime::iterator::IteratorRecordMethod;
use crate::codegen::typescript::runtime::ordering::TraitMethod;
use crate::codegen::typescript::runtime::records::RecordParameter;
use crate::codegen::typescript::types::size_hint_type;
use crate::ir::call::TraitId;
use crate::ir::generics::TraitRef;
use crate::ir::std_item::fmt::FmtTrait;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::types::{AssociatedTypeId, IntType, StdAssociatedType, TraitObject, Type};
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
            // The conversion gives a `Result` of the converted value or the impl's `Error`.
            TraitId::Std(StdTrait::TryFrom) => {
                let error = Type::Projection {
                    trait_ref: Box::new(bound.clone()),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Error),
                };
                self.unary_record(
                    TraitMethod::TryFrom,
                    bound.arguments.first().unwrap_or(self_ty),
                    &Type::Std(StdType::Result, vec![self_ty.clone(), error]),
                )
            }
            TraitId::Std(StdTrait::TryInto) => {
                let error = Type::Projection {
                    trait_ref: Box::new(bound.clone()),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Error),
                };
                let target = bound.arguments.first().unwrap_or(self_ty).clone();
                self.unary_record(
                    TraitMethod::TryInto,
                    self_ty,
                    &Type::Std(StdType::Result, vec![target, error]),
                )
            }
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
                    let target = self.mutable_target(self_ty);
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
            TraitId::Std(StdTrait::IndexMut) => self.index_mut_record_type(bound),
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
            // The ends of the range.
            TraitId::Std(StdTrait::RangeBounds) => self.runtime_type_with_arguments(
                RuntimeType::RangeBoundsRecord,
                vec![
                    self.compile_type(self_ty),
                    self.compile_type(bound.arguments.first().unwrap_or(self_ty)),
                ],
            ),
            // The methods its impl writes; the runtime's defaults stand for the rest.
            TraitId::Std(StdTrait::Hasher) => self.runtime_type_with_arguments(
                RuntimeType::HasherRecord,
                vec![self.compile_type(self_ty)],
            ),
            // What makes a hasher, as the runtime's, from the state.
            TraitId::Std(StdTrait::BuildHasher) => self.runtime_type_with_arguments(
                RuntimeType::BuildHasher,
                vec![self.compile_type(self_ty)],
            ),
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
            // `next_back` and `len`, which join the record of `Iterator` of the same iterator.
            TraitId::Std(StdTrait::DoubleEndedIterator) => {
                let item = Type::Projection {
                    trait_ref: Box::new(TraitRef {
                        trait_id: TraitId::Std(StdTrait::Iterator),
                        self_ty: self_ty.clone(),
                        arguments: Vec::new(),
                    }),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Item),
                };
                self.iterator_method_record(
                    IteratorRecordMethod::NextBack,
                    self_ty,
                    &Type::Std(StdType::Option, vec![item]),
                )
            }
            // The identity of the type.
            TraitId::Std(StdTrait::Any) => self.js.ty_object(vec![(
                AnyMember::TypeId.as_str().to_string(),
                self.js.ty_string(),
                true,
            )]),
            TraitId::Std(
                StdTrait::Sum | StdTrait::Product | StdTrait::Extend | StdTrait::FromIterator,
            ) => self.accumulation_record_type(bound),
            TraitId::Std(StdTrait::ExactSizeIterator) => self.iterator_method_record(
                IteratorRecordMethod::Len,
                self_ty,
                &Type::Int(IntType::Usize),
            ),
            // The error that caused the value's, as a trait object.
            TraitId::Std(StdTrait::Error) => self.unary_record(
                TraitMethod::Source,
                &Type::Reference {
                    mutable: false,
                    pointee: Box::new(self_ty.clone()),
                },
                &Type::Std(
                    StdType::Option,
                    vec![Type::Reference {
                        mutable: false,
                        pointee: Box::new(Type::TraitObject(TraitObject {
                            trait_id: TraitId::Std(StdTrait::Error),
                            associated: Vec::new(),
                        })),
                    }],
                ),
            ),
            TraitId::Std(StdTrait::ToString) => self.unary_record(
                TraitMethod::ToString,
                self_ty,
                &Type::Std(StdType::String, Vec::new()),
            ),
            TraitId::Std(StdTrait::ToOwned) => self.unary_record(
                TraitMethod::ToOwned,
                self_ty,
                &Type::Projection {
                    trait_ref: Box::new(bound.clone()),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Owned),
                },
            ),
            // The method borrows `Self` and gives a borrow of the type it views it as. A mutable
            // borrow of a type parameter is a reference object or the value, so the method is a
            // signature, which checks its parameter both ways and takes the record of either.
            TraitId::Std(StdTrait::Deref | StdTrait::DerefMut) => self.deref_record_type(bound),
            TraitId::Std(StdTrait::View(view)) => {
                let borrow = |pointee: &Type| {
                    self.compile_type(&Type::Reference {
                        mutable: view.mutable(),
                        pointee: Box::new(pointee.clone()),
                    })
                };
                self.js.ty_literal(vec![self.js.method_signature(
                    TraitMethod::of_view(view).as_str(),
                    Vec::new(),
                    vec![JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(borrow(self_ty)),
                        optional: false,
                    }],
                    borrow(bound.arguments.first().unwrap_or(self_ty)),
                )])
            }
            // These traits have no runtime dictionary.
            TraitId::Std(
                StdTrait::Eq
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Send
                | StdTrait::Sync
                | StdTrait::Unpin
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::Drop
                | StdTrait::Fn
                | StdTrait::FnMut
                | StdTrait::FnOnce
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

    /// The record of a trait an iterator has beside `Iterator`, of its one method. An exact
    /// size iterator's `len` is Rust's where the impl does not write its own.
    fn iterator_method_record(
        &self,
        method: IteratorRecordMethod,
        iterator: &Type,
        output: &Type,
    ) -> TSType<'a> {
        let stepping = self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.compile_type(iterator)),
                optional: false,
            }],
            self.compile_type(output),
        );
        let member = method.as_str();
        self.js.ty_literal(vec![match method {
            IteratorRecordMethod::Len => self.js.optional_property_signature(member, stepping),
            IteratorRecordMethod::Next
            | IteratorRecordMethod::SizeHint
            | IteratorRecordMethod::NextBack => self.js.property_signature(member, stepping, true),
        }])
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

    pub(super) fn projection_output(&self, bound: &TraitRef) -> Type {
        Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: AssociatedTypeId::Std(StdAssociatedType::Output),
        }
    }
}
