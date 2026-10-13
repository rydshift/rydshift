//! Runtime dictionary declarations for local trait implementations.

use oxc_ast::ast::{Expression as JsExpression, Statement};

use super::super::calls::records::runtime_bound;
use super::super::js::{Function as JsFunction, Param as JsParam, TypeParam, Visibility};
use super::super::names::{Positional, value_case};
use super::super::runtime::RuntimeType;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::records::RecordParameter;
use super::super::{BoundDictionary, TsCodegen};
use super::substitutions::{substitute_self, substitute_trait_ref, substitute_trait_type};
use crate::codegen::traits::Codegen;
use crate::ir::call::TraitId;
use crate::ir::generics::{GenericParamKind, TraitRef};
use crate::ir::item::{Impl, Trait};
use crate::ir::std_item::StdTrait;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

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
                })
            })
            .collect();
        params.extend(runtime_bounds.iter().map(|(index, bound)| JsParam {
            name: Positional::Dictionary.name(index),
            ty: Some(match bound.trait_id {
                TraitId::User(symbol) => self.user_dictionary_type(symbol, bound),
                TraitId::Std(_) => self.std_dictionary_type(bound),
            }),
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
                })
            })
            .collect();
        params.extend(supertrait_params?);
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
            let params: Vec<_> = function
                .params
                .iter()
                .enumerate()
                .map(|(index, param)| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(
                        if self.hasher_parameter(
                            &param.ty,
                            Some(&implementation.generics),
                            &function.generics,
                        ) {
                            self.runtime_type(RuntimeType::Hasher)
                        } else {
                            self.compile_type(&param.ty)
                        },
                    ),
                })
                .collect();
            let mut arguments: Vec<_> = params
                .iter()
                .map(|param| self.js.ident(&param.name))
                .collect();
            arguments.extend(
                implementation
                    .generics
                    .params
                    .iter()
                    .filter(|param| matches!(param.kind, GenericParamKind::Const(_)))
                    .map(|param| self.js.ident(&self.const_parameter(&param.id))),
            );
            arguments.extend(
                runtime_bounds
                    .iter()
                    .map(|(index, _)| self.js.ident(&Positional::Dictionary.name(index))),
            );
            // A method with type parameters of its own leaves them all to be inferred: the
            // record's member names none of them.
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
            properties.push((value_case(&symbol.name), self.js.arrow_expr(params, call)));
        }

        for method in trait_item
            .into_iter()
            .flat_map(|trait_item| &trait_item.methods)
        {
            let Some(default) = method.default.as_ref() else {
                continue;
            };
            let declared = self.krate.symbols.get(method.symbol)?;
            if implementation.functions.iter().any(|function| {
                self.krate
                    .symbols
                    .get(function.symbol)
                    .is_some_and(|symbol| symbol.name == declared.name)
            }) {
                continue;
            }
            let params: Vec<_> = method
                .params
                .iter()
                .enumerate()
                .map(|(index, ty)| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(self.compile_type(&match trait_item {
                        Some(declaration) => substitute_trait_type(ty, declaration, trait_ref),
                        None => substitute_self(ty, &trait_ref.self_ty),
                    })),
                })
                .collect();
            let mut arguments: Vec<_> = params
                .iter()
                .map(|param| self.js.ident(&param.name))
                .collect();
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
            let mut type_arguments = vec![self.compile_type(&trait_ref.self_ty)];
            type_arguments.extend(trait_ref.arguments.iter().map(|ty| self.compile_type(ty)));
            let call =
                self.js
                    .call_typed(self.symbol(default.symbol, span), type_arguments, arguments);
            properties.push((value_case(&declared.name), self.js.arrow_expr(params, call)));
        }

        for constant in &implementation.associated_constants {
            let symbol = self.krate.symbols.get(constant.symbol)?;
            properties.push((value_case(&symbol.name), self.symbol(constant.symbol, span)));
        }
        for associated in &implementation.associated_types {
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
            }],
            Some(self.compile_type(&implementation.self_ty)),
            statements,
        ))
    }
}
