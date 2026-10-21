//! `Sum`, `Product` and `Extend`: a type made of an iterator's items, or one that takes in an
//! iterable's. Each method is generic over what it takes, so a record's is handed that, its
//! record and its glue, as a method of the crate's is.

use oxc_ast::ast::{Expression as JsExpression, TSType};

use super::super::TsCodegen;
use super::super::format::StdCall;
use super::super::js::{Param as JsParam, TypeParam};
use super::super::runtime::iterator::{IteratorMethod, IteratorRecordMethod};
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::records::RecordParameter;
use super::super::runtime::{DurationMethod, RuntimeValue};
use super::super::types::size_hint_type;
use super::numeric::Numeric;
use crate::codegen::traits::Codegen;
use crate::ir::call::{Proof, StdTraitMethodName, TraitId};
use crate::ir::expression::{Expression, ExpressionKind, Literal};
use crate::ir::generics::TraitRef;
use crate::ir::std_item::iter::IterFunction;
use crate::ir::std_item::vec::VecFunction;
use crate::ir::std_item::{StdItem, StdTrait, StdType};
use crate::ir::symbol::SpanId;
use crate::ir::types::{AssociatedTypeId, StdAssociatedType, Type};

/// The type parameters of a record's method: what it takes, and what that makes an iterator of.
const TAKEN: &str = "Taken";
const MADE: &str = "Made";

/// The parameter of a record's method that takes the record of what it is generic over.
const TAKEN_RECORD: &str = "takenRecord";
/// The parameter that takes the glue of what it is generic over.
const TAKEN_GLUE: &str = "dropTaken";

impl<'a> TsCodegen<'_, 'a> {
    /// A call of the method of `Sum`, `Product` or `Extend` through the record of the impl:
    /// its operands, then the record of the iterator or the iterable it takes and that one's
    /// glue.
    pub(super) fn accumulation_call(
        &self,
        method: StdTraitMethodName,
        proofs: &[Proof],
        arguments: &[&Expression],
        span: SpanId,
    ) -> JsExpression<'a> {
        let (Some(proof), Some(taken)) = (proofs.first(), proofs.get(1)) else {
            return self.rejected(span, "rydshift: an accumulation without its proofs");
        };
        let (Some(record), Some(taken_record)) = (
            self.trait_record(proof, span),
            self.trait_record(taken, span),
        ) else {
            return self.js.undefined();
        };
        let mut values = self.operands(arguments);
        values.push(taken_record);
        values.extend(self.drop_function(&taken.trait_ref.self_ty, span));
        let member = match method {
            StdTraitMethodName::Sum => TraitMethod::Sum,
            StdTraitMethodName::Product => TraitMethod::Product,
            StdTraitMethodName::Extend => TraitMethod::Extend,
            StdTraitMethodName::From
            | StdTraitMethodName::Into
            | StdTraitMethodName::Deref
            | StdTraitMethodName::IntoIterator
            | StdTraitMethodName::FromIterator
            | StdTraitMethodName::Index
            | StdTraitMethodName::Hash
            | StdTraitMethodName::FromStr
            | StdTraitMethodName::Format(_)
            | StdTraitMethodName::View(_)
            | StdTraitMethodName::ToString
            | StdTraitMethodName::ToOwned
            | StdTraitMethodName::TypeId => {
                return self.rejected(span, "rydshift: an accumulation of another trait");
            }
        };
        self.js
            .call(self.js.member(record, member.as_str()), values)
    }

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
            self.runtime_member(RuntimeValue::Iter, IteratorMethod::FromRecord.as_str()),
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
        let iterable = RecordParameter::Iterator.as_str();
        let made = AssociatedTypeId::Std(StdAssociatedType::IntoIter);
        let taken_record = || self.js.ident(TAKEN_RECORD);
        let iterated = self.js.call(
            self.runtime_member(RuntimeValue::Iter, IteratorMethod::FromRecord.as_str()),
            [
                self.js.call(
                    self.js
                        .member(taken_record(), TraitMethod::IntoIter.as_str()),
                    [self.js.ident(iterable)],
                ),
                self.js.member(
                    taken_record(),
                    &self.associated_bound_member_name(&made, 0)?,
                ),
                self.js
                    .member(taken_record(), &self.associated_drop_member_name(&made)?),
            ],
        );
        // Generic code borrows its value mutably as a reference object whatever it is, and an
        // object borrowed mutably is the object, which the reference holds.
        let target_value = if self.reference_is_boxed(extended) {
            self.js.ident(target)
        } else {
            self.js
                .call(self.runtime(RuntimeValue::Deref), [self.js.ident(target)])
        };
        // The standard library's calls read only the types of what they are handed.
        let borrowed = Type::Reference {
            mutable: true,
            pointee: Box::new(extended.clone()),
        };
        let operand = |ty: Type| Expression {
            kind: ExpressionKind::Literal(Literal::Unit),
            ty,
            span,
        };
        let operands = [
            operand(borrowed.clone()),
            operand(Type::Std(StdType::Iterator, vec![element.clone()])),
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
                name: iterable.to_string(),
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

    /// The type of the record of `bound`, a bound by `Sum`, `Product` or `Extend`: its method,
    /// generic over what it takes.
    pub(in crate::codegen::typescript) fn accumulation_record_type(
        &self,
        bound: &TraitRef,
    ) -> TSType<'a> {
        let self_ty = &bound.self_ty;
        let argument = bound.arguments.first().unwrap_or(self_ty);
        let taken = |name: &str| JsParam {
            name: name.to_string(),
            ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
            optional: false,
        };
        let signature = if bound.trait_id == TraitId::Std(StdTrait::Extend) {
            self.js.method_signature(
                TraitMethod::Extend.as_str(),
                vec![
                    TypeParam {
                        name: TAKEN.to_string(),
                        constraint: None,
                    },
                    TypeParam {
                        name: MADE.to_string(),
                        constraint: None,
                    },
                ],
                vec![
                    JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(self.compile_type(&Type::Reference {
                            mutable: true,
                            pointee: Box::new(self_ty.clone()),
                        })),
                        optional: false,
                    },
                    taken(RecordParameter::Iterator.as_str()),
                    JsParam {
                        name: TAKEN_RECORD.to_string(),
                        ty: Some(self.iterable_dictionary(argument)),
                        optional: false,
                    },
                    self.taken_glue(),
                ],
                self.compile_type(&Type::Unit),
            )
        } else {
            let method = if bound.trait_id == TraitId::Std(StdTrait::Sum) {
                TraitMethod::Sum
            } else {
                TraitMethod::Product
            };
            self.js.method_signature(
                method.as_str(),
                vec![TypeParam {
                    name: TAKEN.to_string(),
                    constraint: None,
                }],
                vec![
                    taken(RecordParameter::Iterator.as_str()),
                    JsParam {
                        name: TAKEN_RECORD.to_string(),
                        ty: Some(self.iterator_dictionary(TAKEN, argument)),
                        optional: false,
                    },
                    self.taken_glue(),
                ],
                self.compile_type(self_ty),
            )
        };
        self.js.ty_literal(vec![signature])
    }

    /// `dropTaken?: (value: Taken) => void`.
    fn taken_glue(&self) -> JsParam<'a> {
        JsParam {
            name: TAKEN_GLUE.to_string(),
            ty: Some(self.js.ty_function(
                vec![JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                    optional: false,
                }],
                self.js.ty_void(),
            )),
            optional: true,
        }
    }

    /// The record of `Iterator` of the type `iterator` names, which yields `item`, as a bound's
    /// is: its `next`, its hint where it has one, and the glue of its items.
    fn iterator_dictionary(&self, iterator: &str, item: &Type) -> TSType<'a> {
        let taking = |output: TSType<'a>| {
            self.js.ty_function(
                vec![JsParam {
                    name: RecordParameter::Iterator.as_str().to_string(),
                    ty: Some(self.js.ty_ref(iterator, Vec::new())),
                    optional: false,
                }],
                output,
            )
        };
        let mut members = vec![
            self.js.property_signature(
                IteratorRecordMethod::Next.as_str(),
                taking(self.compile_type(&Type::Std(StdType::Option, vec![item.clone()]))),
                true,
            ),
            self.js.optional_property_signature(
                IteratorRecordMethod::SizeHint.as_str(),
                taking(self.compile_type(&size_hint_type())),
            ),
        ];
        members.extend(
            self.associated_drop_member_name(&AssociatedTypeId::Std(StdAssociatedType::Item))
                .map(|glue| {
                    self.js
                        .optional_property_signature(&glue, self.value_glue(item))
                }),
        );
        self.js.ty_literal(members)
    }

    /// The record of `IntoIterator` of the type `Taken`, which makes a `Made` that yields
    /// `item`: its `into_iter`, the record of what that makes, and the glue of both.
    fn iterable_dictionary(&self, item: &Type) -> TSType<'a> {
        let made = AssociatedTypeId::Std(StdAssociatedType::IntoIter);
        let mut members = vec![self.js.property_signature(
            TraitMethod::IntoIter.as_str(),
            self.js.ty_function(
                vec![JsParam {
                    name: RecordParameter::Value.as_str().to_string(),
                    ty: Some(self.js.ty_ref(TAKEN, Vec::new())),
                    optional: false,
                }],
                self.js.ty_ref(MADE, Vec::new()),
            ),
            true,
        )];
        members.extend(self.associated_bound_member_name(&made, 0).map(|member| {
            self.js
                .property_signature(&member, self.iterator_dictionary(MADE, item), true)
        }));
        members.extend(self.associated_drop_member_name(&made).map(|glue| {
            self.js.optional_property_signature(
                &glue,
                self.js.ty_function(
                    vec![JsParam {
                        name: RecordParameter::Value.as_str().to_string(),
                        ty: Some(self.js.ty_ref(MADE, Vec::new())),
                        optional: false,
                    }],
                    self.js.ty_void(),
                ),
            )
        }));
        self.js.ty_literal(members)
    }

    /// `(value: T) => void` for `ty`.
    fn value_glue(&self, ty: &Type) -> TSType<'a> {
        self.js.ty_function(
            vec![JsParam {
                name: RecordParameter::Value.as_str().to_string(),
                ty: Some(self.compile_type(ty)),
                optional: false,
            }],
            self.js.ty_void(),
        )
    }
}
