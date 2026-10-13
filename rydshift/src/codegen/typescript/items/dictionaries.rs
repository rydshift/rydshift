//! TypeScript types for proof dictionaries passed to generic items.

use oxc_ast::ast::{TSSignature, TSType};

use super::super::TsCodegen;
use super::super::calls::records::runtime_bound;
use super::super::drops::carries_associated_glue;
use super::super::js::{Param as JsParam, TypeParam};
use super::super::names::value_case;
use super::super::naming::associated_bound_member;
use super::super::runtime::RuntimeType;
use super::super::runtime::dynamic::DynDrop;
use super::super::runtime::iterator::IteratorRecordMethod;
use super::super::runtime::ordering::{TraitMethod, TraitRecordMember};
use super::super::runtime::records::RecordParameter;
use super::substitutions::{mentions_self, substitute_trait_ref, substitute_trait_type};
use crate::codegen::traits::Codegen;
use crate::ir::call::TraitId;
use crate::ir::generics::TraitRef;
use crate::ir::std_item::fmt::FmtTrait;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::symbol::{SpanId, SymbolId};
use crate::ir::types::{AssociatedTypeId, StdAssociatedType, TraitObject, Type};

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn user_dyn_dictionary_type(
        &self,
        trait_id: SymbolId,
    ) -> TSType<'a> {
        let Some(trait_item) = self.index.user_trait(TraitId::User(trait_id)) else {
            return self.js.ty_never();
        };
        let methods = trait_item.methods.iter().filter_map(|method| {
            let symbol = self.krate.symbols.get(method.symbol)?;
            let params = method
                .params
                .iter()
                .enumerate()
                .map(|(index, ty)| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(if mentions_self(ty) {
                        self.js.ty_unknown()
                    } else {
                        self.compile_type(ty)
                    }),
                    optional: false,
                })
                .collect();
            let output = if mentions_self(&method.output) {
                self.js.ty_unknown()
            } else {
                self.compile_type(&method.output)
            };
            let own = self.member_generics(&method.generics, &TraitRef::clone, 0, 0);
            Some(self.js.method_signature(
                &value_case(&symbol.name),
                TypeParam::unconstrained(&own.type_params),
                params,
                output,
            ))
        });
        self.js.ty_literal(methods.collect())
    }

    /// The type of a trait object's vtable. `None` for a standard trait whose objects are only
    /// handed to the runtime.
    pub(in crate::codegen::typescript) fn dyn_vtable_type(
        &self,
        object: &TraitObject,
    ) -> Option<TSType<'a>> {
        match object.trait_id {
            TraitId::User(symbol) => Some(self.user_dyn_vtable_type(symbol)),
            TraitId::Std(StdTrait::Future) => Some(self.future_vtable_type(object)),
            TraitId::Std(_) => None,
        }
    }

    /// The vtable of `dyn Future<Output = T>`: `poll` on the value it erases.
    fn future_vtable_type(&self, object: &TraitObject) -> TSType<'a> {
        let js = &self.js;
        let output = object
            .associated
            .iter()
            .find(|(id, _)| *id == AssociatedTypeId::Std(StdAssociatedType::Output))
            .map_or(Type::Never, |(_, output)| output.clone());
        let context_ref = Type::Reference {
            mutable: true,
            pointee: Box::new(Type::Std(StdType::Context, Vec::new())),
        };
        let poll = || {
            js.method_signature(
                TraitMethod::Poll.as_str(),
                Vec::new(),
                vec![
                    JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(js.ty_unknown()),
                        optional: false,
                    },
                    JsParam {
                        name: RecordParameter::Right.as_str().to_string(),
                        ty: Some(self.compile_type(&context_ref)),
                        optional: false,
                    },
                ],
                self.compile_type(&Type::Std(StdType::Poll, vec![output.clone()])),
            )
        };
        let drop = js.optional_method_signature(
            DynDrop::Glue.as_str(),
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(js.ty_never()),
                optional: false,
            }],
            js.ty_void(),
        );
        js.ty_intersection(vec![
            js.ty_literal(vec![poll()]),
            js.ty_object(vec![(
                TraitRecordMember::Future.as_str().to_string(),
                js.ty_literal(vec![poll()]),
                true,
            )]),
            js.ty_literal(vec![drop]),
        ])
    }

    pub(in crate::codegen::typescript) fn user_dyn_vtable_type(
        &self,
        trait_id: SymbolId,
    ) -> TSType<'a> {
        let Some(trait_item) = self.index.user_trait(TraitId::User(trait_id)) else {
            return self.js.ty_never();
        };
        let span = self
            .krate
            .symbols
            .get(trait_id)
            .map_or(SpanId(0), |symbol| symbol.span);
        let own = self.krate.symbols.get(trait_id).map(|symbol| {
            (
                symbol.name.clone(),
                self.user_dyn_dictionary_type(trait_id),
                true,
            )
        });
        let keyed = own
            .into_iter()
            .chain(trait_item.supertraits.iter().filter_map(|supertrait| {
                if !runtime_bound(supertrait.trait_id) {
                    return None;
                }
                let name = self.vtable_member(supertrait.trait_id, span)?;
                let record = match supertrait.trait_id {
                    TraitId::User(symbol) => self.user_dyn_dictionary_type(symbol),
                    // The record of the concrete type, whose values the vtable alone knows.
                    TraitId::Std(_) => self.std_dictionary_type(&TraitRef {
                        trait_id: supertrait.trait_id,
                        self_ty: Type::Never,
                        arguments: Vec::new(),
                    }),
                };
                Some((name, record, true))
            }))
            .collect();
        // The glue that drops the value, on a trait object that owns one with drop glue.
        let drop = self.js.optional_method_signature(
            DynDrop::Glue.as_str(),
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.js.ty_never()),
                optional: false,
            }],
            self.js.ty_void(),
        );
        self.js.ty_intersection(vec![
            self.user_dyn_dictionary_type(trait_id),
            self.js.ty_object(keyed),
            self.js.ty_literal(vec![drop]),
        ])
    }

    pub(super) fn user_dictionary_type(&self, trait_id: SymbolId, bound: &TraitRef) -> TSType<'a> {
        let Some(trait_item) = self.index.user_trait(TraitId::User(trait_id)) else {
            return self.js.ty_never();
        };
        let methods = trait_item.methods.iter().filter_map(|method| {
            let symbol = self.krate.symbols.get(method.symbol)?;
            let mut params: Vec<JsParam<'a>> = method
                .params
                .iter()
                .enumerate()
                .map(|(index, ty)| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(self.receiver_type(ty, &substitute_trait_type(ty, trait_item, bound))),
                    optional: false,
                })
                .collect();
            // What the method takes for the generics it declares itself.
            let own = self.member_generics(
                &method.generics,
                &|own_bound| substitute_trait_ref(own_bound, trait_item, bound),
                trait_item.generics.bounds.len(),
                Self::glue_parameter_count(&trait_item.generics),
            );
            let type_params = TypeParam::unconstrained(&own.type_params);
            params.extend(own.into_params());
            // A method signature checks its parameters both ways, so the record of an impl,
            // whose `&mut Self` is one representation, fits a parameter that allows either.
            Some(self.js.method_signature(
                &value_case(&symbol.name),
                type_params,
                params,
                self.compile_type(&substitute_trait_type(&method.output, trait_item, bound)),
            ))
        });
        let constants = trait_item
            .associated_constants
            .iter()
            .filter_map(|constant| {
                self.krate.symbols.get(constant.symbol).map(|symbol| {
                    (
                        value_case(&symbol.name),
                        self.compile_type(&substitute_trait_type(&constant.ty, trait_item, bound)),
                        true,
                    )
                })
            });
        let supertraits = trait_item.supertraits.iter().filter_map(|supertrait| {
            let selected = substitute_trait_ref(supertrait, trait_item, bound);
            if !runtime_bound(selected.trait_id) {
                return None;
            }
            let span = self.krate.symbols.get(trait_item.symbol)?.span;
            let name = self.trait_record_member(selected.trait_id, span)?;
            let ty = match selected.trait_id {
                TraitId::User(symbol) => self.user_dictionary_type(symbol, &selected),
                TraitId::Std(_) => self.std_dictionary_type(&selected),
            };
            Some((name, ty, true))
        });
        let associated_bounds = trait_item.associated_types.iter().flat_map(|associated| {
            associated
                .bounds
                .iter()
                .enumerate()
                .filter_map(|(bound_index, associated_bound)| {
                    if !runtime_bound(associated_bound.trait_id) {
                        return None;
                    }
                    let selected = substitute_trait_ref(associated_bound, trait_item, bound);
                    let name = self.associated_bound_member_name(&associated.id, bound_index)?;
                    let ty = match selected.trait_id {
                        TraitId::User(symbol) => self.user_dictionary_type(symbol, &selected),
                        TraitId::Std(_) => self.std_dictionary_type(&selected),
                    };
                    Some((name, ty, true))
                })
        });
        // The glue of each associated type, where the impl's type for it has some.
        let associated_drops = trait_item
            .associated_types
            .iter()
            .filter_map(|associated| self.associated_drop_signature(bound, &associated.id));
        self.js.ty_literal(
            methods
                .chain(
                    constants
                        .chain(supertraits)
                        .chain(associated_bounds)
                        .map(|(key, ty, readonly)| self.js.property_signature(&key, ty, readonly)),
                )
                .chain(associated_drops)
                .collect(),
        )
    }

    /// `Name_drop?: (value: T) => void`: the member of a record of `bound` that holds the drop
    /// glue of the associated type `T`.
    pub(in crate::codegen::typescript) fn associated_drop_signature(
        &self,
        bound: &TraitRef,
        associated: &AssociatedTypeId,
    ) -> Option<TSSignature<'a>> {
        let projection = Type::Projection {
            trait_ref: Box::new(bound.clone()),
            associated: associated.clone(),
        };
        let glue = self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(&projection)),
                optional: false,
            }],
            self.js.ty_void(),
        );
        Some(
            self.js
                .optional_property_signature(&self.associated_drop_member_name(associated)?, glue),
        )
    }

    pub(in crate::codegen::typescript) fn associated_bound_member_name(
        &self,
        associated: &AssociatedTypeId,
        bound_index: usize,
    ) -> Option<String> {
        let name = match associated {
            AssociatedTypeId::User(symbol) => self.krate.symbols.get(*symbol)?.name.as_str(),
            AssociatedTypeId::Std(associated) => associated.as_str(),
        };
        Some(associated_bound_member(name, bound_index))
    }

    /// The type of the record of a standard trait: its methods, and the glue of each
    /// associated type they hand out, where that type has some.
    pub(in crate::codegen::typescript) fn std_dictionary_type(
        &self,
        bound: &TraitRef,
    ) -> TSType<'a> {
        let record = self.std_record_type(bound);
        if !carries_associated_glue(bound.trait_id) {
            return record;
        }
        let drops: Vec<_> = self
            .dictionary_projections(bound)
            .iter()
            .filter_map(|projection| {
                let Type::Projection { associated, .. } = projection else {
                    return None;
                };
                self.associated_drop_signature(bound, associated)
            })
            .collect();
        if drops.is_empty() {
            record
        } else {
            self.js
                .ty_intersection(vec![record, self.js.ty_literal(drops)])
        }
    }

    fn std_record_type(&self, bound: &TraitRef) -> TSType<'a> {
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
