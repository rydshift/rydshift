//! The record type of a bound on a standard trait.

mod futures;
mod iterables;
mod parts;

use oxc_ast::ast::TSType;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::std_item::fmt::FmtTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::types::tried::standard_projections;
use rydshift_ir::types::{AssociatedTypeId, IntType, StdAssociatedType, TraitObject, Type};

use crate::TsCodegen;
use crate::js::Param as JsParam;
use crate::runtime::RuntimeType;
use crate::runtime::dynamic::AnyMember;
use crate::runtime::iterator::IteratorRecordMethod;
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn std_record_type(&self, bound: &TraitRef) -> TSType<'a> {
        let self_ty = &bound.self_ty;
        // A method an impl may track its caller by takes where it is called last.
        let binary = |method: TraitMethod, output: Type, located: bool| {
            let mut params = vec![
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
            ];
            params.extend(located.then(|| self.location_param()));
            self.js.ty_object(vec![(
                method.as_str().to_string(),
                self.js.ty_function(params, self.compile_type(&output)),
                true,
            )])
        };
        match bound.trait_id {
            TraitId::Std(StdTrait::Clone | StdTrait::Copy) => self.clone_record_type(self_ty),
            TraitId::Std(StdTrait::PartialEq) => {
                let compared = binary(TraitMethod::Eq, Type::Bool, true);
                let capability = self.js.ty_literal(vec![
                    self.js
                        .optional_property_signature("isEq", self.js.ty_boolean()),
                ]);
                self.js.ty_intersection(vec![compared, capability])
            }
            TraitId::Std(StdTrait::PartialOrd) => binary(
                TraitMethod::PartialCmp,
                Type::Std(StdType::Option, vec![Type::Std(StdType::Ordering, vec![])]),
                true,
            ),
            TraitId::Std(StdTrait::Ord) => binary(
                TraitMethod::Cmp,
                Type::Std(StdType::Ordering, vec![]),
                false,
            ),
            TraitId::Std(StdTrait::Default) => self.js.ty_object(vec![(
                TraitMethod::Default.as_str().to_string(),
                self.js.ty_function(Vec::new(), self.compile_type(self_ty)),
                true,
            )]),
            // A conversion through a bound hands its location to an impl that tracks its caller
            // (`rydshift_ir::located::bound_hands_location`).
            // The status the value ends the process with.
            TraitId::Std(StdTrait::Termination) => self.unary_record(
                TraitMethod::Report,
                self_ty,
                &Type::Std(StdType::ExitCode, Vec::new()),
                false,
            ),
            TraitId::Std(StdTrait::From) => self.unary_record(
                TraitMethod::From,
                bound.arguments.first().unwrap_or(self_ty),
                self_ty,
                true,
            ),
            TraitId::Std(StdTrait::Into) => self.unary_record(
                TraitMethod::Into,
                self_ty,
                bound.arguments.first().unwrap_or(self_ty),
                true,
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
                    true,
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
                    true,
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
                    false,
                )
            }
            TraitId::Std(StdTrait::Binary(op)) => match TraitMethod::of_binary(op) {
                Some(method) => binary(method, self.projection_output(bound), true),
                None => self.js.ty_never(),
            },
            TraitId::Std(StdTrait::Unary(op)) => self.unary_record(
                TraitMethod::of_unary(op),
                self_ty,
                &self.projection_output(bound),
                true,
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
                            self.location_param(),
                        ],
                        self.js.ty_undefined(),
                    )])
                }
                None => self.js.ty_never(),
            },
            TraitId::Std(StdTrait::Index) => {
                binary(TraitMethod::Index, self.projection_output(bound), true)
            }
            TraitId::Std(StdTrait::IndexMut) => self.index_mut_record_type(bound),
            TraitId::Std(StdTrait::Fmt(format)) => {
                // A method, which checks its value bivariantly: a vtable that erases the
                // object's type holds the record of whatever type it was made of.
                let formatter = self.runtime_type(RuntimeType::Formatter);
                let formatted = self.js.ty_literal(vec![self.js.method_signature(
                    TraitMethod::Fmt.as_str(),
                    Vec::new(),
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
                )]);
                if format == FmtTrait::Debug {
                    self.js.ty_intersection(vec![
                        formatted,
                        self.js.ty_literal(vec![self.js.optional_property_signature(
                            "trustedRandomAccess",
                            self.js.ty_boolean(),
                        )]),
                    ])
                } else {
                    formatted
                }
            }
            // A method, which checks its value bivariantly: a slice is handed in either form the
            // program holds one, which the record of its elements' sequence takes.
            TraitId::Std(StdTrait::Hash) => self.js.ty_literal(vec![self.js.method_signature(
                TraitMethod::Hash.as_str(),
                Vec::new(),
                vec![
                    JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(if matches!(self_ty, Type::Slice(_)) {
                            self.compile_type(&Type::Reference {
                                mutable: false,
                                pointee: Box::new(self_ty.clone()),
                            })
                        } else {
                            self.compile_type(self_ty)
                        }),
                        optional: false,
                    },
                    JsParam {
                        name: RecordParameter::Right.as_str().to_string(),
                        ty: Some(self.runtime_type(RuntimeType::Hasher)),
                        optional: false,
                    },
                ],
                self.js.ty_undefined(),
            )]),
            // What an index reaches of the slice or text it indexes, borrowed and lent.
            TraitId::Std(StdTrait::SliceIndex) => {
                let container = bound.arguments.first().unwrap_or(self_ty);
                // An `Output` the item's bounds fix is that type, whose place a mutable borrow
                // of it is.
                let projected = self.projection_output(bound);
                let output = self
                    .projections
                    .borrow()
                    .get(&projected)
                    .cloned()
                    .unwrap_or(projected);
                let borrowed = |mutable: bool, ty: &Type| {
                    self.compile_type(&Type::Reference {
                        mutable,
                        pointee: Box::new(ty.clone()),
                    })
                };
                self.runtime_type_with_arguments(
                    RuntimeType::SliceIndexRecord,
                    vec![
                        borrowed(false, container),
                        borrowed(true, container),
                        self.compile_type(self_ty),
                        borrowed(false, &output),
                        borrowed(true, &output),
                    ],
                )
            }
            // The ends of the range.
            TraitId::Std(StdTrait::RangeBounds) => self.runtime_type_with_arguments(
                RuntimeType::RangeBoundsRecord,
                vec![
                    self.compile_type(self_ty),
                    self.compile_type(bound.arguments.first().unwrap_or(self_ty)),
                ],
            ),
            // Its three methods, each taking the writer as its `&mut self` is held.
            TraitId::Std(StdTrait::FmtWrite) => self.runtime_type_with_arguments(
                RuntimeType::WriteRecord,
                vec![self.mutable_target(self_ty)],
            ),
            // Its four methods, each taking the writer as its `&mut self` is held, and the
            // count of what `write` takes as the program holds a `usize`.
            TraitId::Std(StdTrait::IoWrite) => self.runtime_type_with_arguments(
                RuntimeType::IoWriteRecord,
                vec![
                    self.mutable_target(self_ty),
                    self.compile_type(&Type::Int(IntType::Usize)),
                ],
            ),
            // Each method taking the reader as its `&mut self` is held, and counting as the
            // program holds a `usize`, or seeking as it holds a `u64`.
            TraitId::Std(StdTrait::IoRead) => self.runtime_type_with_arguments(
                RuntimeType::IoReadRecord,
                vec![
                    self.mutable_target(self_ty),
                    self.compile_type(&Type::Int(IntType::Usize)),
                ],
            ),
            TraitId::Std(StdTrait::BufRead) => self.runtime_type_with_arguments(
                RuntimeType::BufReadRecord,
                vec![
                    self.mutable_target(self_ty),
                    self.compile_type(&Type::Int(IntType::Usize)),
                ],
            ),
            TraitId::Std(StdTrait::Seek) => self.runtime_type_with_arguments(
                RuntimeType::SeekRecord,
                vec![
                    self.mutable_target(self_ty),
                    self.compile_type(&Type::Int(IntType::U64)),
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
            TraitId::Std(StdTrait::IntoIterator) => self.iterable_record_type(bound),
            TraitId::Std(StdTrait::Future) => self.future_record_type(bound),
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
                        pointee: Box::new(Type::TraitObject(Box::new(TraitObject {
                            trait_id: TraitId::Std(StdTrait::Error),
                            arguments: Vec::new(),
                            associated: Vec::new(),
                        }))),
                    }],
                ),
                false,
            ),
            TraitId::Std(StdTrait::ToString) => self.unary_record(
                TraitMethod::ToString,
                self_ty,
                &Type::Std(StdType::String, Vec::new()),
                false,
            ),
            TraitId::Std(StdTrait::ToOwned) => {
                let owned = Type::Projection {
                    trait_ref: Box::new(bound.clone()),
                    associated: AssociatedTypeId::Std(StdAssociatedType::Owned),
                };
                let Some(member) = self.associated_bound_member_name(
                    &AssociatedTypeId::Std(StdAssociatedType::Owned),
                    0,
                ) else {
                    return self.js.ty_never();
                };
                let borrowed = TraitRef {
                    trait_id: TraitId::Std(StdTrait::View(
                        rydshift_ir::std_item::traits::ViewTrait::Borrow,
                    )),
                    self_ty: owned.clone(),
                    arguments: vec![self_ty.clone()],
                };
                // The borrow of what it owns is the record of `Owned`'s `Borrow`, at its member.
                self.js.ty_intersection(vec![
                    self.unary_record(TraitMethod::ToOwned, self_ty, &owned, false),
                    self.js.ty_literal(vec![self.js.property_signature(
                        &member,
                        self.std_dictionary_type(&borrowed),
                        true,
                    )]),
                ])
            }
            // The method borrows `Self` and gives a borrow of the type it views it as. A mutable
            // borrow of a type parameter is a reference object or the value, so the method is a
            // signature, which checks its parameter both ways and takes the record of either.
            TraitId::Std(StdTrait::Deref | StdTrait::DerefMut) => self.deref_record_type(bound),
            TraitId::Std(StdTrait::View(view)) => {
                let borrow = |pointee: &Type| {
                    if !view.mutable() && matches!(pointee, Type::Slice(_)) {
                        self.mutable_target(pointee)
                    } else {
                        self.compile_type(&Type::Reference {
                            mutable: view.mutable(),
                            pointee: Box::new(pointee.clone()),
                        })
                    }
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
            // What generic code makes, takes apart and makes again of a `Try` type.
            TraitId::Std(
                trait_id @ (StdTrait::Try | StdTrait::FromResidual | StdTrait::Residual),
            ) => {
                // What the standard library's impls give is written as its type.
                let projected = |associated: StdAssociatedType| {
                    self.compile_type(&standard_projections(&Type::Projection {
                        trait_ref: Box::new(bound.clone()),
                        associated: AssociatedTypeId::Std(associated),
                    }))
                };
                let argument = || {
                    bound.arguments.first().map_or_else(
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
            // These traits have no runtime dictionary.
            TraitId::Std(
                StdTrait::Eq
                | StdTrait::StructuralPartialEq
                | StdTrait::TrivialClone
                | StdTrait::Freeze
                | StdTrait::Tuple
                | StdTrait::FusedIterator
                | StdTrait::TrustedLen
                | StdTrait::Sized
                | StdTrait::MetaSized
                | StdTrait::Send
                | StdTrait::UnwindSafe
                | StdTrait::RefUnwindSafe
                | StdTrait::Sync
                | StdTrait::Unpin
                | StdTrait::ConstParamTy
                | StdTrait::DerefPure
                | StdTrait::AtomicPrimitive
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
}
