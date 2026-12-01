//! The members of an impl's record that call the default methods of its trait it does not write.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::generics::TraitRef;
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::calls::records::members::runtime_bound;
use crate::items::substitutions::{
    mentions_self, substitute_self, substitute_trait_ref, substitute_trait_type,
};
use crate::js::Param as JsParam;
use crate::names::{Positional, value_case};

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
            let own = self
                .member_generics(
                    &default.generics,
                    &|own_bound| substitute_trait_ref(own_bound, declaration, trait_ref),
                    implementation.generics.bounds.len(),
                    Self::glue_parameter_count(&implementation.generics),
                    &self.required_layouts(method.symbol),
                    method.caller,
                )
                .forwarding()
                .with_codecs(
                    self.required_codecs(method.symbol, &|ty| {
                        substitute_trait_type(ty, declaration, trait_ref)
                    }),
                    &self.js,
                );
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
            for (position, bound) in trait_item
                .into_iter()
                .flat_map(|trait_item| &trait_item.generics.bounds)
                .enumerate()
            {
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
                    implementation
                        .associated_types
                        .iter()
                        .find(|value| value.id == *associated)
                        .map(|value| value.ty.clone())
                } else {
                    None
                };
                let given = given
                    .unwrap_or_else(|| substitute_trait_type(&projection, declaration, trait_ref));
                type_arguments.push(self.compile_type(&given));
            }
            let call =
                self.js
                    .call_typed(self.symbol(default.symbol, span), type_arguments, arguments);
            let output = Some(self.compile_type(&substitute_trait_type(
                &method.output,
                declaration,
                trait_ref,
            )));
            // A parameter that stands for a callable is one of its signature, as the default's.
            let type_params = self.callable_type_params(
                &own_type_params,
                Some(&declaration.generics),
                &default.generics,
                |ty| substitute_trait_type(ty, declaration, trait_ref),
            );
            properties.push((
                value_case(&declared.name),
                self.js
                    .constrained_arrow_expr(type_params, params, output, call),
            ));
        }
        Some(())
    }
}
