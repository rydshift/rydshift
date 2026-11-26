//! The signature of a method of a trait's record type.

use oxc_ast::ast::TSSignature;
use rydshift_ir::generics::GenericParamId;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::{Trait, TraitMethod as TraitMethodDeclaration};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::js::{Param as JsParam, TypeParam};
use super::super::super::names::value_case;
use super::super::substitutions::{
    at_bound, renamed, renamed_apart, substitute_trait_ref, substitute_trait_type,
};

impl<'a> TsCodegen<'_, 'a> {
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
        type_params.extend(associated.iter().map(|name| TypeParam {
            name: name.clone(),
            constraint: None,
        }));
        params.extend(own.into_params());
        // A method signature checks its parameters both ways, so the record of an impl,
        // whose `&mut Self` is one representation, fits a parameter that allows either.
        let signature = self.js.method_signature(
            &value_case(&symbol.name),
            type_params,
            params,
            self.compile_type(&substitute_trait_type(
                &inlined(&renamed(&method.output, &renaming)),
                trait_item,
                bound,
            )),
        );
        self.restore_projections(before);
        Some(signature)
    }
}
