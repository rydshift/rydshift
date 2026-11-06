//! The record a local impl is at run time: each method of the trait, bound to the impl's.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::TraitId;
use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::calls::records::members::runtime_bound;
use crate::drops::carries_associated_glue;
use crate::index::CrateIndex;
use crate::items::substitutions::{
    mentions_self, substitute_self, substitute_trait_ref, substitute_trait_type,
};
use crate::js::{Param as JsParam, TypeParam};
use crate::names::{Positional, value_case};
use crate::runtime::ordering::TraitMethod;
use crate::runtime::records::RecordParameter;
use crate::runtime::{RuntimeType, RuntimeValue};
use crate::types::boxed_mutable_reference;

/// Whether `concrete`, a parameter of an impl's function, is a mutable reference that the impl
/// keeps as the object itself, where the trait declares `declared`, a mutable reference to a
/// type parameter.
fn object_reference(declared: &Type, concrete: &Type, index: &CrateIndex<'_>) -> bool {
    matches!(
        declared,
        Type::Reference { mutable: true, pointee }
            if matches!(pointee.as_ref(), Type::Parameter(_) | Type::Projection { .. })
    ) && held_object(concrete, index)
}

/// Whether `concrete` is a mutable reference to an object, which the reference is.
fn held_object(concrete: &Type, index: &CrateIndex<'_>) -> bool {
    matches!(
        concrete,
        Type::Reference { mutable: true, pointee }
            if !matches!(
                pointee.as_ref(),
                Type::Parameter(_) | Type::Projection { .. } | Type::Function { .. } | Type::TraitObject(_)
            ) && !boxed_mutable_reference(pointee, index)
    )
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn impl_record_value(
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
            let parameter_types = function.parameter_types();
            // A standard trait's method borrows its receiver from generic code as that holds it.
            let object_behind_generic: Vec<bool> = parameter_types
                .iter()
                .enumerate()
                .map(|(index, ty)| match declared {
                    Some(method) => method
                        .params
                        .get(index)
                        .is_some_and(|declared| object_reference(declared, ty, self.index)),
                    None => {
                        index == 0
                            && matches!(ty.as_ref(), Type::Reference { mutable: true, pointee }
                                if **pointee == implementation.self_ty)
                            && held_object(ty, self.index)
                    }
                })
                .collect();
            // A method generic of its own binds the associated types its signature mentions,
            // as a function does, while its member is written.
            let own_parameters = function
                .generics
                .params
                .iter()
                .any(|param| matches!(param.kind, GenericParamKind::Type));
            let (before, associated) = self.bind_own_projections(
                &function.generics,
                parameter_types
                    .iter()
                    .map(AsRef::as_ref)
                    .chain(std::iter::once(&function.output)),
            );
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
            let mut own_type_params = own.type_params.clone();
            if own_parameters {
                own_type_params.extend(associated);
            }
            let mut params: Vec<_> = parameter_types
                .iter()
                .zip(&object_behind_generic)
                .enumerate()
                .map(|(index, (ty, either))| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(
                        if self.hasher_parameter(
                            ty,
                            Some(&implementation.generics),
                            &function.generics,
                        ) {
                            self.runtime_type(RuntimeType::Hasher)
                        } else if *either {
                            self.js.ty_union(vec![
                                self.compile_type(ty),
                                self.runtime_type_with_arguments(
                                    RuntimeType::Ref,
                                    vec![self.compile_type(ty)],
                                ),
                            ])
                        } else {
                            self.compile_type(ty)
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
            arguments.extend(self.member_layouts(implementation.symbol, function.symbol, span));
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
            // A method with type parameters of its own leaves them all to be inferred, and so
            // does one of an impl whose bounds name associated types, which it declares.
            let inferred = own_parameters
                || !self
                    .bound_projections(None, &implementation.generics)
                    .is_empty();
            let type_arguments = implementation
                .generics
                .params
                .iter()
                .filter_map(|param| match param.kind {
                    GenericParamKind::Type if !inferred => {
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
            // A hasher of the crate's that its `BuildHasher` makes is the runtime's wrapper of it.
            let call = if trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher) {
                self.build_hasher_member(implementation, &symbol.name, call, span)?
            } else {
                call
            };
            // A member that declares type parameters says what it returns: its record is
            // often an argument of the call it makes, which leaves nothing to infer from.
            let output = (!own_type_params.is_empty()).then(|| self.compile_type(&function.output));
            // A parameter that stands for a callable is one of its signature, as the function's.
            let type_params = own_type_params
                .iter()
                .map(|name| TypeParam {
                    name: name.clone(),
                    constraint: function
                        .generics
                        .params
                        .iter()
                        .find(|param| self.generic_parameter(&param.id) == *name)
                        .and_then(|param| {
                            self.callable_parameter_type(
                                &Type::Parameter(param.id.clone()),
                                Some(&implementation.generics),
                                &function.generics,
                            )
                        })
                        .map(|callable| self.compile_type(&callable)),
                })
                .collect();
            properties.push((
                value_case(&symbol.name),
                self.js
                    .constrained_arrow_expr(type_params, params, output, call),
            ));
            self.restore_projections(before);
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
            arguments.extend(
                implementation
                    .trait_consts
                    .iter()
                    .map(|argument| self.const_argument(argument, span)),
            );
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
                    // Any other bound the trait declares, such as a supertrait of a supertrait.
                    arguments.push(self.trait_record(proof, span)?);
                } else {
                    self.error(span, "rydshift: a default method bound has no proof");
                    return None;
                }
            }
            arguments.extend(own_dictionaries.iter().map(|name| self.js.ident(name)));
            arguments.extend(self.member_layouts(implementation.symbol, default.symbol, span));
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

        if trait_ref.trait_id == TraitId::Std(StdTrait::FmtWrite) {
            self.write_defaults(&implementation.self_ty, record_name, &mut properties);
        }

        // An error has no source where its impl of `Error` does not give one.
        if trait_ref.trait_id == TraitId::Std(StdTrait::Error)
            && !properties
                .iter()
                .any(|(name, _)| name == TraitMethod::Source.as_str())
        {
            let param = JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(&Type::Reference {
                    mutable: false,
                    pointee: Box::new(implementation.self_ty.clone()),
                })),
                optional: false,
            };
            properties.push((
                TraitMethod::Source.as_str().to_string(),
                self.js.arrow_expr(vec![param], self.js.null()),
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
                // Generic code holds a hasher as the runtime's, so nothing reads the record of
                // an associated type's `Hasher`.
                if !runtime_bound(proof.trait_ref.trait_id)
                    || proof.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher)
                {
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
