//! The record a local impl is at run time: each method of the trait, bound to the impl's.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::TraitId;
use std::collections::HashSet;

use rydshift_ir::generics::{GenericParamKind, Generics, TraitRef};
use rydshift_ir::item::{Impl, RequirementCaller, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::calls::records::members::runtime_bound;
use crate::drops::carries_associated_glue;
use crate::index::CrateIndex;
use crate::items::substitutions::substitute_trait_ref;
use crate::js::Param as JsParam;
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
    fn method_bound_record(
        &self,
        declared: &Generics,
        bound: &TraitRef,
        first_dictionary: usize,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        for (index, candidate) in declared.bounds.iter().enumerate() {
            let Some(parameter) =
                self.bound_dictionary(first_dictionary.saturating_add(index), candidate)
            else {
                continue;
            };
            let record = self.js.ident(&parameter.name);
            if candidate == bound {
                return Some(record);
            }
            if let Some(path) = self.method_supertrait_path(candidate, bound, &mut HashSet::new()) {
                let mut record = record;
                for step in path {
                    record = self
                        .js
                        .member(record, &self.trait_record_member(step, span)?);
                }
                return Some(record);
            }
        }
        None
    }

    fn method_supertrait_path(
        &self,
        from: &TraitRef,
        to: &TraitRef,
        visiting: &mut HashSet<TraitRef>,
    ) -> Option<Vec<TraitId>> {
        if !visiting.insert(from.clone()) {
            return None;
        }
        let TraitId::User(symbol) = from.trait_id else {
            return None;
        };
        let declaration = self.index.user_trait(TraitId::User(symbol))?;
        for supertrait in &declaration.supertraits {
            let selected = substitute_trait_ref(supertrait, declaration, from);
            if &selected == to {
                return Some(vec![selected.trait_id]);
            }
            if let Some(mut rest) = self.method_supertrait_path(&selected, to, visiting) {
                rest.insert(0, selected.trait_id);
                return Some(rest);
            }
        }
        None
    }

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
            let member_generics = declared
                .map(|method| &method.generics)
                .unwrap_or(&function.generics);
            let own = self
                .member_generics(
                    member_generics,
                    &TraitRef::clone,
                    implementation.generics.bounds.len(),
                    impl_glue,
                    &self.met_required(function.symbol),
                    // A method of a standard trait's impl that tracks its caller takes the location
                    // a call through a bound hands; a call through a known impl may hand none.
                    declared.map_or_else(
                        || {
                            if function.caller.tracks() {
                                RequirementCaller::ImplTracked
                            } else {
                                RequirementCaller::Own
                            }
                        },
                        |method| method.caller,
                    ),
                )
                .forwarding();
            let own_caller = own.caller.is_some();
            let own_consts = own.const_names();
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
            for bound in &function.generics.bounds {
                if self.bound_dictionary(0, bound).is_none() {
                    continue;
                }
                let selected_bound = bound.map_types(|ty| {
                    ty.with_parameters(&|parameter| {
                        let position = function
                            .generics
                            .params
                            .iter()
                            .position(|candidate| candidate.id == *parameter)?;
                        member_generics
                            .params
                            .get(position)
                            .map(|declared| Type::Parameter(declared.id.clone()))
                    })
                });
                let Some(record) = self.method_bound_record(
                    member_generics,
                    &selected_bound,
                    implementation.generics.bounds.len(),
                    span,
                ) else {
                    self.error(
                        span,
                        format!(
                            "rydshift: `{}` has no record for one of its bounds",
                            symbol.name
                        ),
                    );
                    return None;
                };
                arguments.push(record);
            }
            arguments.extend(self.member_layouts(implementation.symbol, function.symbol, span));
            arguments.extend(self.forwarded_caller(function, own_caller, span));
            arguments.extend(self.forwarded_glue(
                &implementation.generics,
                &function.generics,
                |parameter| self.held_glue(&Type::Parameter(parameter.clone())),
                |parameter| {
                    let declared = function
                        .generics
                        .params
                        .iter()
                        .position(|candidate| candidate.id == *parameter)
                        .and_then(|position| member_generics.params.get(position))
                        .map(|parameter| &parameter.id);
                    own_glue
                        .iter()
                        .find(|(own, _)| Some(own) == declared)
                        .map(|(_, name)| self.js.ident(name))
                },
            ));
            // A method with type parameters of its own leaves them all to be inferred, and so
            // does one of an impl whose bounds name associated types, which it declares.
            let inferred = own_parameters
                || !self
                    .bound_projections(None, &implementation.generics)
                    .is_empty();
            let mut type_arguments: Vec<_> = implementation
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
            // Then a type for each associated type its signature names, which the function
            // declares after its own parameters, as the record names it.
            if !inferred {
                let parameter_types = function.parameter_types();
                type_arguments.extend(
                    self.unresolved_projections(
                        Some(&implementation.generics),
                        &function.generics,
                        parameter_types
                            .iter()
                            .map(AsRef::as_ref)
                            .chain(std::iter::once(&function.output)),
                    )
                    .iter()
                    .map(|projection| self.compile_type(projection)),
                );
            }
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
            let type_params = self.callable_type_params(
                &own_type_params,
                Some(&implementation.generics),
                &function.generics,
                Clone::clone,
            );
            properties.push((
                value_case(&symbol.name),
                self.js
                    .constrained_arrow_expr(type_params, params, output, call),
            ));
            self.restore_projections(before);
        }

        self.default_members(
            implementation,
            trait_item,
            record_name,
            runtime_supertraits,
            span,
            &mut properties,
        )?;

        if let TraitId::Std(trait_id @ (StdTrait::FmtWrite | StdTrait::IoWrite)) =
            trait_ref.trait_id
        {
            self.write_defaults(
                trait_id,
                &implementation.self_ty,
                record_name,
                &mut properties,
            );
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
                && let Some(glue) = self.drop_function(&associated.ty)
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
