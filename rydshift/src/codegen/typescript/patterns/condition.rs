//! Pattern tests and bindings against Rust places.

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression, LogicalOperator};

use super::super::TsCodegen;
use super::super::place::{PatternIndex, PatternPlace};
use super::super::runtime::RuntimeValue;
use super::super::runtime::format_spec::AlignmentName;
use super::super::runtime::javascript::{AdtField, ArrayMember, ResultField};
use super::super::runtime::ordering::OrderingMember;
use super::super::runtime::records::AssertKind;
use super::super::runtime::vec::VecMethod;
use crate::codegen::traits::Codegen;
use crate::ir::adt::AdtKind;
use crate::ir::constructor::StdConstructor;
use crate::ir::expression::Expression;
use crate::ir::pattern::{BindingRead, Pattern, SliceKind, SliceRest, SliceRestView};
use crate::ir::symbol::{LocalId, SymbolId};
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn pattern_condition(
        &self,
        pattern: &Pattern,
        value: JsExpression<'a>,
    ) -> JsExpression<'a> {
        let name = self.temp("patternValue");
        self.push(self.js.let_decl(&name, None, Some(value), true));
        self.pattern_place_condition(pattern, &PatternPlace::Local(name))
    }

    pub(crate) fn pattern_expression_condition(
        &self,
        pattern: &Pattern,
        expression: &Expression,
    ) -> JsExpression<'a> {
        let place = PatternPlace::of_expression(self, expression);
        self.pattern_place_condition(pattern, &place)
    }

    pub(super) fn pattern_place_condition(
        &self,
        pattern: &Pattern,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match pattern {
            Pattern::Wildcard => js.bool(true),
            Pattern::Binding { local, read } => self.bind_pattern_place(*local, read, place),
            Pattern::BindingAt {
                local,
                read,
                pattern,
            } => self.conjunction([
                self.bind_pattern_place(*local, read, place),
                self.pattern_place_condition(pattern, place),
            ]),
            Pattern::Deref {
                pattern,
                mutability,
                pointee,
            } => {
                let inner = place.clone().dereference(*mutability, pointee, self.index);
                self.pattern_place_condition(pattern, &inner)
            }
            Pattern::Literal { value, ty, span } => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                self.literal(value, ty, *span),
            ),
            Pattern::Range {
                low,
                high,
                inclusive,
                ty,
                span,
            } => {
                let mut conditions = Vec::new();
                if let Some(low) = low {
                    let low = self.literal(low, ty, *span);
                    conditions.push(js.binary(
                        self.comparable_pattern_value(low, ty),
                        BinaryOperator::LessEqualThan,
                        self.comparable_pattern_value(place.read(self), ty),
                    ));
                }
                if let Some(high) = high {
                    let high = self.literal(high, ty, *span);
                    conditions.push(js.binary(
                        self.comparable_pattern_value(place.read(self), ty),
                        if *inclusive {
                            BinaryOperator::LessEqualThan
                        } else {
                            BinaryOperator::LessThan
                        },
                        self.comparable_pattern_value(high, ty),
                    ));
                }
                self.conjunction(conditions)
            }
            Pattern::Or {
                id,
                alternatives: patterns,
            } => {
                // Where an alternative moves a part the others do not, which one matched is
                // kept, for the code it guards to say which parts moved.
                let matched = self.matched_alternative(*id);
                patterns
                    .iter()
                    .enumerate()
                    .fold(js.bool(false), |left, (index, pattern)| {
                        let condition = self.pattern_place_condition(pattern, place);
                        let right = match &matched {
                            Some(matched) => js.logical(
                                condition,
                                LogicalOperator::And,
                                js.sequence([
                                    js.assign(
                                        js.target_ident(matched),
                                        js.number(super::super::index_number(index)),
                                    ),
                                    js.bool(true),
                                ]),
                            ),
                            None => condition,
                        };
                        js.logical(left, LogicalOperator::Or, right)
                    })
            }
            Pattern::Tuple(fields) => self.field_conditions(fields, place, |index, place| {
                place.index(PatternIndex::Number(index))
            }),
            Pattern::Slice {
                kind,
                prefix,
                rest,
                suffix,
            } => self.slice_conditions(*kind, prefix, rest.as_ref(), suffix, place),
            Pattern::Adt {
                symbol,
                variant,
                fields,
                ..
            } => self.adt_conditions(*symbol, *variant, fields, place),
            Pattern::StdAdt {
                constructor,
                fields,
                ty,
            } => self.std_pattern_conditions(*constructor, fields, ty, place),
        }
    }

    fn bind_pattern_place(
        &self,
        local: LocalId,
        read: &BindingRead,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let Some(name) = self.local_name(local) else {
            return self.js.bool(false);
        };
        let Some(declared) = self.body.get().and_then(|body| body.local(local)) else {
            return self.js.bool(false);
        };
        let value = match read {
            BindingRead::Move | BindingRead::Shared => place.read(self),
            BindingRead::Copy { bound_parts, span } => {
                let mut copied = None;
                let statements = self.collect(|| {
                    copied =
                        Some(self.copy_value(place.read(self), &declared.ty, bound_parts, *span));
                });
                let Some(copied) = copied else {
                    return self.rejected(*span, "rydshift: copied pattern binding is missing");
                };
                if statements.is_empty() {
                    copied
                } else {
                    let mut closure_copy = None;
                    let closure_statements = self.collect(|| {
                        closure_copy = Some(self.copy_value(
                            place.without_narrowing().read(self),
                            &declared.ty,
                            bound_parts,
                            *span,
                        ));
                    });
                    let Some(closure_copy) = closure_copy else {
                        return self.rejected(*span, "rydshift: copied pattern binding is missing");
                    };
                    self.wrap_copy_branch(closure_copy, closure_statements, &declared.ty)
                }
            }
            BindingRead::Mutable => match &declared.ty {
                Type::Reference { pointee, .. } => place.borrow_mut(self, pointee),
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Int(_)
                | Type::Float(_)
                | Type::Parameter(_)
                | Type::Projection { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(_, _)
                | Type::Std(_, _) => place.read(self),
            },
        };
        let mut assignments = vec![self.js.assign(self.js.target_ident(&name), value)];
        if let Some(flag) = self.drop_flags.borrow().get(&local) {
            assignments.push(
                self.js
                    .assign(self.js.target_ident(flag), self.js.bool(true)),
            );
        }
        assignments.push(self.js.bool(true));
        self.js.sequence(assignments)
    }

    fn field_conditions(
        &self,
        fields: &[(usize, Pattern)],
        place: &PatternPlace,
        field_place: impl Fn(usize, PatternPlace) -> PatternPlace,
    ) -> JsExpression<'a> {
        self.conjunction(fields.iter().map(|(index, pattern)| {
            let field = field_place(*index, place.clone());
            self.pattern_place_condition(pattern, &field)
        }))
    }

    fn slice_conditions(
        &self,
        kind: SliceKind,
        prefix: &[Pattern],
        rest: Option<&SliceRest>,
        suffix: &[Pattern],
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let fixed = prefix.len().saturating_add(suffix.len());
        let mut conditions = vec![
            self.js.binary(
                self.js
                    .member(place.read(self), ArrayMember::Length.as_str()),
                if rest.is_some() {
                    BinaryOperator::GreaterEqualThan
                } else {
                    BinaryOperator::StrictEquality
                },
                self.js.number(super::super::index_number(fixed)),
            ),
        ];
        conditions.extend(prefix.iter().enumerate().map(|(index, pattern)| {
            let element = place.clone().index(PatternIndex::SliceNumber(index));
            self.pattern_place_condition(pattern, &element)
        }));
        conditions.extend(suffix.iter().enumerate().map(|(index, pattern)| {
            let element = place
                .clone()
                .index(PatternIndex::FromEnd(suffix.len().saturating_sub(index)));
            self.pattern_place_condition(pattern, &element)
        }));
        if let Some(rest) = rest
            && !matches!(rest.pattern.as_ref(), Pattern::Wildcard)
        {
            let ty = match (kind, &rest.view) {
                // An array is a value here, and no view of part of one can stand for an array.
                (SliceKind::Array { .. }, SliceRestView::Mutable(_)) => {
                    conditions.push(self.rejected(
                        rest.span,
                        "rydshift: the rest of an array pattern bound by mutable reference is not supported",
                    ));
                    return self.conjunction(conditions);
                }
                (SliceKind::Array { .. }, SliceRestView::Shared(ty))
                | (SliceKind::Slice, SliceRestView::Shared(ty) | SliceRestView::Mutable(ty)) => ty,
            };
            let name = self.temp("rest");
            self.push(
                self.js
                    .let_decl(&name, Some(self.compile_type(ty)), None, false),
            );
            let value = self.slice_rest_value(place, &rest.view, prefix.len(), suffix.len());
            conditions.push(self.js.sequence([
                self.js.assign(self.js.target_ident(&name), value),
                self.js.bool(true),
            ]));
            conditions
                .push(self.pattern_place_condition(&rest.pattern, &PatternPlace::Local(name)));
        }
        self.conjunction(conditions)
    }

    fn adt_conditions(
        &self,
        symbol: SymbolId,
        variant: usize,
        fields: &[(usize, Pattern)],
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let Some(definition) = self
            .index
            .adt(symbol)
            .and_then(|adt| self.built_fields(adt))
        else {
            return self.js.bool(false);
        };
        let Some(named_variant) = definition.variants.get(variant) else {
            return self.js.bool(false);
        };
        let unit_enum = definition.kind == AdtKind::Enum
            && definition
                .variants
                .iter()
                .all(|candidate| candidate.fields.is_empty());
        if unit_enum {
            return self.js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                self.js.string(&named_variant.name),
            );
        }
        let mut conditions = Vec::new();
        if definition.kind == AdtKind::Enum {
            conditions.push(self.js.binary(
                self.js.member(place.read(self), AdtField::Tag.as_str()),
                BinaryOperator::StrictEquality,
                self.js.string(&named_variant.name),
            ));
        }
        for (field, pattern) in fields {
            if let Some(key) = self.naming.fields.get(&(symbol, variant, *field)) {
                let field_place = place.clone().field(key);
                conditions.push(self.pattern_place_condition(pattern, &field_place));
            }
        }
        self.conjunction(conditions)
    }

    fn std_pattern_conditions(
        &self,
        constructor: StdConstructor,
        fields: &[(usize, Pattern)],
        ty: &Type,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let variant = self.std_variant_condition(constructor, place);
        let mut conditions = vec![variant];
        for (_, pattern) in fields {
            if matches!(pattern, Pattern::Tuple(fields) if fields.is_empty()) {
                continue;
            }
            let payload = match constructor {
                StdConstructor::OptionSome => {
                    let Type::Std(_, arguments) = ty else {
                        continue;
                    };
                    let Some(payload_ty) = arguments.first() else {
                        continue;
                    };
                    place.clone().some_payload(payload_ty.clone())
                }
                StdConstructor::ResultOk => place.clone().field(ResultField::Value.as_str()),
                StdConstructor::ResultErr => place.clone().field(ResultField::Error.as_str()),
                StdConstructor::Reverse => place.clone().index(PatternIndex::Number(0)),
                StdConstructor::PollReady => place.clone().index(PatternIndex::Number(0)),
                StdConstructor::OptionNone
                | StdConstructor::OrderingLess
                | StdConstructor::OrderingEqual
                | StdConstructor::OrderingGreater
                | StdConstructor::Alignment(_)
                | StdConstructor::AssertEq
                | StdConstructor::AssertNe
                | StdConstructor::AssertMatch
                | StdConstructor::RangeFull
                | StdConstructor::PhantomData
                | StdConstructor::PollPending => continue,
            };
            conditions.push(self.pattern_place_condition(pattern, &payload));
        }
        self.conjunction(conditions)
    }

    fn std_variant_condition(
        &self,
        constructor: StdConstructor,
        place: &PatternPlace,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match constructor {
            StdConstructor::OptionNone => {
                js.binary(place.read(self), BinaryOperator::StrictEquality, js.null())
            }
            StdConstructor::OptionSome => js.binary(
                place.read(self),
                BinaryOperator::StrictInequality,
                js.null(),
            ),
            StdConstructor::ResultOk => js.member(place.read(self), ResultField::Ok.as_str()),
            StdConstructor::ResultErr => {
                js.not(js.member(place.read(self), ResultField::Ok.as_str()))
            }
            StdConstructor::OrderingLess
            | StdConstructor::OrderingEqual
            | StdConstructor::OrderingGreater => {
                let member = match constructor {
                    StdConstructor::OrderingLess => OrderingMember::Less,
                    StdConstructor::OrderingEqual => OrderingMember::Equal,
                    StdConstructor::OrderingGreater => OrderingMember::Greater,
                    StdConstructor::OptionNone
                    | StdConstructor::OptionSome
                    | StdConstructor::ResultOk
                    | StdConstructor::ResultErr
                    | StdConstructor::AssertEq
                    | StdConstructor::AssertNe
                    | StdConstructor::AssertMatch
                    | StdConstructor::Reverse
                    | StdConstructor::RangeFull
                    | StdConstructor::PhantomData
                    | StdConstructor::PollReady
                    | StdConstructor::Alignment(_)
                    | StdConstructor::PollPending => return js.bool(false),
                };
                js.binary(
                    place.read(self),
                    BinaryOperator::StrictEquality,
                    self.runtime_member(RuntimeValue::Ordering, member.as_str()),
                )
            }
            StdConstructor::Alignment(align) => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(AlignmentName::of(align).as_str()),
            ),
            StdConstructor::AssertEq => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(AssertKind::Eq.as_str()),
            ),
            StdConstructor::AssertNe => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(AssertKind::Ne.as_str()),
            ),
            StdConstructor::AssertMatch => js.binary(
                place.read(self),
                BinaryOperator::StrictEquality,
                js.string(AssertKind::Match.as_str()),
            ),
            StdConstructor::Reverse => js.bool(true),
            StdConstructor::RangeFull => js.bool(false),
            StdConstructor::PhantomData => js.bool(true),
            StdConstructor::PollReady | StdConstructor::PollPending => {
                let tag = if constructor == StdConstructor::PollReady {
                    "Ready"
                } else {
                    "Pending"
                };
                js.binary(
                    js.member(place.read(self), AdtField::Tag.as_str()),
                    BinaryOperator::StrictEquality,
                    js.string(tag),
                )
            }
        }
    }

    fn slice_rest_value(
        &self,
        place: &PatternPlace,
        view: &SliceRestView,
        prefix: usize,
        suffix: usize,
    ) -> JsExpression<'a> {
        let end = self.js.binary(
            self.js
                .member(place.read(self), ArrayMember::Length.as_str()),
            BinaryOperator::Subtraction,
            self.js.number(super::super::index_number(suffix)),
        );
        let method = match view {
            SliceRestView::Shared(_) => VecMethod::Slice,
            SliceRestView::Mutable(_) => VecMethod::SliceMut,
        };
        self.js.call(
            self.runtime_member(RuntimeValue::Vec, method.as_str()),
            [
                place.read(self),
                self.js.number(super::super::index_number(prefix)),
                end,
            ],
        )
    }
}
