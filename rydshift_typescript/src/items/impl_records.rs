//! Runtime dictionary declarations for local trait implementations.

mod defaults;
mod value;
mod writes;

use oxc_ast::ast::Statement;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::types::Type;

use super::super::calls::records::members::runtime_bound;
use super::super::js::{Function as JsFunction, Param as JsParam, TypeParam, Visibility};
use super::super::names::Positional;
use super::super::{BoundDictionary, TsCodegen};
use super::substitutions::substitute_trait_ref;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn generate_impl_record(&self, implementation: &Impl) -> Option<Statement<'a>> {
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
        // Each associated type of its own parameters that the records of its bounds or the type
        // it is for name is a type parameter of the record's factory, as of a generic function.
        let (before, associated) = self.bind_own_projections(
            &implementation.generics,
            std::iter::once(&implementation.self_ty).chain(&trait_ref.arguments),
        );
        let statement = self.within_item(implementation.symbol, || {
            self.impl_record_statement(implementation, trait_ref, glue_params, &associated)
        });
        self.restore_projections(before);
        statement
    }

    /// The declaration of the record of `implementation`, an impl of `trait_ref`: the record, or
    /// the factory that makes it from the records of its bounds, which declares `associated`.
    fn impl_record_statement(
        &self,
        implementation: &Impl,
        trait_ref: &TraitRef,
        glue_params: Vec<JsParam<'a>>,
        associated: &[String],
    ) -> Option<Statement<'a>> {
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
        params.extend(self.bind_layouts(implementation.symbol));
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
                        .chain(associated.iter().map(|name| TypeParam {
                            name: name.clone(),
                            constraint: None,
                        }))
                        .collect(),
                    params,
                    return_type,
                    body,
                },
            ),
        )
    }
}
