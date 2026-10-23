//! The records of the standard library's impls of `Sum`, `Product`, `Extend` and
//! `FromIterator`: each steps what it is handed through that one's record.

use oxc_ast::ast::Expression as JsExpression;

use super::super::super::TsCodegen;
use super::super::super::format::StdCall;
use super::super::super::js::Param as JsParam;
use super::super::super::runtime::iterator::IteratorMethod;
use super::super::super::runtime::ordering::TraitMethod;
use super::super::super::runtime::records::RecordParameter;
use super::super::super::runtime::{DurationMethod, RuntimeValue};
use super::super::numeric::Numeric;
use super::super::std_traits::from_iterator_item;
use super::{MADE, TAKEN, TAKEN_GLUE, TAKEN_RECORD};
use crate::codegen::traits::Codegen;
use crate::ir::call::{Proof, TraitId};
use crate::ir::expression::{Expression, ExpressionKind, Literal};
use crate::ir::std_item::iter::IterFunction;
use crate::ir::std_item::vec::VecFunction;
use crate::ir::std_item::{StdItem, StdTrait, StdType};
use crate::ir::symbol::SpanId;
use crate::ir::types::{AssociatedTypeId, StdAssociatedType, Type};

impl<'a> TsCodegen<'_, 'a> {
    /// The record of a standard impl of `Sum` or `Product`, of a number, an option or a result
    /// of one, or a duration: the runtime's, over the iterator it is handed.
    pub(in crate::codegen::typescript) fn accumulated_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let (function, method) = if bound.trait_ref.trait_id == TraitId::Std(StdTrait::Sum) {
            (IterFunction::Sum, TraitMethod::Sum)
        } else {
            (IterFunction::Product, TraitMethod::Product)
        };
        let item = bound.trait_ref.arguments.first()?;
        let stepped = self.js.call(
            self.runtime_member(
                RuntimeValue::Iter,
                IteratorMethod::from_record(self.krate.program.pointer_sized).as_str(),
            ),
            [
                self.js.ident(RecordParameter::Iterator.as_str()),
                self.js.ident(TAKEN_RECORD),
                self.js.ident(TAKEN_GLUE),
            ],
        );
        let accumulated = match self.numeric_consumer(function, &bound.trait_ref.self_ty, span)? {
            Numeric::Operations(method, numeric) => self.js.call(
                self.runtime_member(RuntimeValue::Iter, method.as_str()),
                [stepped, numeric],
            ),
            Numeric::Durations => self.js.call(
                self.runtime_member(RuntimeValue::Duration, DurationMethod::Sum.as_str()),
                [stepped],
            ),
        };
        let params = vec![
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            JsParam {
                name: TAKEN_RECORD.to_string(),
                ty: Some(self.iterator_dictionary(TAKEN, item)),
                optional: false,
            },
            self.taken_glue(),
        ];
        Some(self.js.object([(
            method.as_str().to_string(),
            self.js.typed_arrow_expr(
                &[TAKEN.to_string()],
                params,
                Some(self.compile_type(&bound.trait_ref.self_ty)),
                accumulated,
            ),
        )]))
    }

    /// The record of a standard impl of `Extend`: the iterable made an iterator through its
    /// record, and handed to the collection's `extend` as a call of it would be.
    pub(in crate::codegen::typescript) fn extension_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let extended = &bound.trait_ref.self_ty;
        let element = bound.trait_ref.arguments.first()?;
        let target = RecordParameter::Value.as_str();
        let iterated = self.stepped_iterable()?;
        // Generic code borrows its value mutably as a reference object whatever it is, and an
        // object borrowed mutably is the object, which the reference holds.
        let target_value = if self.reference_is_boxed(extended) {
            self.js.ident(target)
        } else {
            self.js
                .call(self.runtime(RuntimeValue::Deref), [self.js.ident(target)])
        };
        let borrowed = Type::Reference {
            mutable: true,
            pointee: Box::new(extended.clone()),
        };
        let operands = [
            type_operand(borrowed.clone(), span),
            type_operand(Type::Std(StdType::Iterator, vec![element.clone()]), span),
        ];
        let body = self.collect(|| {
            let extending = self.std_call_with(
                StdCall {
                    item: StdItem::Vec(VecFunction::Extend),
                    impls: &[],
                    layouts: None,
                },
                &[&operands[0], &operands[1]],
                &Type::Unit,
                span,
                vec![target_value, iterated],
            );
            self.push(self.js.expr_stmt(extending));
        });
        let params = vec![
            JsParam {
                name: target.to_string(),
                ty: Some(self.compile_type(&borrowed)),
                optional: false,
            },
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            JsParam {
                name: TAKEN_RECORD.to_string(),
                ty: Some(self.iterable_dictionary(element)),
                optional: false,
            },
            self.taken_glue(),
        ];
        Some(self.js.object([(
            TraitMethod::Extend.as_str().to_string(),
            self.js.generic_arrow(
                &[TAKEN.to_string(), MADE.to_string()],
                params,
                self.compile_type(&Type::Unit),
                body,
            ),
        )]))
    }

    /// The record of a standard impl of `FromIterator`: the iterable made an iterator through
    /// its record, and gathered as `collect` gathers one, with what the impl's proof carries
    /// to build the collection.
    pub(in crate::codegen::typescript) fn collection_record(
        &self,
        bound: &Proof,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let collected = &bound.trait_ref.self_ty;
        let element = bound.trait_ref.arguments.first()?;
        let Some(item) = from_iterator_item(collected) else {
            self.error(
                span,
                "rydshift: this impl of a standard trait is not generated",
            );
            return None;
        };
        let iterator = type_operand(Type::Std(StdType::Iterator, vec![element.clone()]), span);
        let iterated = self.stepped_iterable()?;
        let body = self.collect(|| {
            let gathered = self.std_call_with(
                StdCall {
                    item,
                    impls: &bound.nested,
                    layouts: bound.layouts,
                },
                &[&iterator],
                collected,
                span,
                vec![iterated],
            );
            self.push(self.js.ret(Some(gathered)));
        });
        let params = vec![
            JsParam {
                name: RecordParameter::Iterator.as_str().to_string(),
                ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                optional: false,
            },
            JsParam {
                name: TAKEN_RECORD.to_string(),
                ty: Some(self.iterable_dictionary(element)),
                optional: false,
            },
            self.taken_glue(),
        ];
        Some(self.js.object([(
            TraitMethod::FromIter.as_str().to_string(),
            self.js.generic_arrow(
                &[TAKEN.to_string(), MADE.to_string()],
                params,
                self.compile_type(collected),
                body,
            ),
        )]))
    }

    /// The iterable a record's method takes, made an iterator through the record it is handed
    /// with it, which steps it as a runtime iterator.
    fn stepped_iterable(&self) -> Option<JsExpression<'a>> {
        let made = AssociatedTypeId::Std(StdAssociatedType::IntoIter);
        let taken_record = || self.js.ident(TAKEN_RECORD);
        Some(
            self.js.call(
                self.runtime_member(
                    RuntimeValue::Iter,
                    IteratorMethod::from_record(self.krate.program.pointer_sized).as_str(),
                ),
                [
                    self.js.call(
                        self.js
                            .member(taken_record(), TraitMethod::IntoIter.as_str()),
                        [self.js.ident(RecordParameter::Iterator.as_str())],
                    ),
                    self.js.member(
                        taken_record(),
                        &self.associated_bound_member_name(&made, 0)?,
                    ),
                    self.js
                        .member(taken_record(), &self.associated_drop_member_name(&made)?),
                ],
            ),
        )
    }
}

/// An operand that stands for its type alone: the standard library's calls read only the types
/// of what they are handed.
fn type_operand(ty: Type, span: SpanId) -> Expression {
    Expression {
        kind: ExpressionKind::Literal(Literal::Unit),
        ty,
        span,
    }
}
