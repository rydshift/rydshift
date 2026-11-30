//! Runtime dictionary declarations for local trait implementations.

mod defaults;
mod member_bounds;
mod reads;
mod value;
mod writes;

use oxc_ast::ast::Statement;
use rydshift_ir::call::{ProofSource, TraitId};
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::Impl;
use rydshift_ir::types::Type;

use super::super::calls::instantiate::instantiate_type;
use super::super::calls::records::members::runtime_bound;
use super::super::js::{Function as JsFunction, Param as JsParam, Visibility};
use super::super::names::Positional;
use super::super::{BoundDictionary, TsCodegen};
use super::substitutions::{substitute_trait_ref, substitute_trait_type};

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `implementation`, after the interface of each value it gives a type generic
    /// over types of its own.
    pub(crate) fn generate_impl_record(&self, implementation: &Impl) -> Vec<Statement<'a>> {
        let Some(trait_ref) = implementation.trait_ref.as_ref() else {
            return Vec::new();
        };
        if !runtime_bound(trait_ref.trait_id) {
            return Vec::new();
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
        self.family_values.borrow_mut().clear();
        self.record_family_values(trait_ref, &implementation.associated_types, &|ty| {
            ty.clone()
        });
        if let Some(declaration) = self.index.user_trait(trait_ref.trait_id) {
            self.projections
                .borrow_mut()
                .extend(declaration.generics.projections.iter().map(|equality| {
                    (
                        substitute_trait_type(&equality.projection, declaration, trait_ref),
                        substitute_trait_type(&equality.value, declaration, trait_ref),
                    )
                }));
        }
        // What the impls of the trait's own bounds, its supertraits among them, and of the bounds
        // of its associated types fix their associated types at, so the records of those bounds
        // name the types they hold.
        self.projections.borrow_mut().extend(
            implementation
                .trait_bounds
                .iter()
                .flatten()
                .chain(
                    implementation
                        .associated_types
                        .iter()
                        .flat_map(|associated| &associated.proofs),
                )
                .filter_map(|proof| match proof.source {
                    ProofSource::Local(symbol) => {
                        Some((proof, self.index.implementation_of(symbol)?))
                    }
                    // Only an impl of the crate's lists what it fixes them at; a bound of the
                    // impl's own parameters is fixed by its own projections.
                    ProofSource::Standard
                    | ProofSource::Builtin
                    | ProofSource::EnclosingBound { .. }
                    | ProofSource::AssociatedTypeBound { .. }
                    | ProofSource::Vtable { .. }
                    | ProofSource::TypeName(_)
                    | ProofSource::HandedTypeName(_)
                    | ProofSource::TypeIdentity(_)
                    | ProofSource::HandedTypeIdentity(_)
                    | ProofSource::Platform
                    | ProofSource::OpaqueZip => None,
                })
                .flat_map(|(proof, bound_impl)| {
                    self.record_family_values(
                        &proof.trait_ref,
                        &bound_impl.associated_types,
                        &|ty| instantiate_type(ty, &bound_impl.generics, &proof.type_arguments),
                    );
                    bound_impl.associated_types.iter().map(|associated| {
                        (
                            Type::Projection {
                                trait_ref: Box::new(proof.trait_ref.clone()),
                                associated: associated.id.clone(),
                            },
                            instantiate_type(
                                &associated.ty,
                                &bound_impl.generics,
                                &proof.type_arguments,
                            ),
                        )
                    })
                }),
        );
        let mut statements = self.family_lambdas(implementation);
        // Each associated type of its own parameters that the records of its bounds or the type
        // it is for name is a type parameter of the record's factory, as of a generic function.
        let (before, associated) = self.bind_own_projections(
            &implementation.generics,
            std::iter::once(&implementation.self_ty).chain(trait_ref.types()),
        );
        statements.extend(self.within_item(implementation.symbol, || {
            self.impl_record_statement(implementation, trait_ref, glue_params, &associated)
        }));
        self.restore_projections(before);
        self.family_values.borrow_mut().clear();
        statements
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
        // The codecs its methods need of what the impl's type parameters build, bound before its
        // value is written, which looks up what a proof of its associated types' bounds hands.
        let codec_params = self.bind_codecs(implementation.symbol);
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
        params.extend(codec_params);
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
                    type_params: self
                        .callable_type_params(
                            &implementation
                                .generics
                                .params
                                .iter()
                                .filter_map(|param| match param.kind {
                                    GenericParamKind::Type => {
                                        Some(self.generic_parameter(&param.id))
                                    }
                                    GenericParamKind::Const(_) => None,
                                })
                                .collect::<Vec<_>>(),
                            None,
                            &implementation.generics,
                            Type::clone,
                        )
                        .into_iter()
                        .chain(
                            associated
                                .iter()
                                .map(|name| self.associated_type_param(name)),
                        )
                        .collect(),
                    params,
                    return_type,
                    body,
                },
            ),
        )
    }
}
