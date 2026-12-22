//! The record a local impl is at run time: each method of the trait, bound to the impl's.

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::TraitId;

use crate::expressions::addressed::signatures::Slot;
use rydshift_ir::generics::{GenericParam, GenericParamKind, TraitRef};
use rydshift_ir::item::{Impl, Trait};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::hasher::BuildHasherMethod;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;
use rydshift_ir::types::tried::standard_projections;

use crate::TsCodegen;
use crate::calls::records::held::Counting;
use crate::index_number;
use crate::js::Param as JsParam;
use crate::names::{Positional, value_case};
use crate::runtime::RuntimeValue;
use crate::runtime::island::IslandMember;
use crate::runtime::records::{HasherForwarding, RecordParameter};
use crate::runtime::types::RuntimeType;

use super::member_bounds::std_member_contract;
use crate::items::substitutions::{
    substitute_self, substitute_standard_trait_ref, substitute_trait_ref, substitute_trait_type,
};

mod associated;
mod caller;
mod copied;
mod either;
mod extras;
pub(super) mod lent;
mod named;

use caller::member_caller;
pub(super) use either::object_reference;
use either::{held_object, unpinned};
use named::own_named;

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
                            && matches!(unpinned(ty), Type::Reference { mutable: true, pointee }
                                if **pointee == implementation.self_ty)
                            && held_object(ty, self.index)
                    }
                })
                .collect();
            let lent: Vec<_> = parameter_types
                .iter()
                .enumerate()
                .map(|(index, ty)| {
                    (index == 0)
                        .then(|| self.lent_receiver(trait_ref.trait_id, ty))
                        .flatten()
                })
                .collect();
            let made_by_generic =
                self.member_mappings(declared, &parameter_types, &object_behind_generic, span);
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
            // The declaration's parameters are the function's own, in the same places, which the
            // member names as the function does.
            let renamed = declared
                .map(|method| &method.generics)
                .or(contract.as_ref())
                .map(|declaration| own_named(declaration, &function.generics));
            let member_generics = renamed.as_ref().unwrap_or(&function.generics);
            // What the declaration's bounds name of the trait's `Self` and parameters is the
            // impl's; `Self`'s associated types are what the impl gives them, and what the
            // standard library's impls of `Try` give is written as its type.
            let at_impl = |bound: &TraitRef| {
                let substituted = match trait_item {
                    Some(declaration) => substitute_trait_ref(bound, declaration, trait_ref),
                    None => substitute_standard_trait_ref(bound, &function.generics, trait_ref),
                };
                substituted.map_types(|ty| {
                    standard_projections(&ty.replaced(&|part| {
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
                    }))
                })
            };
            // What hashes a value hands the member the runtime's hasher, whose record is known.
            let hashes = trait_ref.trait_id == TraitId::Std(StdTrait::Hash);
            let mut own = self
                .member_generics(
                    member_generics,
                    &at_impl,
                    implementation.generics.bounds.len(),
                    impl_glue,
                    &self.met_required(function.symbol),
                    member_caller(declared, function, trait_ref.trait_id),
                )
                .forwarding()
                .with_codecs(
                    declared.map_or_else(Vec::new, |method| {
                        self.required_codecs(method.symbol, &|ty| match trait_item {
                            Some(declaration) => substitute_trait_type(ty, declaration, trait_ref),
                            None => substitute_self(ty, &trait_ref.self_ty),
                        })
                    }),
                    &self.js,
                );
            if hashes {
                own.dictionaries.clear();
                own.glue.clear();
            }
            let own_caller = own.caller.is_some();
            let own_codecs = own.codec_names();
            let own_consts = own.const_names();
            let own_glue = own.glue_names();
            let mut own_type_params = own.type_params.clone();
            own_type_params.extend(associated);
            let mut params: Vec<_> = parameter_types
                .iter()
                .zip(&object_behind_generic)
                .zip(&made_by_generic)
                .enumerate()
                .map(|(index, ((ty, either), made))| JsParam {
                    name: format!("arg{index}"),
                    ty: Some(
                        if (hashes && index == 1)
                            || self.hasher_parameter(
                                ty,
                                Some(&implementation.generics),
                                &function.generics,
                            )
                        {
                            self.runtime_type(RuntimeType::Hasher)
                        } else if lent.get(index).is_some_and(Option::is_some) {
                            self.lent_parameter_type(ty)
                        } else if *either {
                            self.js.ty_union(vec![
                                self.compile_type(ty),
                                self.runtime_type_with_arguments(
                                    RuntimeType::Ref,
                                    vec![self.compile_type(ty)],
                                ),
                            ])
                        } else if made.is_some() {
                            self.taken_type(ty)
                        } else if let Type::Reference {
                            mutable: false,
                            pointee,
                        } = ty.as_ref()
                            && self.addressed_pointee(pointee)
                            && !self.signature_ref(function, Slot::Parameter(index), ty)
                        {
                            // An addressed reference the method takes as the value.
                            self.compile_type(pointee)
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
                .zip(made_by_generic)
                .zip(lent)
                .map(|(((param, either), made), lent)| {
                    let argument = self.js.ident(&param.name);
                    if let Some(how) = lent {
                        self.lent_argument(how, argument)
                    } else if *either {
                        self.js.call(self.runtime(RuntimeValue::Deref), [argument])
                    } else {
                        match made {
                            Some(mapping) => self.js.call(mapping, [argument]),
                            None => argument,
                        }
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
            let fold_codecs = RecordParameter::FoldCodecs.as_str();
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
                if !Self::has_bound_dictionary(bound) {
                    continue;
                }
                if hashes {
                    arguments.push(
                        self.runtime_member(
                            RuntimeValue::Hasher,
                            HasherForwarding::Record.as_str(),
                        ),
                    );
                    continue;
                }
                // What the standard library's impls of `Try` give is written as its type.
                let selected_bound = bound
                    .with_arguments(&|parameter| {
                        let position = function
                            .generics
                            .params
                            .iter()
                            .position(|candidate| candidate.id == *parameter)?;
                        member_generics
                            .params
                            .get(position)
                            .map(GenericParam::argument)
                    })
                    .map_types(standard_projections);
                let Some(record) = self.method_bound_record(
                    member_generics,
                    &selected_bound,
                    implementation.generics.bounds.len(),
                    &at_impl,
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
                            [
                                self.js.ident(fold_codecs),
                                self.js.number(index_number(index)),
                            ],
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
            // A member says what it returns: its record is often an argument of the call it makes,
            // which leaves nothing to infer from, and JSR takes nothing exported by inference.
            // Generic code holds what a `BuildHasher` makes as the runtime's hasher.
            let makes_hasher = trait_ref.trait_id == TraitId::Std(StdTrait::BuildHasher)
                && BuildHasherMethod::parse(&symbol.name) == Some(BuildHasherMethod::BuildHasher);
            let output = Some(if makes_hasher {
                self.runtime_type(RuntimeType::Hasher)
            } else {
                self.compile_type(&function.output)
            });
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

        let mut getters = Vec::new();
        self.record_extras(
            implementation,
            (trait_ref, record_name),
            span,
            &mut properties,
            &mut getters,
        )?;
        Some(self.record_with_getters(trait_ref, properties, getters))
    }
}
