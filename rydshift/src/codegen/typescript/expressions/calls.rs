//! Resolved calls.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::DynField;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::vec::VecMethod;
use super::construction::mutable_slice_source;
use crate::codegen::traits::Codegen;
use crate::ir::call::{
    Call, CallItem, ConstArgument, ProofSource, StdTraitMethodName, TraitId, TraitMethodId,
};
use crate::ir::expression::{Expression, Literal};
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
                let declaration = self.index.function(*symbol).map(|declaration| {
                    let function = declaration.function;
                    let type_params = declaration
                        .parent_generics
                        .into_iter()
                        .flat_map(|generics| &generics.params)
                        .chain(&function.generics.params)
                        .filter(|param| matches!(param.kind, GenericParamKind::Type))
                        .count();
                    (
                        function.params.as_slice(),
                        type_params,
                        function_has_projection(function)
                            || !self
                                .bound_projections(declaration.parent_generics, &function.generics)
                                .is_empty(),
                    )
                });
                let params = declaration.map(|declaration| declaration.0);
                let mut values: Vec<_> = self
                    .operands(&arguments)
                    .into_iter()
                    .enumerate()
                    .map(|(index, value)| {
                        let Some(param) = params.and_then(|params| params.get(index)) else {
                            return value;
                        };
                        let Some(argument) = arguments.get(index) else {
                            return value;
                        };
                        if matches!(
                            &param.ty,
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
                values.extend(
                    call.const_arguments
                        .iter()
                        .map(|argument| self.const_argument(argument, span)),
                );
                values.extend(
                    call.proofs
                        .iter()
                        .filter(|proof| runtime_dictionary(proof.trait_ref.trait_id))
                        .filter_map(|proof| self.trait_record(proof, span)),
                );
                if let Some(callee) = self.index.function(*symbol) {
                    values.extend(self.glue_arguments(
                        callee.parent_generics,
                        &callee.function.generics,
                        &call.type_arguments,
                        span,
                    ));
                }
                let type_arguments = if declaration.is_some_and(|declaration| declaration.2) {
                    Vec::new()
                } else {
                    call.type_arguments
                        .iter()
                        .take(
                            declaration
                                .map_or(call.type_arguments.len(), |declaration| declaration.1),
                        )
                        .map(|argument| self.compile_type(argument))
                        .collect()
                };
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
            CallItem::Std(item) => self.std_call(*item, &call.proofs, &arguments, output, span),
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
                // For the generics the method declares itself: its const arguments, the
                // record of each of its bounds, and the glue of its type arguments.
                values.extend(
                    call.const_arguments
                        .iter()
                        .map(|argument| self.const_argument(argument, span)),
                );
                values.extend(
                    call.proofs
                        .iter()
                        .skip(1)
                        .filter(|proof| runtime_dictionary(proof.trait_ref.trait_id))
                        .filter_map(|proof| self.trait_record(proof, span)),
                );
                let declared = self.index.user_trait(*trait_id).and_then(|declaration| {
                    declaration
                        .methods
                        .iter()
                        .find(|declared| declared.symbol == *method)
                        .map(|declared| (declaration, declared))
                });
                if let Some((declaration, declared)) = declared {
                    values.extend(self.own_glue_arguments(
                        &declaration.generics,
                        &declared.generics,
                        &call.type_arguments,
                        span,
                    ));
                }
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
                | StdTraitMethodName::IntoIterator
                | StdTraitMethodName::FromIterator
                | StdTraitMethodName::Index
                | StdTraitMethodName::Hash
                | StdTraitMethodName::Format(_) => {
                    self.standard_trait_call(method.method, &call.proofs, &arguments, output, span)
                }
            },
        }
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
            ConstArgument::Bool(value) => self.js.bool(*value),
            ConstArgument::Char(value) => self.js.string(&value.to_string()),
            ConstArgument::Integer { value, ty } => self.literal(
                &Literal::Int {
                    magnitude: *value,
                    negative: false,
                },
                ty,
                span,
            ),
        }
    }
}

fn function_has_projection(function: &crate::ir::item::Function) -> bool {
    function
        .params
        .iter()
        .any(|param| has_projection(&param.ty))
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

fn runtime_dictionary(trait_id: TraitId) -> bool {
    match trait_id {
        TraitId::User(_) => true,
        TraitId::Std(
            StdTrait::Copy
            | StdTrait::From
            | StdTrait::FromStr
            | StdTrait::Iterator
            | StdTrait::Clone
            | StdTrait::PartialEq
            | StdTrait::PartialOrd
            | StdTrait::Ord
            | StdTrait::Hash
            | StdTrait::Default
            | StdTrait::Binary(_)
            | StdTrait::Assign(_)
            | StdTrait::Unary(_)
            | StdTrait::Index
            | StdTrait::Future
            | StdTrait::Fmt(_),
        ) => true,
        TraitId::Std(
            StdTrait::Eq
            | StdTrait::Hasher
            | StdTrait::StructuralPartialEq
            | StdTrait::TrivialClone
            | StdTrait::Sized
            | StdTrait::MetaSized
            | StdTrait::Deref
            | StdTrait::DerefMut
            | StdTrait::IndexMut
            | StdTrait::Into
            | StdTrait::TryFrom
            | StdTrait::TryInto
            | StdTrait::IntoIterator
            | StdTrait::FromIterator
            | StdTrait::Drop
            | StdTrait::Fn
            | StdTrait::FnMut
            | StdTrait::FnOnce
            | StdTrait::Error
            | StdTrait::Destruct,
        ) => false,
    }
}
