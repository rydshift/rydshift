//! The record a local impl is at run time: each method of the trait, bound to the impl's.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::TraitId;

use rydshift_ir::generics::{GenericParamKind, TraitRef};
use rydshift_ir::item::{Impl, RequirementCaller, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::TsCodegen;
use crate::index_number;
use crate::runtime::island::IslandMember;
use crate::calls::records::held::Counting;
use crate::calls::records::members::runtime_bound;
use crate::drops::carries_associated_glue;
use crate::index::CrateIndex;
use crate::js::Param as JsParam;
use crate::names::{Positional, value_case};
use crate::runtime::records::RecordParameter;
use crate::runtime::trait_records::TraitMethod;
use crate::runtime::{RuntimeType, RuntimeValue};
use crate::types::boxed::boxed_mutable_reference;
use crate::types::held_as_runtime_hasher;

use super::member_bounds::std_member_contract;
use crate::items::substitutions::{substitute_self, substitute_trait_ref, substitute_trait_type};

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

mod copied;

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
            // An impl's own `try_fold` member is written as its function is.
            let _try_fold = self.try_fold_scope(function);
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
            let contract = std_member_contract(trait_ref, &symbol.name, function);
            let member_generics = declared
                .map(|method| &method.generics)
                .or(contract.as_ref())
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
                .forwarding()
                .with_codecs(declared.map_or_else(Vec::new, |method| {
                    self.required_codecs(method.symbol, &|ty| match trait_item {
                        Some(declaration) => substitute_trait_type(ty, declaration, trait_ref),
                        None => substitute_self(ty, &trait_ref.self_ty),
                    })
                }), &self.js);
            let own_caller = own.caller.is_some();
            let own_codecs = own.codec_names();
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
            // An impl's own `fold` or `try_fold` is handed the codecs it needs of what its own type
            // parameters build by a call of the program's, and by none of the runtime's, whose
            // values it holds as handles.
            // A standard trait's method of the program's impl is handed the codecs it needs by
            // a call of the program's only where that call can name them, `fold`'s and
            // `try_fold`'s right after what they take; any other's are handles, which nothing
            // hands, after all else.
            let built = self.built_codecs(implementation.symbol).len();
            let required = self
                .krate
                .layouts_of(function.symbol.krate)
                .map_or(0, |layouts| layouts.codecs(function.symbol).len())
                .saturating_sub(built);
            let folds_codecs = matches!(trait_ref.trait_id, TraitId::Std(_)) && required > 0;
            let named_codecs = trait_ref.trait_id == TraitId::Std(StdTrait::Iterator)
                && matches!(symbol.name.as_str(), "fold" | "try_fold");
            let fold_codecs = "foldCodecs";
            let codecs_param = || JsParam {
                name: fold_codecs.to_owned(),
                ty: Some(self.js.ty_unknown()),
                optional: true,
            };
            if named_codecs {
                params.push(codecs_param());
            }
            params.extend(own.into_params());
            // A method of a trait whose calls hand a location takes one, which a method that
            // tracks no caller ignores.
            if !own_caller
                && matches!(
                    trait_ref.trait_id,
                    TraitId::Std(
                        StdTrait::Clone
                            | StdTrait::PartialEq
                            | StdTrait::PartialOrd
                            | StdTrait::From
                            | StdTrait::Into
                            | StdTrait::TryFrom
                            | StdTrait::TryInto
                    )
                )
            {
                let mut location = self.location_param();
                location.name.insert(0, '_');
                params.push(location);
            }
            if folds_codecs && !named_codecs {
                params.push(codecs_param());
            }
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
                    &|candidate| {
                        let substituted = match trait_item {
                            Some(declaration) => {
                                substitute_trait_ref(candidate, declaration, trait_ref)
                            }
                            None => candidate.clone(),
                        };
                        // `Self`'s associated types are what the impl gives them.
                        substituted.map_types(|ty| {
                            ty.replaced(&|part| {
                                let Type::Projection {
                                    trait_ref: projected,
                                    associated,
                                } = part
                                else {
                                    return None;
                                };
                                if **projected != *trait_ref {
                                    return None;
                                }
                                implementation
                                    .associated_types
                                    .iter()
                                    .find(|value| value.id == *associated)
                                    .map(|value| value.ty.clone())
                            })
                        })
                    },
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
            arguments.extend(own_codecs.iter().map(|name| self.js.ident(name)));
            if folds_codecs || named_codecs {
                arguments.extend((0..required).map(|index| {
                    JsExpression::new_ts_as_expression(
                        SPAN,
                        self.js.call(
                            self.island_member(IslandMember::FoldCodec),
                            [self.js.ident(fold_codecs), self.js.number(index_number(index))],
                        ),
                        self.js.ty_never(),
                        &self.js,
                    )
                }));
            }
            arguments.extend(
                self.built_codecs(implementation.symbol)
                    .iter()
                    .map(|name| self.js.ident(name)),
            );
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

        if let Some(counting) = Counting::of(trait_ref.trait_id) {
            self.read_defaults(
                counting,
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
            if !associated.has_own_generics
                && carries_associated_glue(trait_ref.trait_id)
                && let Some(glue) = self.drop_function(&associated.ty)
            {
                let projection = Type::Projection {
                    trait_ref: Box::new(trait_ref.clone()),
                    associated: associated.id.clone(),
                };
                let glue = if held_as_runtime_hasher(&projection) {
                    self.hasher_glue(glue, &associated.ty)
                } else {
                    glue
                };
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
                let mut record = self.trait_record(proof, span)?;
                let supertraits = proof
                    .supertraits
                    .iter()
                    .filter(|nested| runtime_bound(nested.trait_ref.trait_id))
                    .map(|nested| {
                        Some((
                            self.trait_record_member(nested.trait_ref.trait_id, span)?,
                            self.trait_record(nested, span)?,
                        ))
                    })
                    .collect::<Option<Vec<_>>>()?;
                if !supertraits.is_empty() {
                    record = self.js.object_with_spread(record, supertraits);
                }
                properties.push((
                    self.associated_bound_member_name(&associated.id, bound_index)?,
                    record,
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
}
