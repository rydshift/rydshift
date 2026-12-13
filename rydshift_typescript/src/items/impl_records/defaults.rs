//! The members of an impl's record that call the default methods of its trait it does not write.

use std::collections::{HashMap, HashSet};

use oxc_allocator::{CloneIn, GetAllocator};
use oxc_ast::ast::{Expression as JsExpression, TSType};
use rydshift_ir::generics::{
    GenericParamId, GenericParamKind, Generics, ProjectionEquality, TraitRef,
};
use rydshift_ir::item::{Function, Impl, Trait, TraitMethod};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, Type};

use crate::TsCodegen;
use crate::calls::records::members::runtime_bound;
use crate::items::substitutions::{mentions_self, substitute_trait_ref, substitute_trait_type};
use crate::js::Param as JsParam;
use crate::names::{Positional, value_case};
use crate::runtime::RuntimeValue;
use crate::runtime::types::RuntimeType;

use super::value::lent::Lent;

impl<'a> TsCodegen<'_, 'a> {
    /// Each default method of the trait the impl does not write, as a member of its record that
    /// calls the method with what the impl gives the trait's parameters and bounds.
    pub(super) fn default_members(
        &self,
        implementation: &Impl,
        trait_item: Option<&Trait>,
        record_name: &str,
        runtime_supertraits: &[&TraitRef],
        span: SpanId,
        properties: &mut Vec<(String, JsExpression<'a>)>,
    ) -> Option<()> {
        let trait_ref = implementation.trait_ref.as_ref()?;
        let Some(declaration) = trait_item else {
            return Some(());
        };
        for method in &declaration.methods {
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
            // The method's own generics and signature as they are at the impl, `Self`'s associated
            // types the impl's, whose other associated types are bound while its member is
            // written, as a member the impl writes.
            // A type generic over types of its own is the impl's value at the projection's own
            // arguments, which follow the trait's.
            let given = |ty: &Type| {
                ty.replaced(&|part| {
                    let Type::Projection { associated, .. } = part else {
                        return None;
                    };
                    if self.projected_bound(part)? != *trait_ref {
                        return None;
                    }
                    let value = implementation
                        .associated_types
                        .iter()
                        .find(|value| value.id == *associated)?;
                    let own = self.own_arguments(part);
                    let own_params: Vec<_> = value
                        .own_params
                        .iter()
                        .filter(|param| matches!(param.kind, GenericParamKind::Type))
                        .collect();
                    Some(value.ty.with_parameters(&|parameter| {
                        own_params
                            .iter()
                            .position(|param| param.id == *parameter)
                            .and_then(|position| own.get(position))
                            .cloned()
                    }))
                })
            };
            let at_impl = |ty: &Type| given(&substitute_trait_type(ty, declaration, trait_ref));
            let bound_at_impl = |bound: &TraitRef| {
                substitute_trait_ref(bound, declaration, trait_ref).map_types(given)
            };
            let generics = Generics {
                params: default.generics.params.clone(),
                bounds: default.generics.bounds.iter().map(bound_at_impl).collect(),
                projections: default
                    .generics
                    .projections
                    .iter()
                    .map(|equality| ProjectionEquality {
                        projection: at_impl(&equality.projection),
                        value: at_impl(&equality.value),
                    })
                    .collect(),
            };
            let signature: Vec<Type> = method
                .params
                .iter()
                .chain(std::iter::once(&method.output))
                .map(at_impl)
                .collect();
            let renamed = self.rename_shadowed(&implementation.generics, &default.generics);
            let (before, associated) = self.bind_own_projections(&generics, &signature);
            let member = self.default_member(
                implementation,
                declaration,
                trait_ref,
                DefaultScope {
                    method,
                    default,
                    record_name,
                    runtime_supertraits,
                    associated,
                    at_impl: &at_impl,
                    bound_at_impl: &bound_at_impl,
                },
                span,
            );
            self.restore_projections(before);
            self.renamed_parameters.replace(renamed);
            properties.push((value_case(&declared.name), member?));
        }
        Some(())
    }

    /// Renames each type parameter of `own`, a provided method's generics, that has the name of
    /// one of `outer`, the impl's, which are in scope in the method's member of the impl's record.
    /// Gives what was renamed before.
    fn rename_shadowed(&self, outer: &Generics, own: &Generics) -> HashMap<GenericParamId, String> {
        let before = self.renamed_parameters.borrow().clone();
        let type_params = |generics: &Generics| -> Vec<GenericParamId> {
            generics
                .params
                .iter()
                .filter(|param| matches!(param.kind, GenericParamKind::Type))
                .map(|param| param.id.clone())
                .collect()
        };
        let outer_names: HashSet<String> = type_params(outer)
            .iter()
            .map(|id| self.generic_parameter(id))
            .collect();
        let own = type_params(own);
        let mut taken: HashSet<String> = outer_names.clone();
        taken.extend(own.iter().map(|id| self.generic_parameter(id)));
        for id in own {
            if !outer_names.contains(&self.generic_parameter(&id)) {
                continue;
            }
            let fresh = (0_usize..)
                .map(|index| Positional::Parameter.name(index))
                .find(|name| !taken.contains(name));
            if let Some(fresh) = fresh {
                taken.insert(fresh.clone());
                self.renamed_parameters.borrow_mut().insert(id, fresh);
            }
        }
        before
    }

    /// The member of an impl's record that calls the default `scope` names, with the associated
    /// types it names bound to the names `scope.associated` gives.
    fn default_member(
        &self,
        implementation: &Impl,
        declaration: &Trait,
        trait_ref: &TraitRef,
        scope: DefaultScope<'_>,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let DefaultScope {
            method,
            default,
            record_name,
            runtime_supertraits,
            associated,
            at_impl,
            bound_at_impl,
        } = scope;
        let lent: Vec<bool> = method
            .params
            .iter()
            .enumerate()
            .map(|(index, ty)| {
                let declared = Some((declaration, method));
                self.lent_parameter(trait_ref.trait_id, declared, index, &at_impl(ty))
                    .is_some()
            })
            .collect();
        let mut params: Vec<_> = method
            .params
            .iter()
            .zip(&lent)
            .enumerate()
            .map(|(index, (ty, lent))| {
                let concrete = at_impl(ty);
                let compiled = self.compile_type(&concrete);
                let param_ty = if *lent {
                    self.lent_parameter_type(&concrete)
                } else if super::value::object_reference(ty, &concrete, self.index) {
                    self.js.ty_union(vec![
                        compiled.clone_in(self.js.allocator()),
                        self.runtime_type_with_arguments(RuntimeType::Ref, vec![compiled]),
                    ])
                } else {
                    compiled
                };
                JsParam {
                    name: format!("arg{index}"),
                    ty: Some(param_ty),
                    optional: false,
                }
            })
            .collect();
        let generics = [&declaration.generics, &method.generics];
        let mut arguments: Vec<_> = params
            .iter()
            .zip(lent)
            .zip(&method.params)
            .map(|((param, lent), declared)| {
                let argument = self.js.ident(&param.name);
                if lent {
                    // The default is generic code, which holds the place as what it lends.
                    self.js.call(
                        self.runtime(RuntimeValue::Lent),
                        [self.lent_argument(Lent::Place, argument)],
                    )
                } else if self.lends_itself(&generics, declared) {
                    self.js.call(self.runtime(RuntimeValue::Lent), [argument])
                } else {
                    argument
                }
            })
            .collect();
        let own = self
            .member_generics(
                &default.generics,
                bound_at_impl,
                implementation.generics.bounds.len(),
                Self::glue_parameter_count(&implementation.generics),
                &self.required_layouts(method.symbol),
                method.caller,
            )
            .forwarding()
            .with_codecs(self.required_codecs(method.symbol, at_impl), &self.js);
        let own_caller = own.caller.is_some();
        let own_dictionaries = own.dictionary_names();
        let own_codecs = own.codec_names();
        let own_glue = own.glue_names();
        let own_type_params = own.type_params.clone();
        arguments.extend(
            implementation
                .trait_ref
                .iter()
                .flat_map(TraitRef::constants)
                .map(|argument| self.const_argument(argument, span)),
        );
        arguments.extend(own.const_names().iter().map(|name| self.js.ident(name)));
        params.extend(own.into_params());
        for (position, bound) in declaration.generics.bounds.iter().enumerate() {
            if !bound.mentions_parameters() || !runtime_bound(bound.trait_id) {
                continue;
            }
            let of_self = matches!(
                &bound.self_ty,
                Type::Parameter(parameter) if parameter.is_self
            );
            if of_self && bound.trait_id == trait_ref.trait_id {
                arguments.push(self.js.ident(record_name));
            } else if let Some(index) = runtime_supertraits
                .iter()
                .position(|candidate| *candidate == bound)
            {
                arguments.push(self.js.ident(&Positional::Supertrait.name(index)));
            } else if let Some(Some(proof)) = implementation.trait_bounds.get(position) {
                // Any other bound the trait declares, such as a supertrait of a supertrait.
                arguments.push(self.trait_record(proof, span)?);
            } else {
                self.error(span, "rydshift: a default method bound has no proof");
                return None;
            }
        }
        arguments.extend(own_dictionaries.iter().map(|name| self.js.ident(name)));
        arguments.extend(self.member_layouts(implementation.symbol, default.symbol, span));
        arguments.extend(self.forwarded_caller(default, own_caller, span));
        arguments.extend(own_codecs.iter().map(|name| self.js.ident(name)));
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
                self.drop_function(&selected)
            },
            |parameter| {
                own_glue
                    .iter()
                    .find(|(own, _)| own == parameter)
                    .map(|(_, name)| self.js.ident(name))
            },
        ));
        let mut type_arguments = vec![self.compile_type(&trait_ref.self_ty)];
        type_arguments.extend(trait_ref.types().map(|ty| self.compile_type(ty)));
        type_arguments.extend(
            own_type_params
                .iter()
                .map(|name| self.js.ty_ref(name, Vec::new())),
        );
        // The default method declares a type parameter for each associated type it names,
        // which is the type this impl gives it.
        let parameter_types = default.parameter_types();
        for projection in self.unresolved_projections(
            Some(&declaration.generics),
            &default.generics,
            parameter_types
                .iter()
                .map(AsRef::as_ref)
                .chain(std::iter::once(&default.output)),
        ) {
            let given = if let Type::Projection {
                trait_ref: projected,
                associated,
            } = &projection
                && projected.trait_id == trait_ref.trait_id
                && mentions_self(&projected.self_ty)
            {
                // A type generic over types of its own is the impl's interface of it.
                if let Some(lambda) = self.own_lambda(implementation, trait_ref, associated) {
                    type_arguments.push(lambda);
                    continue;
                }
                implementation
                    .associated_types
                    .iter()
                    .find(|value| value.id == *associated)
                    .map(|value| value.ty.clone())
            } else {
                None
            };
            let given =
                given.unwrap_or_else(|| substitute_trait_type(&projection, declaration, trait_ref));
            type_arguments.push(self.compile_type(&given));
        }
        // Then the nested types of each of its bounds that has some, as the impl's scope holds
        // them.
        match self.nested_arguments(
            declaration
                .generics
                .bounds
                .iter()
                .chain(&default.generics.bounds),
            |bound| substitute_trait_ref(bound, declaration, trait_ref),
            &[],
        ) {
            Some(nested) => type_arguments.extend(nested),
            None => self.error(
                span,
                "rydshift: the associated types of a default method's bounds' associated types are not known where the impl calls it; this is a bug in rydshift",
            ),
        }
        let call = self
            .js
            .call_typed(self.symbol(default.symbol, span), type_arguments, arguments);
        let output = Some(self.compile_type(&at_impl(&method.output)));
        // The member declares the method's own type parameters, then one for each associated
        // type it binds. A parameter that stands for a callable is one of its signature, as the
        // default's.
        let mut own_type_params = own_type_params;
        own_type_params.extend(associated);
        let type_params = self.callable_type_params(
            &own_type_params,
            Some(&declaration.generics),
            &default.generics,
            at_impl,
        );
        Some(
            self.js
                .constrained_arrow_expr(type_params, params, output, call),
        )
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// The interface of the value `implementation` gives `associated`, where that is a type
    /// generic over types of its own: at the impl's type parameters and the projections it names.
    fn own_lambda(
        &self,
        implementation: &Impl,
        trait_ref: &TraitRef,
        associated: &AssociatedTypeId,
    ) -> Option<TSType<'a>> {
        self.family_parameters(&Type::Projection {
            trait_ref: Box::new(trait_ref.clone()),
            associated: associated.clone(),
        })?;
        let value = implementation
            .associated_types
            .iter()
            .find(|value| value.id == *associated)?;
        let name = self.lambda_name(implementation, associated)?;
        let arguments = implementation
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| {
                self.js
                    .ty_ref(&self.generic_parameter(&param.id), Vec::new())
            })
            .chain(
                self.lambda_projections(value)
                    .iter()
                    .map(|projection| self.compile_type(projection)),
            )
            .collect();
        Some(self.js.ty_ref(&name, arguments))
    }
}

/// What the member of a default method is written with, beside the impl and its trait.
struct DefaultScope<'s> {
    method: &'s TraitMethod,
    default: &'s Function,
    record_name: &'s str,
    runtime_supertraits: &'s [&'s TraitRef],
    /// The names the member declares for the associated types it binds.
    associated: Vec<String>,
    /// A type of the trait's as it is at the impl, `Self`'s associated types the impl's, which the
    /// member's projections are bound by.
    at_impl: &'s dyn Fn(&Type) -> Type,
    /// A bound of the trait's as it is at the impl.
    bound_at_impl: &'s dyn Fn(&TraitRef) -> TraitRef,
}
