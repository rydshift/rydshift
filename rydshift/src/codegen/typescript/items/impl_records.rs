//! Runtime dictionary declarations for local trait implementations.

use oxc_ast::ast::{Expression as JsExpression, Statement};

use super::super::calls::records::runtime_bound;
use super::super::drops::carries_associated_glue;
use super::super::js::{Function as JsFunction, Param as JsParam, TypeParam, Visibility};
use super::super::names::{Positional, value_case};
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::{RuntimeType, RuntimeValue};
use super::super::types::boxed_mutable_reference;
use super::super::{BoundDictionary, TsCodegen};
use super::substitutions::{substitute_self, substitute_trait_ref, substitute_trait_type};
use crate::codegen::traits::Codegen;
use crate::ir::call::TraitId;
use crate::ir::generics::{GenericParamKind, TraitRef};
use crate::ir::item::{Impl, Trait};
use crate::ir::std_item::StdTrait;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

/// Whether `concrete`, a parameter of an impl's function, is a mutable reference that the impl
/// keeps as the object itself, where the trait declares `declared`, a mutable reference to a
/// type parameter.
fn object_reference(declared: &Type, concrete: &Type) -> bool {
    matches!(
        declared,
        Type::Reference { mutable: true, pointee }
            if matches!(pointee.as_ref(), Type::Parameter(_) | Type::Projection { .. })
    ) && matches!(
        concrete,
        Type::Reference { mutable: true, pointee }
            if !matches!(
                pointee.as_ref(),
                Type::Parameter(_) | Type::Projection { .. } | Type::Function { .. } | Type::TraitObject(_)
            ) && !boxed_mutable_reference(pointee)
    )
}

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn generate_impl_record(
        &self,
        implementation: &Impl,
    ) -> Option<Statement<'a>> {
        let trait_ref = implementation.trait_ref.as_ref()?;
        if !runtime_bound(trait_ref.trait_id) {
            return None;
        }
        self.proof_dictionaries.borrow_mut().clear();
        let glue_params = self.bind_parameter_glue(None, &implementation.generics);
        self.bounds
            .borrow_mut()
            .clone_from(&implementation.generics.bounds);
        self.projections.borrow_mut().clear();
        self.projections.borrow_mut().extend(
            implementation
                .generics
                .projections
                .iter()
                .map(|equality| (equality.projection.clone(), equality.value.clone())),
        );
        self.projections
            .borrow_mut()
            .extend(implementation.associated_types.iter().map(|associated| {
                (
                    Type::Projection {
                        trait_ref: Box::new(trait_ref.clone()),
                        associated: associated.id.clone(),
                    },
                    associated.ty.clone(),
                )
            }));
        let trait_item = self.index.user_trait(trait_ref.trait_id);
        let name = &self.naming.symbols.get(&implementation.symbol)?.binding;
        let span = self.krate.symbols.get(implementation.symbol)?.span;

        let runtime_bounds: Vec<_> = implementation
            .generics
            .bounds
            .iter()
            .enumerate()
            .filter(|(_, bound)| runtime_bound(bound.trait_id))
            .collect();
        let runtime_supertraits: Vec<_> = trait_item
            .into_iter()
            .flat_map(|trait_item| &trait_item.supertraits)
            .filter(|bound| runtime_bound(bound.trait_id))
            .collect();
        let factory = !implementation.generics.params.is_empty()
            || !runtime_bounds.is_empty()
            || !runtime_supertraits.is_empty();
        let record_name = if factory {
            self.temp("record")
        } else {
            name.clone()
        };
        for (index, _) in &runtime_bounds {
            self.proof_dictionaries.borrow_mut().insert(
                *index,
                BoundDictionary {
                    name: Positional::Dictionary.name(index),
                },
            );
        }
        let value = self.impl_record_value(
            implementation,
            trait_item,
            &record_name,
            &runtime_bounds,
            &runtime_supertraits,
            span,
        )?;
        if !factory {
            return Some(if self.naming.exports.contains(&implementation.symbol) {
                self.js.export_const(name, None, value)
            } else {
                self.js.let_decl(name, None, Some(value), true)
            });
        }

        let mut params: Vec<_> = implementation
            .generics
            .params
            .iter()
            .filter_map(|param| {
                let GenericParamKind::Const(ty) = &param.kind else {
                    return None;
                };
                Some(JsParam {
                    name: self.const_parameter(&param.id),
                    ty: Some(self.compile_type(ty)),
                    optional: false,
                })
            })
            .collect();
        params.extend(runtime_bounds.iter().map(|(index, bound)| JsParam {
            name: Positional::Dictionary.name(index),
            ty: Some(match bound.trait_id {
                TraitId::User(symbol) => self.user_dictionary_type(symbol, bound),
                TraitId::Std(_) => self.std_dictionary_type(bound),
            }),
            optional: false,
        }));
        let supertrait_params: Option<Vec<_>> = runtime_supertraits
            .iter()
            .enumerate()
            .map(|(index, bound)| {
                let declaration = trait_item?;
                let selected = substitute_trait_ref(bound, declaration, trait_ref);
                Some(JsParam {
                    name: Positional::Supertrait.name(index),
                    ty: Some(match selected.trait_id {
                        TraitId::User(symbol) => self.user_dictionary_type(symbol, &selected),
                        TraitId::Std(_) => self.std_dictionary_type(&selected),
                    }),
                    optional: false,
                })
            })
            .collect();
        params.extend(supertrait_params?);
        params.extend(glue_params);
        let body = vec![
            self.js.let_decl(&record_name, None, Some(value), true),
            self.js.ret(Some(self.js.ident(&record_name))),
        ];
        let return_type = match trait_ref.trait_id {
            TraitId::User(symbol) => self.user_dictionary_type(symbol, trait_ref),
            TraitId::Std(_) => self.std_dictionary_type(trait_ref),
        };
        Some(
            self.js.function_decl(
                name,
                if self.naming.exports.contains(&implementation.symbol) {
                    Visibility::Exported
                } else {
                    Visibility::Local
                },
                JsFunction {
                    type_params: implementation
                        .generics
                        .params
                        .iter()
                        .filter_map(|param| match param.kind {
                            GenericParamKind::Type => Some(TypeParam {
                                name: self.generic_parameter(&param.id),
                                constraint: None,
                            }),
                            GenericParamKind::Const(_) => None,
                        })
                        .collect(),
                    params,
                    return_type,
                    body,
                },
            ),
        )
    }

    fn impl_record_value(
        &self,
        implementation: &Impl,
        trait_item: Option<&Trait>,
        record_name: &str,
        runtime_bounds: &[(usize, &TraitRef)],
        runtime_supertraits: &[&TraitRef],
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let trait_ref = implementation.trait_ref.as_ref()?;
        let mut properties = Vec::new();
        for function in &implementation.functions {
            let symbol = self.krate.symbols.get(function.symbol)?;
            // What the trait declares for each parameter of this function.
            let declared = trait_item.and_then(|trait_item| {
                trait_item.methods.iter().find(|method| {
                    self.krate
                        .symbols
                        .get(method.symbol)
                        .is_some_and(|declared| declared.name == symbol.name)
                })
            });
            // Generic code hands a reference to a type parameter in whichever form it holds,
            // and this impl keeps its value as the object itself: the member takes either.
            let object_behind_generic: Vec<bool> = function
                .params
                .iter()
                .enumerate()
                .map(|(index, param)| {
                    declared
                        .and_then(|method| method.params.get(index))
                        .is_some_and(|declared| object_reference(declared, &param.ty))
                })
                .collect();
            // What the function takes for the generics it declares itself. A caller follows the
            // trait's declaration, so the two have to ask for the same things.
            let impl_glue = Self::glue_parameter_count(&implementation.generics);
            let own = self.member_generics(
                &function.generics,
                &TraitRef::clone,
                implementation.generics.bounds.len(),
                impl_glue,
            );
            if declared.is_some_and(|method| {
                self.member_shape(&method.generics) != self.member_shape(&function.generics)
            }) {
                self.error(
                    span,
                    format!(
                        "rydshift: `{}` declares other bounds on its own parameters than its trait does, which is not generated yet",
                        symbol.name
                    ),
                );
                return None;
            }
            let own_consts = own.const_names();
            let own_dictionaries = own.dictionary_names();
            let own_glue = own.glue_names();
            let own_type_params = own.type_params.clone();
            let mut params: Vec<_> = function
                .params
                .iter()
                .zip(&object_behind_generic)
                .enumerate()
                .map(|(index, (param, either))| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(
                        if self.hasher_parameter(
                            &param.ty,
                            Some(&implementation.generics),
                            &function.generics,
                        ) {
                            self.runtime_type(RuntimeType::Hasher)
                        } else if *either {
                            self.js.ty_union(vec![
                                self.compile_type(&param.ty),
                                self.runtime_type_with_arguments(
                                    RuntimeType::Ref,
                                    vec![self.compile_type(&param.ty)],
                                ),
                            ])
                        } else {
                            self.compile_type(&param.ty)
                        },
                    ),
                    optional: false,
                })
                .collect();
            let mut arguments: Vec<_> = params
                .iter()
                .zip(&object_behind_generic)
                .map(|(param, either)| {
                    let argument = self.js.ident(&param.name);
                    if *either {
                        self.js.call(self.runtime(RuntimeValue::Deref), [argument])
                    } else {
                        argument
                    }
                })
                .collect();
            params.extend(own.into_params());
            arguments.extend(
                implementation
                    .generics
                    .params
                    .iter()
                    .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                    .map(|param| self.js.ident(&self.const_parameter(&param.id))),
            );
            arguments.extend(own_consts.iter().map(|name| self.js.ident(name)));
            arguments.extend(
                runtime_bounds
                    .iter()
                    .map(|(index, _)| self.js.ident(&Positional::Dictionary.name(index))),
            );
            arguments.extend(own_dictionaries.iter().map(|name| self.js.ident(name)));
            arguments.extend(self.forwarded_glue(
                &implementation.generics,
                &function.generics,
                |parameter| self.held_glue(&Type::Parameter(parameter.clone())),
                |parameter| {
                    own_glue
                        .iter()
                        .find(|(own, _)| own == parameter)
                        .map(|(_, name)| self.js.ident(name))
                },
            ));
            // A method with type parameters of its own leaves them all to be inferred.
            let own_parameters = function
                .generics
                .params
                .iter()
                .any(|param| matches!(param.kind, GenericParamKind::Type));
            let type_arguments = implementation
                .generics
                .params
                .iter()
                .filter_map(|param| match param.kind {
                    GenericParamKind::Type if !own_parameters => {
                        Some(self.compile_type(&Type::Parameter(param.id.clone())))
                    }
                    GenericParamKind::Type | GenericParamKind::Const(_) => None,
                })
                .collect();
            let call = self.js.call_typed(
                self.symbol(function.symbol, span),
                type_arguments,
                arguments,
            );
            // A member that declares type parameters says what it returns: its record is
            // often an argument of the call it makes, which leaves nothing to infer from.
            let output = (!own_type_params.is_empty()).then(|| self.compile_type(&function.output));
            properties.push((
                value_case(&symbol.name),
                self.js
                    .typed_arrow_expr(&own_type_params, params, output, call),
            ));
        }

        for method in trait_item
            .into_iter()
            .flat_map(|trait_item| &trait_item.methods)
        {
            let Some(default) = method.default.as_ref() else {
                continue;
            };
            let declared = self.krate.symbols.get(method.symbol)?;
            let declaration = trait_item?;
            if implementation.functions.iter().any(|function| {
                self.krate
                    .symbols
                    .get(function.symbol)
                    .is_some_and(|symbol| symbol.name == declared.name)
            }) {
                continue;
            }
            let mut params: Vec<_> = method
                .params
                .iter()
                .enumerate()
                .map(|(index, ty)| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(self.compile_type(&match trait_item {
                        Some(declaration) => substitute_trait_type(ty, declaration, trait_ref),
                        None => substitute_self(ty, &trait_ref.self_ty),
                    })),
                    optional: false,
                })
                .collect();
            let mut arguments: Vec<_> = params
                .iter()
                .map(|param| self.js.ident(&param.name))
                .collect();
            let own = self.member_generics(
                &default.generics,
                &|own_bound| substitute_trait_ref(own_bound, declaration, trait_ref),
                implementation.generics.bounds.len(),
                Self::glue_parameter_count(&implementation.generics),
            );
            let own_dictionaries = own.dictionary_names();
            let own_glue = own.glue_names();
            let own_type_params = own.type_params.clone();
            arguments.extend(own.const_names().iter().map(|name| self.js.ident(name)));
            params.extend(own.into_params());
            for (position, bound) in trait_item
                .into_iter()
                .flat_map(|trait_item| &trait_item.generics.bounds)
                .enumerate()
            {
                if !runtime_bound(bound.trait_id) {
                    continue;
                }
                if bound.trait_id == trait_ref.trait_id {
                    arguments.push(self.js.ident(record_name));
                } else if let Some(index) = runtime_supertraits
                    .iter()
                    .position(|candidate| candidate.trait_id == bound.trait_id)
                {
                    arguments.push(self.js.ident(&Positional::Supertrait.name(index)));
                } else if let Some(Some(proof)) = implementation.trait_bounds.get(position) {
                    // A bound the trait puts on one of its other parameters.
                    arguments.push(self.trait_record(proof, span)?);
                } else {
                    self.error(span, "rydshift: a default method bound has no proof");
                    return None;
                }
            }
            arguments.extend(own_dictionaries.iter().map(|name| self.js.ident(name)));
            // The glue of `Self` and of the trait's other parameters is that of the types this
            // impl gives them.
            arguments.extend(self.forwarded_glue(
                &declaration.generics,
                &default.generics,
                |parameter| {
                    let selected = substitute_trait_type(
                        &Type::Parameter(parameter.clone()),
                        declaration,
                        trait_ref,
                    );
                    self.drop_function(&selected, span)
                },
                |parameter| {
                    own_glue
                        .iter()
                        .find(|(own, _)| own == parameter)
                        .map(|(_, name)| self.js.ident(name))
                },
            ));
            let mut type_arguments = vec![self.compile_type(&trait_ref.self_ty)];
            type_arguments.extend(trait_ref.arguments.iter().map(|ty| self.compile_type(ty)));
            type_arguments.extend(
                own_type_params
                    .iter()
                    .map(|name| self.js.ty_ref(name, Vec::new())),
            );
            let call =
                self.js
                    .call_typed(self.symbol(default.symbol, span), type_arguments, arguments);
            let output = (!own_type_params.is_empty()).then(|| {
                self.compile_type(&substitute_trait_type(
                    &method.output,
                    declaration,
                    trait_ref,
                ))
            });
            properties.push((
                value_case(&declared.name),
                self.js
                    .typed_arrow_expr(&own_type_params, params, output, call),
            ));
        }

        for constant in &implementation.associated_constants {
            let symbol = self.krate.symbols.get(constant.symbol)?;
            properties.push((value_case(&symbol.name), self.symbol(constant.symbol, span)));
        }
        for associated in &implementation.associated_types {
            if carries_associated_glue(trait_ref.trait_id)
                && let Some(glue) = self.drop_function(&associated.ty, span)
            {
                properties.push((self.associated_drop_member_name(&associated.id)?, glue));
            }
            for (bound_index, proof) in associated.proofs.iter().enumerate() {
                if !runtime_bound(proof.trait_ref.trait_id) {
                    continue;
                }
                properties.push((
                    self.associated_bound_member_name(&associated.id, bound_index)?,
                    self.trait_record(proof, span)?,
                ));
            }
        }
        for (index, supertrait) in runtime_supertraits.iter().enumerate() {
            properties.push((
                self.trait_record_member(supertrait.trait_id, span)?,
                self.js.ident(&Positional::Supertrait.name(index)),
            ));
        }
        if trait_ref.trait_id == TraitId::Std(StdTrait::Copy) {
            properties.push((
                TraitMethod::Clone.as_str().to_string(),
                self.copy_record_clone(implementation, span)?,
            ));
        }
        Some(self.js.object(properties))
    }

    /// `clone` of a `Copy` record copies by shape. The impl's bounds are the environment.
    fn copy_record_clone(&self, implementation: &Impl, span: SpanId) -> Option<JsExpression<'a>> {
        let mut copied = None;
        let mut statements = self.collect(|| {
            copied = Some(self.copy_value(
                self.js.ident(RecordParameter::Value.as_str()),
                &implementation.self_ty,
                &implementation.copy_parts,
                span,
            ));
        });
        let Some(copied) = copied else {
            self.error(span, "rydshift: a Copy record has no clone");
            return None;
        };
        statements.push(self.js.ret(Some(copied)));
        Some(self.js.arrow(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(&implementation.self_ty)),
                optional: false,
            }],
            Some(self.compile_type(&implementation.self_ty)),
            statements,
        ))
    }
}
