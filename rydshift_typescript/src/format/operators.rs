//! Calls of the operator traits' methods: an index, an operator and a compound assignment.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::Expression;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::c_str::CStrType;
use rydshift_ir::std_item::ops::OpsFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::runtime::RuntimeValue;
use super::super::runtime::methods::StrMethod;
use super::super::runtime::trait_records::TraitMethod;
use super::super::runtime::vec::VecMethod;
use super::StdCall;
use crate::calls::records::slice_index::slice_index_proof;
use crate::expressions::construction::binary::OperatorDispatch;
use rydshift_ir::std_item::slice::generic_index;

impl<'a> TsCodegen<'_, 'a> {
    /// A call of an operator trait's method on the operands `values`.
    pub(super) fn ops_call(
        &self,
        function: OpsFunction,
        call: StdCall<'_>,
        arguments: &[&Expression],
        output: &Type,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let StdCall {
            impls,
            caller,
            site,
            ..
        } = call;
        let js = &self.js;
        match function {
            // An index of a type generic code is handed reaches what its `SliceIndex` does.
            OpsFunction::Index | OpsFunction::IndexMut
                if arguments
                    .get(1)
                    .is_some_and(|index| generic_index(&index.ty))
                    && let Some(indexing) = slice_index_proof(impls) =>
            {
                let mutable = function == OpsFunction::IndexMut;
                let mut operands: Vec<JsExpression<'a>> = values
                    .zip(arguments)
                    .enumerate()
                    .map(|(position, (value, argument))| {
                        if position == 0 {
                            self.slice_index_container(
                                value,
                                argument.ty.peel_references(),
                                mutable,
                            )
                        } else {
                            value
                        }
                    })
                    .collect();
                operands.extend(self.handed_caller(caller.or(site), span));
                let member = if mutable {
                    TraitMethod::IndexMut
                } else {
                    TraitMethod::Index
                };
                self.slice_index_call(member, indexing, operands, span)
            }
            // A `CStr` indexed from a position is the C string from there, which panics where it
            // is indexed, as `Index::index` tracks its caller.
            OpsFunction::Index
                if arguments.first().is_some_and(|base| {
                    matches!(
                        base.ty.peel_references(),
                        Type::Std(StdType::CStr(CStrType::CStr), _)
                    )
                }) =>
            {
                let mut operands: Vec<JsExpression<'a>> = values.collect();
                operands.extend(self.handed_caller(caller.or(site), span));
                self.js.call(
                    self.runtime_member(RuntimeValue::CStr, "indexFrom"),
                    operands,
                )
            }
            OpsFunction::Index => {
                let method = match arguments.get(1).map(|index| index.ty.peel_references()) {
                    // An unchecked index panics nowhere, and takes no location.
                    Some(Type::Int(IntType::Usize)) if self.unchecked() => {
                        self.caller_consumed.set(true);
                        VecMethod::IndexUnchecked
                    }
                    Some(Type::Int(IntType::Usize)) => VecMethod::Index,
                    // A range of a slice whose address the crate reads is a view, at the address
                    // of its elements.
                    Some(_) if matches!(output, Type::Reference { pointee, .. } if self.addressed.own().holds(pointee)) => {
                        VecMethod::IndexMutRange
                    }
                    Some(_) => VecMethod::IndexRange,
                    None => return self.rejected(span, "rydshift: indexing without an index type"),
                };
                let mut operands = self.indexed_operands(values, arguments);
                self.array_ranged(&mut operands, arguments, output);
                if method != VecMethod::IndexUnchecked {
                    operands.extend(self.handed_caller(caller.or(site), span));
                }
                self.js.call(
                    self.runtime_member(RuntimeValue::Vec, method.as_str()),
                    operands,
                )
            }
            OpsFunction::IndexMut => {
                match arguments
                    .first()
                    .and_then(|receiver| self.index_function(&receiver.ty, output))
                {
                    Some(function) => {
                        let mut operands = self.indexed_operands(values, arguments);
                        self.array_ranged(&mut operands, arguments, output);
                        // An unchecked index panics nowhere, and takes no location.
                        if self.unchecked() {
                            self.caller_consumed.set(true);
                        } else {
                            operands.extend(self.handed_caller(caller.or(site), span));
                        }
                        self.js.call(function, operands)
                    }
                    None => self.rejected(
                        span,
                        "rydshift: this impl of a standard trait is not generated",
                    ),
                }
            }
            OpsFunction::Assign(op) => {
                self.compound_assign_call(op, impls, arguments, values, span)
            }
            OpsFunction::Unary(op) => match (values.next(), arguments.first()) {
                (Some(value), Some(operand)) => {
                    let operand_ty = operand.ty.peel_references();
                    // A number or a bool is computed in place; any other type has a record.
                    if matches!(operand_ty, Type::Int(_) | Type::Float(_) | Type::Bool) {
                        return self.unary(op, value, operand_ty, caller, span);
                    }
                    let Some(record) = impls
                        .first()
                        .and_then(|proof| self.trait_record(proof, span))
                    else {
                        return self.rejected(span, "rydshift: operator call without its record");
                    };
                    let location = impls
                        .first()
                        .filter(|_| !wraps(operand_ty))
                        .and_then(|proof| self.record_caller(proof, caller, site));
                    js.call(
                        js.member(record, TraitMethod::of_unary(op).as_str()),
                        std::iter::once(value).chain(self.handed_caller(location, span)),
                    )
                }
                (None, _) | (_, None) => {
                    self.rejected(span, "rydshift: operator call without its operand")
                }
            },
            OpsFunction::DerefMut => match values.next() {
                Some(value) => self.deref_mut(arguments.first().copied(), value, output),
                None => self.rejected(span, "rydshift: mutable dereference without a value"),
            },
            // A string held as an object is borrowed as its text.
            OpsFunction::AsRef => match (values.next(), arguments.first()) {
                (Some(value), Some(receiver)) if matches!(output.peel_references(), Type::Str) => {
                    self.text_of(value, &receiver.ty)
                }
                (Some(value), _) => value,
                (None, _) => self.rejected(span, "rydshift: as_ref without a value"),
            },
            OpsFunction::Binary(op) => {
                let (Some(left), Some(right), Some(operand)) =
                    (values.next(), values.next(), arguments.first())
                else {
                    return self.rejected(span, "rydshift: arithmetic call without two operands");
                };
                let operand_ty = operand.ty.peel_references();
                // A number or a bool is computed in place; any other type has a record.
                if matches!(operand_ty, Type::Int(_) | Type::Float(_) | Type::Bool) {
                    return self.binary(
                        op,
                        left,
                        right,
                        operand_ty,
                        OperatorDispatch {
                            proof: None,
                            caller,
                            rhs_ty: arguments.get(1).map(|argument| &argument.ty),
                        },
                        span,
                    );
                }
                // `String + &str` is the text with the other appended.
                if op == BinaryOp::Add && matches!(operand_ty, Type::Std(StdType::String, _)) {
                    let right = match arguments.get(1) {
                        Some(text) => self.text_of(right, &text.ty),
                        None => right,
                    };
                    return js.call(
                        self.runtime_member(self.string_namespace(), StrMethod::PushStr.as_str()),
                        [left, right],
                    );
                }
                let Some(record) = impls
                    .first()
                    .and_then(|proof| self.trait_record(proof, span))
                else {
                    return self.rejected(span, "rydshift: operator call without its record");
                };
                let Some(method) = TraitMethod::of_binary(op) else {
                    return self.rejected(span, "rydshift: this is not an operator trait");
                };
                // A wrapper's operators panic only inside the library, at a site of its own.
                let location = impls
                    .first()
                    .filter(|_| !wraps(operand_ty))
                    .and_then(|proof| self.record_caller(proof, caller, site));
                js.call(
                    js.member(record, method.as_str()),
                    [left, right]
                        .into_iter()
                        .chain(self.handed_caller(location, span)),
                )
            }
        }
    }
}

/// Whether `ty` is a `Wrapping` or a `Saturating`, whose operators take no location.
fn wraps(ty: &Type) -> bool {
    matches!(ty, Type::Std(StdType::Wrapping | StdType::Saturating, _))
}
