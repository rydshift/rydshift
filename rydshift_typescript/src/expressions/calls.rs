//! Resolved calls.

mod type_arguments;

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::{
    Call, CallItem, ConstArgument, ProofSource, StdTraitMethodName, TraitId, TraitMethodId,
};
use rydshift_ir::expression::Expression;
use rydshift_ir::host::HostCall;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::js::Param as JsParam;
use super::super::names::Positional;
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::trait_records::TraitMethod;
use super::program_callables::Called;
use super::trait_calls::OwnArguments;
use crate::calls::records::members::runtime_dictionary;
use crate::calls::std_traits::StdTraitCall;

/// How a call's layout site lays out the layouts a function of the crate is handed.
#[derive(Clone, Copy)]
pub(crate) enum SiteLayouts {
    /// A direct call of a trait impl's method: the impl record's layouts, then the method's.
    AfterRecord,
    /// The function's own, a site of the function itself.
    Own,
}

impl<'a> TsCodegen<'_, 'a> {
    /// `call`, lowered by what it calls.
    pub(super) fn call_expression(
        &self,
        call: &Call,
        arguments: &[Expression],
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        self.caller_consumed.set(false);
        if let Some(provided) = call.provided.as_deref()
            && let Some(called) = self.provided_call(provided, call, arguments, output, span)
        {
            return called;
        }
        self.dispatched_call(call, arguments, output, span)
    }

    pub(super) fn dispatched_call(
        &self,
        call: &Call,
        arguments: &[Expression],
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let arguments: Vec<&Expression> = arguments.iter().collect();
        match &call.item {
            CallItem::Function(symbol) => {
                let callee = self.index.function(*symbol);
                let operands = self.operands(&arguments);
                // What the arguments lend turned for the call is turned back as it ends.
                let outer = self.lent_restores.take();
                let mut values: Vec<_> = operands
                    .into_iter()
                    .zip(&arguments)
                    .enumerate()
                    .map(|(index, (value, argument))| match &callee {
                        Some(callee) => {
                            self.function_argument(value, index, argument, call, callee, span)
                        }
                        None => value,
                    })
                    .collect();
                let restores = self.lent_restores.replace(outer);
                values.extend(self.generic_arguments(call, *symbol, span));
                let type_arguments = self.explicit_type_arguments(
                    call,
                    *symbol,
                    arguments.iter().map(|argument| &argument.ty),
                    output,
                );
                let called = if Self::converts_program_callables(call) {
                    self.erased_call(self.symbol(*symbol, span), values, output)
                } else {
                    self.js
                        .call_typed(self.symbol(*symbol, span), type_arguments, values)
                };
                // Generic code hands back whatever reference it holds. This caller keeps a
                // value of the type it chose as a `Ref` or as the object itself, and takes the
                // one it keeps.
                let adapted = self
                    .index
                    .function(*symbol)
                    .filter(|callee| self.generic_reference(&callee.function.output))
                    .and_then(|_| match output {
                        Type::Reference {
                            mutable: true,
                            pointee,
                        } if !matches!(
                            pointee.as_ref(),
                            Type::Parameter(_) | Type::Projection { .. }
                        ) =>
                        {
                            if self.reference_is_boxed(pointee) {
                                Some(RuntimeValue::AsRef)
                            } else if matches!(
                                pointee.peel_references(),
                                Type::Std(
                                    StdType::Ref
                                        | StdType::RefMut
                                        | StdType::MutexGuard
                                        | StdType::RwLockReadGuard
                                        | StdType::RwLockWriteGuard
                                        | StdType::PeekMut,
                                    _
                                )
                            ) {
                                None
                            } else {
                                Some(RuntimeValue::Deref)
                            }
                        }
                        Type::Reference { .. }
                        | Type::Unit
                        | Type::Never
                        | Type::Bool
                        | Type::Char
                        | Type::Str
                        | Type::Int(_)
                        | Type::Float(_)
                        | Type::Tuple(_)
                        | Type::Array { .. }
                        | Type::Slice(_)
                        | Type::Function { .. }
                        | Type::TraitObject(_)
                        | Type::Host(_)
                        | Type::Adt(..)
                        | Type::Std(_, _)
                        | Type::Parameter(_)
                        | Type::Projection { .. } => None,
                    });
                let called = match adapted {
                    Some(adapter) => self.js.call(self.runtime(adapter), [called]),
                    None => called,
                };
                // What generic code gives back of a value of the program's it took as a function
                // is that value again.
                let called = self.restored_after(called, restores, output);
                let called = match &callee {
                    Some(callee) => self.program_values_in(
                        called,
                        &callee.function.output,
                        output,
                        Called {
                            call,
                            generics: (callee.parent_generics, &callee.function.generics),
                        },
                        span,
                    ),
                    None => called,
                };
                self.hasher_result(called, call, callee.as_ref(), output)
            }
            CallItem::Host(host) => match host.as_ref() {
                HostCall::Web(web) => self.host_call(web, &call.proofs, &arguments, output, span),
                HostCall::Swift(_) => self.rejected(span, "rydshift: a binding of Apple's platforms came to the TypeScript back end, which does not reach them"),
            },
            CallItem::Std(item) => {
                let called = self.consuming_ranges(|| {
                    self.std_call(
                        StdCall {
                            item: *item,
                            impls: &call.proofs,
                            layouts: call.layouts,
                            caller: call.caller,
                            site: call.site,
                        },
                        &arguments,
                        output,
                        span,
                    )
                });
                // A call given nothing, such as `Vec::new()`, learns what it holds from the
                // type it makes wherever nothing around it says.
                if arguments.is_empty()
                    && matches!(output, Type::Std(_, parts) if !parts.is_empty())
                {
                    JsExpression::new_ts_satisfies_expression(
                        SPAN,
                        called,
                        self.compile_type(output),
                        &self.js,
                    )
                } else {
                    called
                }
            }
            CallItem::TraitMethod {
                trait_id,
                method: TraitMethodId::User(method),
            } => {
                let Some(proof) = call
                    .proofs
                    .iter()
                    .find(|proof| proof.trait_ref.trait_id == *trait_id)
                else {
                    return self.rejected(span, "rydshift: trait method without its proof");
                };
                if let ProofSource::Vtable { supertraits } = &proof.source {
                    return self.call_vtable_method(
                        *method,
                        supertraits,
                        &arguments,
                        OwnArguments {
                            const_arguments: &call.const_arguments,
                            proofs: call.proofs.get(1..).unwrap_or_default(),
                            layouts: call.layouts,
                            caller: call.caller,
                            type_arguments: &call.type_arguments,
                        },
                        span,
                    );
                }
                let Some(record) = self.trait_record(proof, span) else {
                    return self.js.undefined();
                };
                let Some(symbol) = self.krate.symbols.get(*method) else {
                    return self.rejected(span, "rydshift: trait method without its name");
                };
                let mut values = self.operands(&arguments);
                values.extend(self.method_generic_arguments(
                    *trait_id,
                    *method,
                    OwnArguments {
                        const_arguments: &call.const_arguments,
                        proofs: call.proofs.get(1..).unwrap_or_default(),
                        layouts: call.layouts,
                        caller: call.caller,
                        type_arguments: &call.type_arguments,
                    },
                    span,
                ));
                self.js
                    .call(self.js.member(record, &value_case(&symbol.name)), values)
            }
            CallItem::TraitMethod {
                method: TraitMethodId::Std(method),
                ..
            } => match method.method {
                StdTraitMethodName::Into => {
                    let Some(proof) = call.proofs.first() else {
                        return self.rejected(span, "rydshift: Into::into without its proof");
                    };
                    // A record of `Into`: a bound's, or an impl of the crate's own.
                    if matches!(
                        proof.source,
                        ProofSource::EnclosingBound { .. }
                            | ProofSource::AssociatedTypeBound { .. }
                            | ProofSource::Local(_)
                    ) {
                        let Some(record) = self.trait_record(proof, span) else {
                            return self.js.undefined();
                        };
                        // An impl that tracks its caller takes the location the call hands.
                        let mut values = self.operands(&arguments);
                        values.extend(self.handed_caller(
                            self.record_caller(proof, call.caller, call.site),
                            span,
                        ));
                        return self
                            .js
                            .call(self.js.member(record, TraitMethod::Into.as_str()), values);
                    }
                    let Some(from) = proof
                        .nested
                        .iter()
                        .find(|nested| nested.trait_ref.trait_id == TraitId::Std(StdTrait::From))
                    else {
                        return self.rejected(span, "rydshift: Into::into without its From proof");
                    };
                    // A `From` of the standard library is a conversion the back end knows.
                    if matches!(from.source, ProofSource::Standard | ProofSource::Builtin) {
                        return self.standard_trait_call(
                            StdTraitCall {
                                method: StdTraitMethodName::From,
                                proofs: std::slice::from_ref(from),
                                layouts: call.layouts,
                                caller: None,
                                site: None,
                            },
                            &arguments,
                            output,
                            span,
                        );
                    }
                    let Some(record) = self.trait_record(from, span) else {
                        return self.js.undefined();
                    };
                    // `into` tracks its caller and hands its location to the `from` it calls.
                    let mut values = self.operands(&arguments);
                    values.extend(self.handed_caller(call.caller, span));
                    self.js
                        .call(self.js.member(record, TraitMethod::From.as_str()), values)
                }
                StdTraitMethodName::From
                | StdTraitMethodName::Deref
                | StdTraitMethodName::DerefMut
                | StdTraitMethodName::IndexMut
                | StdTraitMethodName::TryFrom
                | StdTraitMethodName::TryInto
                | StdTraitMethodName::IntoIterator
                | StdTraitMethodName::FromIterator
                | StdTraitMethodName::Index
                | StdTraitMethodName::Hash
                | StdTraitMethodName::FromStr
                | StdTraitMethodName::Format(_)
                | StdTraitMethodName::View(_)
                | StdTraitMethodName::ToString
                | StdTraitMethodName::ToOwned
                | StdTraitMethodName::Sum
                | StdTraitMethodName::Product
                | StdTraitMethodName::Extend
                | StdTraitMethodName::ExtendOne
                | StdTraitMethodName::ExtendReserve
                | StdTraitMethodName::TypeId
                | StdTraitMethodName::Source
                | StdTraitMethodName::Hasher(_)
                | StdTraitMethodName::Write(_)
                | StdTraitMethodName::IoWrite(_)
 | StdTraitMethodName::IoRead(_)
 | StdTraitMethodName::BufRead(_)
 | StdTraitMethodName::Seek(_)
                | StdTraitMethodName::RangeBounds(_)
                | StdTraitMethodName::Report
                | StdTraitMethodName::BuildHasher => self.standard_trait_call(
                    StdTraitCall {
                        method: method.method,
                        proofs: &call.proofs,
                        layouts: call.layouts,
                        caller: call.caller,
                        site: call.site,
                    },
                    &arguments,
                    output,
                    span,
                ),
            },
        }
    }

    /// What a function of the crate is handed after its operands for its generics: its const
    /// arguments, the record of each of its bounds, and the glue of its type arguments.
    pub(crate) fn generic_arguments(
        &self,
        call: &Call,
        symbol: SymbolId,
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        self.generic_arguments_at(call, symbol, span, SiteLayouts::AfterRecord)
    }

    /// What a function of the crate is handed for its generics at `call`, whose layout site
    /// lays out the layouts as `site` says.
    pub(crate) fn generic_arguments_at(
        &self,
        call: &Call,
        symbol: SymbolId,
        span: SpanId,
        site: SiteLayouts,
    ) -> Vec<JsExpression<'a>> {
        let mut values: Vec<JsExpression<'a>> = call
            .const_arguments
            .iter()
            .map(|argument| self.const_argument(argument, span))
            .collect();
        values.extend(
            call.proofs
                .iter()
                .filter(|proof| runtime_dictionary(proof.trait_ref.trait_id))
                .filter_map(|proof| {
                    let record = self.trait_record(proof, span)?;
                    Some(self.held_callable_record(record, proof, call, span))
                }),
        );
        // A direct call of a trait impl carries the impl record's layouts first. The function is
        // handed only its own; the record's member handles the trait method's requirements.
        let record = match site {
            SiteLayouts::AfterRecord => self
                .index
                .implementation_of(symbol)
                .map_or(0, |implementation| {
                    self.needed_layouts(implementation.symbol).len()
                }),
            SiteLayouts::Own => 0,
        };
        let own = self.needed_layouts(symbol).len();
        let handed = self.site_layouts(call.layouts, span);
        values.extend(handed.into_iter().skip(record).take(own));
        let callee = self.index.function(symbol);
        if callee
            .as_ref()
            .is_some_and(|callee| callee.function.caller.tracks())
        {
            values.push(match call.caller {
                // A location that cannot be made is reported where it is made.
                Some(caller) => self
                    .caller_location(caller, span)
                    .unwrap_or_else(|| self.js.undefined()),
                None => self.rejected(
                    span,
                    "rydshift: a call of a `#[track_caller]` function without its caller location",
                ),
            });
        }
        values.extend(self.handed_codecs(call, span));
        if let Some(callee) = callee {
            // What generic code drops of a value of the program's it takes as a function is
            // the value that function holds.
            let generics = (callee.parent_generics, &callee.function.generics);
            values.extend(self.glue_arguments_with(
                callee.parent_generics,
                &callee.function.generics,
                &call.type_arguments,
                &|parameter, argument, glue| {
                    self.callable_glue(parameter, argument, glue, Called { call, generics })
                },
            ));
        }
        values
    }

    /// A generic function of the crate as a value. One that is handed nothing for its generics
    /// is the function itself; any other is a function that hands them over.
    pub(super) fn function_value(&self, call: &Call, ty: &Type, span: SpanId) -> JsExpression<'a> {
        let CallItem::Function(symbol) = &call.item else {
            return self.rejected(span, "rydshift: a function value that is not a function");
        };
        let handed = self.generic_arguments(call, *symbol, span);
        let has_glue_parameters = self.index.function(*symbol).is_some_and(|declaration| {
            declaration
                .parent_generics
                .map(Self::glue_parameter_count)
                .unwrap_or_default()
                .saturating_add(Self::glue_parameter_count(&declaration.function.generics))
                > 0
        });
        if handed.is_empty() && !has_glue_parameters && call.caller != Some(CallerLocation::Handed)
        {
            return self.symbol(*symbol, span);
        }
        let Type::Function { params, output, .. } = ty else {
            return self.rejected(span, "rydshift: function value without a function type");
        };
        let mut parameters: Vec<_> = params
            .iter()
            .enumerate()
            .map(|(index, ty)| JsParam {
                name: Positional::Argument.name(index),
                ty: Some(self.compile_type(ty)),
                optional: false,
            })
            .collect();
        if call.caller == Some(CallerLocation::Handed) {
            let mut call_site = self.caller_param();
            call_site.name = "callSite".to_owned();
            parameters.push(call_site);
            parameters.push(self.caller_param());
        }
        let values: Vec<_> = parameters
            .iter()
            .take(params.len())
            .map(|parameter| self.js.ident(&parameter.name))
            .chain(handed)
            .collect();
        let called = self.js.call_typed(
            self.symbol(*symbol, span),
            self.explicit_type_arguments(call, *symbol, params, output),
            values,
        );
        self.js.arrow(
            parameters,
            Some(self.compile_type(output)),
            vec![self.js.ret(Some(called))],
        )
    }

    pub(crate) fn const_argument(
        &self,
        argument: &ConstArgument,
        span: SpanId,
    ) -> JsExpression<'a> {
        match argument {
            ConstArgument::Parameter(parameter) => self.js.ident(&self.const_parameter(parameter)),
            ConstArgument::Value { value, ty } => self.literal(value, ty, span),
            ConstArgument::Built { expression, .. } => self.compile_expr(expression),
        }
    }
}
