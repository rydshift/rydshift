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
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::cmp::EqMethod;
use rydshift_ir::types::Type;

use super::super::calls::instantiate::instantiate_type;
use super::super::calls::records::members::runtime_bound;
use super::super::js::{Function as JsFunction, Param as JsParam, Visibility};
use super::super::names::Positional;
use super::super::runtime::RuntimeValue;
use super::super::{BoundDictionary, TsCodegen};
use super::substitutions::{substitute_trait_ref, substitute_trait_type};

impl<'a> TsCodegen<'_, 'a> {
    /// The record of `implementation`, after the interface of each value it gives a type generic
    /// over types of its own.
    pub(crate) fn generate_impl_record(&self, implementation: &Impl) -> Vec<Statement<'a>> {
        let Some(trait_ref) = implementation.trait_ref.as_ref() else {
            return Vec::new();
        };
        if !runtime_bound(trait_ref.trait_id) && !self.asserts_total_eq(implementation) {
            return Vec::new();
        }
        self.proof_dictionaries.borrow_mut().clear();
        let glue_params = self.bind_parameter_glue(None, &implementation.generics);
        self.bounds
            .borrow_mut()
            .clone_from(&implementation.generics.bounds);
        self.bind_impl_projections(implementation, trait_ref);
        let mut statements = self.family_lambdas(implementation);
        statements.extend(self.impl_types_interface(implementation, trait_ref));
        // Each associated type of its own parameters that the records of its bounds or the type
        // it is for name is a type parameter of the record's factory, as of a generic function.
        self.types.scope.borrow_mut().clear();
        self.types.nested.borrow_mut().clear();
        let (before, associated) = self.bind_own_projections(
            &implementation.generics,
            std::iter::once(&implementation.self_ty).chain(trait_ref.types()),
        );
        self.bind_impl_types(implementation, trait_ref);
        statements.extend(self.within_item(implementation.symbol, || {
            self.impl_record_statement(implementation, trait_ref, glue_params, &associated)
        }));
        self.restore_projections(before);
        self.family_values.borrow_mut().clear();
        statements
    }

    /// Binds what is known of the associated types where the record of `implementation`, an
    /// impl of `trait_ref`, is written: what the impl, its trait and the impls of its bounds fix
    /// them at, and no name a scope before it bound.
    fn bind_impl_projections(&self, implementation: &Impl, trait_ref: &TraitRef) {
        self.projection_names.borrow_mut().clear();
        self.projections.clear();
        self.projections.extend(
            implementation
                .generics
                .projections
                .iter()
                .map(|equality| (equality.projection.clone(), equality.value.clone())),
        );
        self.projections.extend(
            implementation
                .fixed
                .iter()
                .map(|equality| (equality.projection.clone(), equality.value.clone())),
        );
        self.projections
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
        self.projections.extend(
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
    }

    /// The associated types the record factory of `implementation` declares a type parameter
    /// for after the impl's own, in the order it declares them, as the impl alone decides them.
    pub(crate) fn factory_projection_keys(&self, implementation: &Impl) -> Vec<Type> {
        let Some(trait_ref) = implementation.trait_ref.as_ref() else {
            return Vec::new();
        };
        let projections = self.projections.take();
        let names = self.projection_names.take();
        let bound_names = self.bound_names.take();
        let family_values = self.family_values.take();
        self.bind_impl_projections(implementation, trait_ref);
        let (before, associated) = self.bind_own_projections(
            &implementation.generics,
            std::iter::once(&implementation.self_ty).chain(trait_ref.types()),
        );
        let keys = {
            let named = self.projection_names.borrow();
            associated
                .iter()
                .filter_map(|name| {
                    named
                        .iter()
                        .find(|(_, candidate)| *candidate == name)
                        .map(|(key, _)| key.clone())
                })
                .collect()
        };
        self.restore_projections(before);
        self.projections.replace(projections);
        self.projection_names.replace(names);
        self.bound_names.replace(bound_names);
        self.family_values.replace(family_values);
        keys
    }

    /// Whether `implementation` is an impl of `Eq` that writes its own
    /// `assert_receiver_is_total_eq`, whose record a record of `PartialEq` hands it by.
    fn asserts_total_eq(&self, implementation: &Impl) -> bool {
        implementation
            .trait_ref
            .as_ref()
            .is_some_and(|trait_ref| trait_ref.trait_id == TraitId::Std(StdTrait::Eq))
            && implementation.functions.iter().any(|function| {
                self.krate
                    .symbols
                    .get(function.symbol)
                    .is_some_and(|symbol| {
                        EqMethod::parse(&symbol.name) == Some(EqMethod::AssertReceiverIsTotalEq)
                    })
            })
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
            // A bound naming no parameter is proved where it is written, as its callers hand
            // nothing for it.
            .filter(|(_, bound)| runtime_bound(bound.trait_id) && bound.mentions_parameters())
            .collect();
        // An impl at no parameters of its own writes its supertraits' records itself.
        let runtime_supertraits: Vec<_> = trait_item
            .into_iter()
            .filter(|_| !holds_supertraits(implementation))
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
        for (index, bound) in &runtime_bounds {
            self.proof_dictionaries.borrow_mut().insert(
                *index,
                BoundDictionary {
                    name: Positional::Dictionary.name(index),
                    trait_id: bound.trait_id,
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
            let exported = self.naming.exports.contains(&implementation.symbol);
            // A record one written before it holds is declared unfilled before them all.
            if self
                .unfilled
                .reached_early
                .borrow()
                .contains(&implementation.symbol)
            {
                let unfilled = self.js.call(self.runtime(RuntimeValue::Unfilled), []);
                let declared = Some(self.record_type(trait_ref));
                self.unfilled.declarations.borrow_mut().push(if exported {
                    self.js.export_const(name, declared, unfilled)
                } else {
                    self.js.let_decl(name, declared, Some(unfilled), true)
                });
                return Some(self.js.expr_stmt(self.js.call(
                    self.runtime(RuntimeValue::Fill),
                    [self.js.ident(name), value],
                )));
            }
            // A record of a trait with nested pairs states its type, whose nested types a generic
            // caller it is handed to infers.
            let declared = trait_item
                .is_some_and(|trait_item| !self.trait_types(trait_item).nested.is_empty())
                .then(|| self.record_type(trait_ref));
            return Some(if exported {
                self.js.export_const(name, declared, value)
            } else {
                self.js.let_decl(name, declared, Some(value), true)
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
            ty: Some(self.record_type(bound)),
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
                    ty: Some(self.record_type(&selected)),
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
        let return_type = self.record_type(trait_ref);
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

/// Whether the record of `implementation` holds the records of its trait's supertraits that its
/// own proofs give, rather than its factory being handed them: an impl at no type parameters of
/// its own makes the one record wherever it is used.
pub(crate) fn holds_supertraits(implementation: &Impl) -> bool {
    implementation.generics.params.is_empty()
}
