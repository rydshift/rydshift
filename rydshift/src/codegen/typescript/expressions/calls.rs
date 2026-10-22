//! Resolved calls.

use oxc_ast::ast::{Expression as JsExpression, TSType};
use oxc_span::SPAN;

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::js::Param as JsParam;
use super::super::names::Positional;
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynField;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::vec::VecMethod;
use super::construction::mutable_slice_source;
use crate::codegen::traits::Codegen;
use crate::codegen::typescript::calls::records::members::runtime_dictionary;
use crate::ir::call::{
    Call, CallItem, ConstArgument, Proof, ProofSource, StdTraitMethodName, TraitId, TraitMethodId,
};
use crate::ir::expression::Expression;
use crate::ir::generics::GenericParamKind;
use crate::ir::std_item::{StdTrait, StdType};
use crate::ir::symbol::{SpanId, SymbolId};
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn call_expression(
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
                    .enumerate()
                    .map(|(index, value)| {
                        let Some(declared) = callee
                            .as_ref()
                            .and_then(|callee| callee.function.parameter_type(index))
                        else {
                            return value;
                        };
                        let Some(argument) = arguments.get(index) else {
                            return value;
                        };
                        if matches!(
                            declared.as_ref(),
                            Type::Reference { mutable: true, pointee }
                                if matches!(pointee.peel_references(), Type::Slice(_))
                        ) && (matches!(
                            argument.ty.peel_references(),
                            Type::Std(StdType::Vec, _) | Type::Array { .. }
                        ) || mutable_slice_source(argument))
                        {
                            let name = self.spill("slice", value, &argument.ty);
                            let length = self.js.call(
                                self.runtime_member(RuntimeValue::Vec, VecMethod::Len.as_str()),
                                [self.js.ident(&name)],
                            );
                            self.js.call(
                                self.runtime_member(
                                    RuntimeValue::Vec,
                                    VecMethod::SliceMut.as_str(),
                                ),
                                [self.js.ident(&name), self.js.number(0.0), length],
                            )
                        } else {
                            value
                        }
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
                        | Type::Adt(_, _)
                        | Type::Std(_, _)
                        | Type::Parameter(_)
                        | Type::Projection { .. } => None,
                    });
                match adapted {
                    Some(adapter) => self.js.call(self.runtime(adapter), [called]),
                    None => called,
                }
            }
            CallItem::Host(host) => self.host_call(host, &call.proofs, &arguments, output, span),
            CallItem::Std(item) => {
                let called = self.std_call(
                    StdCall {
                        item: *item,
                        impls: &call.proofs,
                        layouts: call.layouts,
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
                    return self.call_vtable_method(*method, supertraits, &arguments, span);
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
                    &call.const_arguments,
                    call.proofs.get(1..).unwrap_or_default(),
                    &call.type_arguments,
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
                            StdTraitMethodName::From,
                            std::slice::from_ref(from),
                            call.layouts,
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
                | StdTraitMethodName::Source => self.standard_trait_call(
                    method.method,
                    &call.proofs,
                    call.layouts,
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
        values.extend(self.site_layouts(call.layouts, span));
        if let Some(callee) = self.index.function(symbol) {
            values.extend(self.glue_arguments(
                callee.parent_generics,
                &callee.function.generics,
                &call.type_arguments,
                span,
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
        if handed.is_empty() {
            return self.symbol(*symbol, span);
        }
        let Type::Function { params, output, .. } = ty else {
            return self.rejected(span, "rydshift: function value without a function type");
        };
        let parameters: Vec<_> = params
            .iter()
            .enumerate()
            .map(|(index, ty)| JsParam {
                name: Positional::Argument.name(index),
                ty: Some(self.compile_type(ty)),
                optional: false,
            })
            .collect();
        let values: Vec<_> = parameters
            .iter()
            .map(|parameter| self.js.ident(&parameter.name))
            .chain(handed)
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

    /// What a trait method is handed after its operands for the generics it declares itself:
    /// its const arguments, the record of each of its bounds, and the glue of its type
    /// arguments, which follow the trait's in `type_arguments`.
    pub(in crate::codegen::typescript) fn method_generic_arguments(
        &self,
        trait_id: TraitId,
        method: SymbolId,
        const_arguments: &[ConstArgument],
        own_proofs: &[Proof],
        type_arguments: &[Type],
        span: SpanId,
    ) -> Vec<JsExpression<'a>> {
        let mut values: Vec<JsExpression<'a>> = const_arguments
            .iter()
            .map(|argument| self.const_argument(argument, span))
            .collect();
        values.extend(
            own_proofs
                .iter()
                .filter(|proof| runtime_dictionary(proof.trait_ref.trait_id))
                .filter_map(|proof| self.trait_record(proof, span)),
        );
        let declared = self.index.user_trait(trait_id).and_then(|declaration| {
            declaration
                .methods
                .iter()
                .find(|declared| declared.symbol == method)
                .map(|declared| (declaration, declared))
        });
        if let Some((declaration, declared)) = declared {
            values.extend(self.own_glue_arguments(
                &declaration.generics,
                &declared.generics,
                type_arguments,
                span,
            ));
        }
        values
    }

    fn call_vtable_method(
        &self,
        method: SymbolId,
        supertraits: &[TraitId],
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let mut values = self.operands(arguments).into_iter();
        let Some(receiver) = values.next() else {
            return self.rejected(span, "rydshift: virtual call without a receiver");
        };
        let Some(receiver_ir) = arguments.first() else {
            return self.rejected(span, "rydshift: virtual call without a receiver");
        };
        let object = self.spill("dyn", receiver, &receiver_ir.ty);
        let mut call_arguments = vec![
            self.js
                .member(self.js.ident(&object), DynField::Data.as_str()),
        ];
        call_arguments.extend(values);
        let mut holder = self
            .js
            .member(self.js.ident(&object), DynField::Vtable.as_str());
        if let Some(supertrait) = supertraits.last() {
            let Some(member) = self.vtable_member(*supertrait, span) else {
                return self.js.undefined();
            };
            holder = self.js.member(holder, &member);
        }
        let Some(symbol) = self.krate.symbols.get(method) else {
            return self.rejected(span, "rydshift: trait method without its name");
        };
        self.js.call(
            self.js.member(holder, &value_case(&symbol.name)),
            call_arguments,
        )
    }

    pub(in crate::codegen::typescript) fn const_argument(
        &self,
        argument: &ConstArgument,
        span: SpanId,
    ) -> JsExpression<'a> {
        match argument {
            ConstArgument::Parameter(parameter) => self.js.ident(&self.const_parameter(parameter)),
            ConstArgument::Value { value, ty } => self.literal(value, ty, span),
            ConstArgument::Built(built) => self.compile_expr(built),
        }
    }
}

fn function_has_projection(function: &crate::ir::item::Function) -> bool {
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
        Type::Tuple(types) | Type::Adt(_, types) | Type::Std(_, types) => {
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
