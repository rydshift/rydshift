//! The signature of a method of a trait's record type.

use oxc_ast::ast::{TSSignature, TSType};
use rydshift_ir::call::{Call, TraitId};
use rydshift_ir::generics::{GenericParamId, GenericParamKind, TraitRef};
use rydshift_ir::item::{Trait, TraitMethod as TraitMethodDeclaration};
use rydshift_ir::symbol::SymbolId;
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::Param as JsParam;
use super::super::super::names::value_case;
use super::super::super::runtime::types::RuntimeType;
use super::super::substitutions::{
    at_bound, renamed, renamed_apart, substitute_trait_ref, substitute_trait_type,
};

impl<'a> TsCodegen<'_, 'a> {
    /// The parameters a bound names, which the own parameters of a method of its record must not
    /// hide: in its type and arguments, and in what the scope knows its associated types as, as
    /// `G: Parser<I, Output = O2>` names `O2`.
    pub(super) fn bound_parameters(&self, bound: &TraitRef) -> Vec<GenericParamId> {
        let mut outer = Vec::new();
        bound.self_ty.collect_parameters(&mut outer);
        for argument in bound.types() {
            argument.collect_parameters(&mut outer);
        }
        for (key, value) in &self.projections.entries() {
            if matches!(key, Type::Projection { trait_ref, .. } if **trait_ref == *bound) {
                value.collect_parameters(&mut outer);
            }
        }
        outer
    }

    /// Whether the method `method` of the trait `trait_id` gives a type that names a parameter of
    /// its own standing for a callable, which its record writes as its signature
    /// (`own_callables`): what a call through the record gives is then of the signature, where the
    /// program's type is of the callable the call hands.
    pub(crate) fn record_output_widened(&self, trait_id: TraitId, method: SymbolId) -> bool {
        let Some(trait_item) = self.index.user_trait(trait_id) else {
            return false;
        };
        let Some(declared) = trait_item
            .methods
            .iter()
            .find(|declared| declared.symbol == method)
        else {
            return false;
        };
        let mut named = Vec::new();
        declared.output.collect_parameters(&mut named);
        self.own_callables(Some(&trait_item.generics), &declared.generics)
            .iter()
            .any(|(parameter, _)| named.contains(parameter))
    }

    /// The type arguments of `call`, a call through the record of `bound` of the method `method`
    /// of the trait `trait_id`: its own type parameters, then those of its associated types, as
    /// `dictionary_method` declares them. None where the call cannot write one, or hands a
    /// callable converted to a function, and the call infers them.
    pub(crate) fn record_method_type_arguments(
        &self,
        trait_id: TraitId,
        method: SymbolId,
        bound: &TraitRef,
        call: &Call,
    ) -> Vec<TSType<'a>> {
        let Some(trait_item) = self.index.user_trait(trait_id) else {
            return Vec::new();
        };
        let Some(declared) = trait_item
            .methods
            .iter()
            .find(|declared| declared.symbol == method)
        else {
            return Vec::new();
        };
        let (generics, renaming) = renamed_apart(&declared.generics, &self.bound_parameters(bound));
        let signature: Vec<Type> = declared
            .params
            .iter()
            .chain(std::iter::once(&declared.output))
            .map(|ty| substitute_trait_type(&renamed(ty, &renaming), trait_item, bound))
            .collect();
        let (before, associated) =
            self.bind_own_projections(&at_bound(&generics, trait_item, bound), signature.iter());
        let keys: Vec<Type> = associated
            .iter()
            .filter_map(|name| {
                self.projection_names
                    .borrow()
                    .iter()
                    .find(|(_, bound_name)| *bound_name == name)
                    .map(|(key, _)| key.clone())
            })
            .collect();
        self.restore_projections(before);
        // A record's method takes its receiver as the value or a reference to it, which TypeScript
        // cannot tell apart from the arguments alone: the call says them, as Rust does.
        if keys.len() != associated.len()
            || call.type_arguments.contains(&Type::Never)
            || Self::converts_program_callables(call)
        {
            return Vec::new();
        }
        // The method's own type arguments follow the trait's, `Self` first, in the call's.
        let inherited = trait_item
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .count();
        let own: Vec<(&GenericParamId, Option<&Type>)> = generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .enumerate()
            .map(|(index, param)| {
                (
                    &param.id,
                    call.type_arguments.get(inherited.saturating_add(index)),
                )
            })
            .collect();
        // Renaming apart keeps the order, so each own parameter's declared name, which the proofs
        // of its bounds name, is the one at its place in the declaration.
        let declared_own: Vec<Type> = declared
            .generics
            .params
            .iter()
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .map(|param| Type::Parameter(param.id.clone()))
            .collect();
        let instantiated = |ty: &Type| {
            ty.with_parameters(&|parameter| {
                own.iter()
                    .find(|(id, _)| *id == parameter)
                    .and_then(|(_, argument)| argument.cloned())
            })
        };
        let callables = self.own_callables(Some(&trait_item.generics), &generics);
        // The proofs of the method's own bounds, after the trait's, each matched by the declared
        // parameter its bound is of, so two parameters at one type take each its own.
        let own_proofs = call.proofs.get(1..).unwrap_or_default();
        let type_arguments: Option<Vec<TSType<'a>>> = own
            .iter()
            .zip(declared_own.iter().map(Some).chain(std::iter::repeat(None)))
            .filter(|((id, _), _)| !callables.iter().any(|(callable, _)| callable == *id))
            .map(|((_, argument), generic)| {
                argument.map(|argument| {
                    self.witnessed_argument_type((generic, argument), own_proofs)
                        .unwrap_or_else(|| self.generic_argument_type(argument))
                })
            })
            .collect();
        let associated: Option<Vec<TSType<'a>>> = keys
            .iter()
            .map(|key| {
                let key = self.projection_key(&instantiated(key));
                if self.is_family(&key) {
                    return Some(
                        self.family_argument(&key, &call.proofs)
                            .unwrap_or_else(|| self.runtime_type(RuntimeType::TypeLambda)),
                    );
                }
                self.proved_argument(&key, &call.proofs)
                    .map(|value| self.generic_argument_type(&value))
            })
            .collect();
        match (type_arguments, associated) {
            (Some(mut type_arguments), Some(associated)) => {
                type_arguments.extend(associated);
                type_arguments
            }
            (None, _) | (_, None) => Vec::new(),
        }
    }

    /// The signature `method` of `trait_item` has in the record type of `bound`, its own
    /// parameters renamed apart from `outer`, those the bound names.
    pub(super) fn dictionary_method(
        &self,
        trait_item: &Trait,
        bound: &TraitRef,
        outer: &[GenericParamId],
        method: &TraitMethodDeclaration,
    ) -> Option<TSSignature<'a>> {
        let symbol = self.krate.symbols.get(method.symbol)?;
        let (generics, renaming) = renamed_apart(&method.generics, outer);
        // The associated types the signature names of the method's own parameters, or
        // that only its own bounds introduce, are its own, as an impl record's member
        // declares them.
        let (before, associated) = self.bind_own_projections(
            &at_bound(&generics, trait_item, bound),
            method
                .params
                .iter()
                .chain(std::iter::once(&method.output))
                .map(|ty| substitute_trait_type(&renamed(ty, &renaming), trait_item, bound))
                .collect::<Vec<_>>()
                .iter(),
        );
        // Each parameter that stands for a callable is written as its signature.
        let callables = self.own_callables(Some(&trait_item.generics), &generics);
        let inlined = |ty: &Type| {
            ty.with_parameters(&|parameter| {
                callables
                    .iter()
                    .find(|(id, _)| id == parameter)
                    .map(|(_, callable)| callable.clone())
            })
        };
        let mut params: Vec<JsParam<'a>> = method
            .params
            .iter()
            .map(|ty| inlined(&renamed(ty, &renaming)))
            .enumerate()
            .map(|(index, ty)| JsParam {
                name: format!("arg{index}"),
                ty: Some(self.receiver_type(&ty, &substitute_trait_type(&ty, trait_item, bound))),
                optional: false,
            })
            .collect();
        // What the method takes for the generics it declares itself.
        let mut own = self
            .member_generics(
                &generics,
                &|own_bound| substitute_trait_ref(own_bound, trait_item, bound),
                trait_item.generics.bounds.len(),
                Self::glue_parameter_count(&trait_item.generics),
                &self.required_layouts(method.symbol),
                method.caller,
            )
            .with_codecs(
                self.required_codecs(method.symbol, &|ty| {
                    substitute_trait_type(&inlined(&renamed(ty, &renaming)), trait_item, bound)
                }),
                &self.js,
            );
        let selected_callables: Vec<_> = callables
            .iter()
            .map(|(parameter, callable)| {
                (
                    parameter.clone(),
                    substitute_trait_type(callable, trait_item, bound),
                )
            })
            .collect();
        self.inline_callables(&mut own, &selected_callables);
        let mut type_params = self.callable_type_params(
            &own.type_params,
            Some(&trait_item.generics),
            &generics,
            |ty| substitute_trait_type(ty, trait_item, bound),
        );
        type_params.extend(
            associated
                .iter()
                .map(|name| self.associated_type_param(name)),
        );
        params.extend(own.into_params());
        // A method signature checks its parameters both ways, so the record of an impl,
        // whose `&mut Self` is one representation, fits a parameter that allows either.
        let signature = self.js.method_signature(
            &value_case(&symbol.name),
            type_params,
            params,
            self.method_output(
                &method.output,
                &substitute_trait_type(
                    &inlined(&renamed(&method.output, &renaming)),
                    trait_item,
                    bound,
                ),
            ),
        );
        self.restore_projections(before);
        Some(signature)
    }
}
