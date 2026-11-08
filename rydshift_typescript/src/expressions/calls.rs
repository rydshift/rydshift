//! Resolved calls.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use oxc_span::SPAN;
use rydshift_ir::call::{
    Call, CallItem, ConstArgument, ProofSource, StdTraitMethodName, TraitId, TraitMethodId,
};
use rydshift_ir::crossing::StdCallee;
use rydshift_ir::expression::Expression;
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::host::HostCall;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::std_item::{StdItem, StdTrait};
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::js::Param as JsParam;
use super::super::names::Positional;
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::ordering::TraitMethod;
use super::trait_calls::OwnArguments;
use crate::calls::records::members::runtime_dictionary;
use crate::calls::std_traits::StdTraitCall;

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
        self.dispatched_call(call, arguments, output, span)
    }

    fn dispatched_call(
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
                let mut values: Vec<_> = self
                    .operands(&arguments)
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
                values.extend(self.generic_arguments(call, *symbol, span));
                let type_arguments = self.explicit_type_arguments(call, *symbol);
                let called = self
                    .js
                    .call_typed(self.symbol(*symbol, span), type_arguments, values);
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
                            Some(if self.reference_is_boxed(pointee) {
                                RuntimeValue::AsRef
                            } else {
                                RuntimeValue::Deref
                            })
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
                if call.proofs.iter().any(|proof| {
                    proof.trait_ref.trait_id == TraitId::Std(StdTrait::Hasher)
                        && proof.trait_ref.self_ty == *output
                }) {
                    self.js.call_typed(
                        self.runtime_member(
                            RuntimeValue::Hasher,
                            crate::runtime::records::HasherForwarding::Original.as_str(),
                        ),
                        vec![self.compile_type(output)],
                        [called],
                    )
                } else {
                    called
                }
            }
            CallItem::Host(host) => match host.as_ref() {
                HostCall::Web(web) => self.host_call(web, &call.proofs, &arguments, output, span),
                HostCall::Swift(_) => self.rejected(span, "rydshift: a binding of Apple's platforms came to the TypeScript back end, which does not reach them"),
            },
            CallItem::Std(item) => {
                let called = self.std_call(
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
                );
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
                        call.caller,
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
                        return self.js.call(
                            self.js.member(record, TraitMethod::Into.as_str()),
                            self.operands(&arguments),
                        );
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
                    self.js.call(
                        self.js.member(record, TraitMethod::From.as_str()),
                        self.operands(&arguments),
                    )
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
                | StdTraitMethodName::TypeId
                | StdTraitMethodName::Source
                | StdTraitMethodName::Hasher(_)
                | StdTraitMethodName::Write(_)
                | StdTraitMethodName::IoWrite(_)
                | StdTraitMethodName::RangeBounds(_) => self.standard_trait_call(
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
    fn generic_arguments(
        &self,
        call: &Call,
        symbol: SymbolId,
        span: SpanId,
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
                .filter_map(|proof| self.trait_record(proof, span)),
        );
        // A direct call of a trait impl carries the impl record's layouts first. The function is
        // handed only its own; the record's member handles the trait method's requirements.
        let record = self
            .index
            .implementation_of(symbol)
            .map_or(0, |implementation| {
                self.needed_layouts(implementation.symbol).len()
            });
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
        if let Some(callee) = callee {
            values.extend(self.glue_arguments(
                callee.parent_generics,
                &callee.function.generics,
                &call.type_arguments,
            ));
        }
        values
    }

    /// The type arguments a call of a function of the crate writes out. One whose signature
    /// names an associated type leaves them all to be inferred.
    fn explicit_type_arguments(&self, call: &Call, symbol: SymbolId) -> Vec<TSType<'a>> {
        let Some(declaration) = self.index.function(symbol) else {
            return call
                .type_arguments
                .iter()
                .map(|argument| self.compile_type(argument))
                .collect();
        };
        let function = declaration.function;
        if function_has_projection(function)
            || !self
                .bound_projections(declaration.parent_generics, &function.generics)
                .is_empty()
        {
            return Vec::new();
        }
        let type_params = declaration
            .parent_generics
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&function.generics.params)
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .count();
        call.type_arguments
            .iter()
            .take(type_params)
            .map(|argument| self.compile_type(argument))
            .collect()
    }

    /// A generic function of the crate as a value. One that is handed nothing for its generics
    /// is the function itself; any other is a function that hands them over.
    pub(super) fn function_value(&self, call: &Call, ty: &Type, span: SpanId) -> JsExpression<'a> {
        let CallItem::Function(symbol) = &call.item else {
            return self.rejected(span, "rydshift: a function value that is not a function");
        };
        let handed = self.generic_arguments(call, *symbol, span);
        if handed.is_empty() && call.caller != Some(CallerLocation::Handed) {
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
            .chain(
                (call.caller == Some(CallerLocation::Handed))
                    .then(|| self.js.ident(&crate::locations::caller_parameter())),
            )
            .collect();
        let called = self.js.call_typed(
            self.symbol(*symbol, span),
            self.explicit_type_arguments(call, *symbol),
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

fn function_has_projection(function: &rydshift_ir::item::Function) -> bool {
    function
        .parameter_types()
        .iter()
        .any(|ty| has_projection(ty))
        || has_projection(&function.output)
}

fn has_projection(ty: &Type) -> bool {
    match ty {
        Type::Projection { .. } => true,
        Type::Reference { pointee, .. } | Type::Slice(pointee) => has_projection(pointee),
        Type::Tuple(types) | Type::Adt(_, types, _) | Type::Std(_, types) => {
            types.iter().any(has_projection)
        }
        Type::Array { element, .. } => has_projection(element),
        Type::Function { params, output, .. } => {
            params.iter().any(has_projection) || has_projection(output)
        }
        Type::Unit
        | Type::Never
        | Type::Bool
        | Type::Char
        | Type::Str
        | Type::Int(_)
        | Type::Float(_)
        | Type::TraitObject(_)
        | Type::Host(_)
        | Type::Parameter(_) => false,
    }
}

