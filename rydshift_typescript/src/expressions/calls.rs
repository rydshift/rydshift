//! Resolved calls.

mod given;
mod given_adts;
pub(crate) mod given_apart;
mod given_held;
mod given_objects;
mod given_places;
mod given_sides;
mod given_walk;
mod given_within;
mod handed_reach;
mod handed_within;
mod kept_cows;
mod type_arguments;

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::call::std_methods::StdTraitMethodName;
use rydshift_ir::call::{Call, CallItem, ProofSource, TraitId, TraitMethodId};
use rydshift_ir::expression::Expression;
use rydshift_ir::host::HostCall;
use rydshift_ir::places::dereferenced_guard;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::names::value_case;
use super::super::runtime::trait_records::TraitMethod;
use super::addressed::called::Handed;
use super::addressed::signatures::Slot;
use super::program_callables::{Called, Turning};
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
        self.hands_standard_callables(call, arguments);
        // A cell's guard gives the place it was borrowed at (`RefCell.laidOut`).
        if !self.places_its_borrows(&call.item)
            && !self.places_text(&call.item, arguments, output)
            && dereferenced_guard(call, arguments).is_none()
            && !self.lent_to_change_by_bound(call, arguments, output)
        {
            self.unplaced_given(call, output, arguments, span);
        }
        self.unplaced_handed(call, arguments, output, span);
        let callables = self.feed_callables(call, arguments);
        // What the arguments lend turned for the call is turned back as it ends.
        let outer = self.lent_restores.take();
        let called = call
            .provided
            .as_deref()
            .and_then(|provided| self.provided_call(provided, call, arguments, output, span))
            .unwrap_or_else(|| {
                let dispatch = || self.dispatched_call(call, arguments, output, span);
                if self.reads_no_place(&call.item) {
                    let handed = arguments
                        .iter()
                        .map(|argument| (argument, Handed::Unread))
                        .collect();
                    self.calling_with(handed, dispatch)
                } else {
                    dispatch()
                }
            });
        self.fed_callables.borrow_mut().truncate(callables);
        let restores = self.lent_restores.replace(outer);
        let called = self.restored_after(
            called,
            restores,
            (output, || self.called_type(call, output)),
        );
        self.given_back(called, call, output, span)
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
                // An addressed reference is handed as its `Ref` where the function keeps it, or
                // where it holds it as a value of a type parameter.
                let kept: Vec<bool> = match &callee {
                    Some(callee) => callee
                        .function
                        .parameter_types()
                        .iter()
                        .zip(&arguments)
                        .enumerate()
                        .map(|(position, (declared, argument))| {
                            self.signature_ref(callee.function, Slot::Parameter(position), declared)
                                || matches!(
                                    declared.as_ref(),
                                    Type::Parameter(_) | Type::Projection { .. }
                                ) && self.addressed_reference(&argument.ty)
                        })
                        .collect(),
                    None => Vec::new(),
                };
                let operands = self.operands_keeping(&arguments, &kept);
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
                let carries = callee.as_ref().is_some_and(|callee| {
                    self.carries_borrowed_callables(
                        callee,
                        arguments.iter().map(|argument| &argument.ty),
                        Called {
                            call,
                            generics: (callee.parent_generics, &callee.function.generics),
                        },
                    )
                });
                let called = if carries || Self::converts_program_callables(call) {
                    self.erased_call(self.symbol(*symbol, span), values, output)
                } else {
                    self.js
                        .call_typed(self.symbol(*symbol, span), type_arguments, values)
                };
                // What generic code gives back of a value of the program's it took as a function
                // is that value again.
                let called = self.restored_after(
                    called,
                    restores,
                    (output, || self.called_type(call, output)),
                );
                let called = match &callee {
                    Some(callee) => self.program_values_in(
                        called,
                        &callee.function.output,
                        output,
                        Turning::Callables(Called {
                            call,
                            generics: (callee.parent_generics, &callee.function.generics),
                        }),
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
                if let ProofSource::Vtable { supertraits, .. } = &proof.source {
                    return self.call_vtable_method(
                        *method,
                        proof,
                        supertraits,
                        &arguments,
                        OwnArguments {
                            const_arguments: &call.const_arguments,
                            proofs: call.proofs.get(1..).unwrap_or_default(),
                            layouts: call.layouts,
                            caller: call.caller,
                            type_arguments: &call.type_arguments,
                            call: Some(call),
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
                let mut values = self.method_arguments(*method, &arguments, span);
                self.plain_selves(&mut values, (proof, *method), &arguments, span);
                self.witnessed_method_cows(
                    &mut values,
                    (*method, &arguments),
                    call.proofs.get(1..).unwrap_or_default(),
                    span,
                );
                values.extend(self.method_generic_arguments(
                    *trait_id,
                    *method,
                    OwnArguments {
                        const_arguments: &call.const_arguments,
                        proofs: call.proofs.get(1..).unwrap_or_default(),
                        layouts: call.layouts,
                        caller: call.caller,
                        type_arguments: &call.type_arguments,
                        call: Some(call),
                    },
                    span,
                ));
                let types =
                    self.record_method_type_arguments(*trait_id, *method, &proof.trait_ref, call);
                let made = self.js.call_typed(
                    self.js.member(record, &value_case(&symbol.name)),
                    types,
                    values,
                );
                // What the record gives of a callable's signature holds the callable the call
                // handed, which the program's type names.
                if self.record_output_widened(*trait_id, *method) {
                    return JsExpression::new_ts_as_expression(
                        SPAN,
                        made,
                        self.compile_type(output),
                        &self.js,
                    );
                }
                made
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
                | StdTraitMethodName::CloneInto
                | StdTraitMethodName::Sum
                | StdTraitMethodName::Product
                | StdTraitMethodName::Extend
                | StdTraitMethodName::ExtendOne
                | StdTraitMethodName::ExtendReserve
                | StdTraitMethodName::TypeId
                | StdTraitMethodName::Source
                | StdTraitMethodName::Description
                | StdTraitMethodName::Cause
                | StdTraitMethodName::Hasher(_)
                | StdTraitMethodName::Write(_)
                | StdTraitMethodName::IoWrite(_)
 | StdTraitMethodName::IoRead(_)
 | StdTraitMethodName::BufRead(_)
 | StdTraitMethodName::Seek(_)
                | StdTraitMethodName::RangeBounds(_)
                | StdTraitMethodName::Report
                | StdTraitMethodName::Wake(_)
                | StdTraitMethodName::Descriptor(_)
                | StdTraitMethodName::BuildHasher
                | StdTraitMethodName::HashOne => self.standard_trait_call(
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
                // A bound that, as the callee declares it, names none of its parameters is
                // proved where it is written, and the callee takes no record of it.
                .filter(|proof| {
                    proof
                        .declared_trait_ref
                        .as_ref()
                        .is_none_or(|declared| declared.mentions_parameters())
                })
                .filter_map(|proof| {
                    let record = self.trait_record(proof, span)?;
                    let record = self.kept_cow_record(record, proof, &call.proofs);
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
            let handed = self.callable_object_arguments(
                (&call.type_arguments, &call.proofs),
                callee.parent_generics,
                &callee.function.generics,
            );
            values.extend(self.glue_arguments_with(
                callee.parent_generics,
                &callee.function.generics,
                &handed,
                &|parameter, argument, glue| {
                    self.callable_glue(parameter, argument, glue, Called { call, generics })
                },
            ));
        }
        values
    }
}
