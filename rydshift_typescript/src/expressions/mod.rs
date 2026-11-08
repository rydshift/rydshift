//! Expressions.

mod access;
mod arguments;
mod calls;
mod casts;
mod closures;
mod coercions;
pub(crate) mod comparisons;
pub(crate) mod construction;
mod literals;
pub(super) mod numeric;
mod operands;
mod places;
pub(crate) mod properties;
mod ranges;
mod trait_calls;
mod tries;
mod values;

use oxc_ast::ast::Expression as JsExpression;
use oxc_span::SPAN;
use rydshift_ir::body::MoveSite;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::crossing::{CrossingStep, IntegerSite, StdCallee};
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::ConstantRead;
use rydshift_ir::operator::BinaryOp;
use rydshift_ir::std_item::StdItem;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::std_item::library::LibraryFunction;
use rydshift_ir::std_item::string::StringFunction;
use rydshift_ir::types::Type;

use super::TsCodegen;
use super::body::Dest;
use super::runtime::RuntimeValue;
use super::runtime::javascript::{ArrayMember, ReferenceField};
use super::runtime::vec::VecMethod;
use crate::decisions::IntegerHolding;
use crate::expressions::construction::binary::OperatorDispatch;
use access::without_copy;
use closures::{Closure, TraitFunctionValue};
use values::AdtParts;

impl<'a> TsCodegen<'_, 'a> {
    pub fn expression(&self, expression: &Expression) -> JsExpression<'a> {
        if self.reject_unsupported_move(expression) {
            return self.js.undefined();
        }
        // Each expression hands on its own caller's location, so one among a call's operands
        // neither hands nor hides the call's.
        let outer = self.caller_consumed.replace(false);
        let value = self.expression_value(expression);
        self.caller_consumed.set(outer);
        // A part moves out once what holds it is computed: a temporary has its flags then.
        self.mark_moved_parts(MoveSite::Evaluated(expression.span));
        value
    }

    fn expression_value(&self, expression: &Expression) -> JsExpression<'a> {
        let js = &self.js;
        match &expression.kind {
            ExpressionKind::Literal(literal) => {
                self.literal(literal, &expression.ty, expression.span)
            }
            ExpressionKind::Local(local) => match self.local_name(*local) {
                Some(name) => {
                    self.clear_drop_flag(*local, expression.span);
                    js.ident(&name)
                }
                None => self.rejected(expression.span, "rydshift: use of an unbound local"),
            },
            ExpressionKind::Item(symbol) => self.symbol(*symbol, expression.span),
            // A static is the function that gives its place.
            ExpressionKind::Static(symbol) => self.static_cell(*symbol, expression.span),
            ExpressionKind::StaticMut(symbol) => js.member(
                self.static_cell(*symbol, expression.span),
                ReferenceField::Value.as_str(),
            ),
            ExpressionKind::Function(call) => {
                self.function_value(call, &expression.ty, expression.span)
            }
            ExpressionKind::Constructor {
                symbol,
                variant,
                destructor,
            } => self.constructor(*symbol, *variant, destructor, expression.span),
            ExpressionKind::Constant {
                symbol,
                read,
                proof,
                bound_parts,
            } => {
                let value = proof.as_ref().and_then(|proof| {
                    let name = self.krate.symbols.get(*symbol)?;
                    let member = super::names::value_case(&name.name);
                    let record = self.trait_record(proof, expression.span)?;
                    Some(self.js.member(record, &member))
                });
                // A constant or a static is the function that gives its value.
                let value = self.js.call(
                    value.unwrap_or_else(|| self.symbol(*symbol, expression.span)),
                    [],
                );
                match read {
                    ConstantRead::Shared | ConstantRead::Fresh => value,
                    ConstantRead::Copied
                        if bound_parts.is_empty() && matches!(expression.ty, Type::Tuple(_)) =>
                    {
                        JsExpression::new_ts_as_expression(
                            SPAN,
                            self.js
                                .call(self.js.member(value, ArrayMember::Slice.as_str()), []),
                            self.compile_type(&expression.ty),
                            &self.js,
                        )
                    }
                    ConstantRead::Copied => {
                        self.copy_value(value, &expression.ty, bound_parts, expression.span)
                    }
                }
            }
            ExpressionKind::TraitFunction {
                method,
                proof,
                own,
                caller,
            } => self.trait_function(
                TraitFunctionValue {
                    method: *method,
                    proof,
                    own,
                    caller: *caller,
                },
                &expression.ty,
                expression.span,
            ),
            ExpressionKind::Unary {
                op,
                operand,
                caller,
            } => {
                let value = self.compile_expr(operand);
                self.unary(*op, value, &operand.ty, *caller, expression.span)
            }
            ExpressionKind::Cast(operand) => {
                let value = self.compile_expr(operand);
                self.cast(value, &operand.ty, &expression.ty, expression.span)
            }
            ExpressionKind::Coerce { kind, operand } => {
                let value = self.compile_expr(operand);
                if let CoercionKind::TraitObject {
                    trait_id,
                    proof,
                    owned,
                } = kind
                {
                    return self.trait_object(
                        value,
                        *trait_id,
                        proof,
                        owned.as_ref(),
                        expression.span,
                    );
                }
                if let CoercionKind::IntoIterator { proof } = kind {
                    return self
                        .iterated_value(value, proof, expression.span)
                        .unwrap_or_else(|| self.js.undefined());
                }
                if let CoercionKind::RangeBounds { proof } = kind {
                    return self.range_of_bounds(value, proof, expression.span);
                }
                if let CoercionKind::TraitObjectUpcast { proof } = kind {
                    return self.trait_object_upcast(value, proof, expression.span);
                }
                if matches!(
                    (&operand.ty, &expression.ty),
                    (
                        Type::Reference { mutable: true, pointee: source },
                        Type::Reference { mutable: true, pointee: target }
                    ) if matches!(source.peel_references(), Type::Std(StdType::Vec, _) | Type::Array { .. })
                        && matches!(target.peel_references(), Type::Slice(_))
                ) {
                    let name = self.spill("slice", value, &operand.ty);
                    let array = js.ident(&name);
                    let length = js.call(
                        self.runtime_member(RuntimeValue::Vec, VecMethod::Len.as_str()),
                        [js.ident(&name)],
                    );
                    js.call(
                        self.runtime_member(RuntimeValue::Vec, VecMethod::SliceMut.as_str()),
                        [array, js.number(0.0), length],
                    )
                } else {
                    value
                }
            }
            ExpressionKind::Copy {
                operand,
                bound_parts,
            } => {
                let value = self.compile_expr(without_copy(operand));
                if bound_parts.is_empty()
                    && (matches!(
                        expression.ty,
                        Type::Reference { .. } | Type::Function { .. }
                    ) || self.identity_clone(&expression.ty))
                {
                    return value;
                }
                self.copy_value(value, &expression.ty, bound_parts, expression.span)
            }
            ExpressionKind::Binary {
                op,
                lhs,
                rhs,
                proof,
                caller,
            } => {
                let mut operands = self.operands(&[lhs, rhs]).into_iter();
                // Strings held as objects compare by their text.
                let texts = matches!(op, BinaryOp::Eq | BinaryOp::Ne)
                    && (self.string_object(&lhs.ty) || self.string_object(&rhs.ty));
                let operand_ty = if texts { &Type::Str } else { &lhs.ty };
                match (operands.next(), operands.next()) {
                    (Some(left), Some(right)) if texts => self.binary(
                        *op,
                        self.text_of(left, &lhs.ty),
                        self.text_of(right, &rhs.ty),
                        operand_ty,
                        OperatorDispatch {
                            proof: proof.as_ref(),
                            caller: *caller,
                        },
                        expression.span,
                    ),
                    (Some(left), Some(right)) => self.binary(
                        *op,
                        left,
                        right,
                        operand_ty,
                        OperatorDispatch {
                            proof: proof.as_ref(),
                            caller: *caller,
                        },
                        expression.span,
                    ),
                    _ => self.rejected(
                        expression.span,
                        "rydshift: binary expression without two operands",
                    ),
                }
            }
            ExpressionKind::Logical { op, lhs, rhs } => self.logical(*op, lhs, rhs),
            ExpressionKind::Let { scrutinee, pattern } => {
                self.declare_pattern_bindings(pattern);
                self.pattern_expression_condition(pattern, scrutinee)
            }
            ExpressionKind::Call { call, arguments } => {
                self.call_expression(call, arguments, &expression.ty, expression.span)
            }
            ExpressionKind::CallValue {
                callee,
                arguments,
                receiver,
                caller,
                trait_caller,
            } => self.call_value(
                callee,
                arguments,
                *receiver,
                (*caller, *trait_caller),
                &expression.ty,
                expression.span,
            ),
            ExpressionKind::Closure {
                kind,
                params,
                body,
                captures,
                clone,
            } => self.closure(
                Closure {
                    kind: *kind,
                    params,
                    body,
                    captures,
                    clone: clone.as_deref(),
                },
                &expression.ty,
                expression.span,
            ),
            ExpressionKind::Yield(value) => self.js.yield_expr(self.compile_expr(value)),
            ExpressionKind::Try {
                operand,
                returns,
                error_conversion,
            } => self.try_expression(
                operand,
                *returns,
                error_conversion.as_ref(),
                expression.span,
            ),
            ExpressionKind::Scope { scope, value } => self.scoped(*scope, value),
            ExpressionKind::Temporary {
                value,
                scope,
                local,
            } => self.temporary(value, *scope, *local),
            ExpressionKind::If {
                scope: None,
                condition,
                then,
                otherwise: Some(otherwise),
            } => {
                let test = self.compile_expr(condition);
                let mut then_value = None;
                let then_statements = self.collect(|| then_value = Some(self.compile_expr(then)));
                let mut else_value = None;
                let else_statements =
                    self.collect(|| else_value = Some(self.compile_expr(otherwise)));
                match (then_value, else_value) {
                    (Some(then_value), Some(else_value))
                        if then_statements.is_empty() && else_statements.is_empty() =>
                    {
                        js.conditional(test, then_value, else_value)
                    }
                    // A branch needs statements: evaluate through a temporary instead.
                    _ => {
                        let condition = self.spill("c", test, &Type::Bool);
                        self.if_through_temporary(&condition, then, otherwise, &expression.ty)
                    }
                }
            }
            ExpressionKind::If { .. }
            | ExpressionKind::Match { .. }
            | ExpressionKind::For { .. }
            | ExpressionKind::Loop { .. }
            | ExpressionKind::Labelled { .. }
            | ExpressionKind::Block(_) => self.through_temporary(expression),
            ExpressionKind::Assign { target, value } => {
                self.assign(target, value, expression.span);
                js.undefined()
            }
            ExpressionKind::AssignOp {
                op,
                target,
                value,
                caller,
            } => {
                self.assign_op(*op, target, value, *caller, expression.span);
                js.undefined()
            }
            ExpressionKind::Return(_) => {
                self.expression_into(expression, &Dest::Discard);
                js.undefined()
            }
            ExpressionKind::Break { .. } | ExpressionKind::Continue { .. } => {
                self.expression_into(expression, &Dest::Discard);
                js.undefined()
            }
            // A shared reference is the value it refers to.
            ExpressionKind::Borrow {
                mutable: false,
                place,
            } => self.compile_expr(without_copy(place)),
            ExpressionKind::Borrow {
                mutable: true,
                place,
            } if matches!(
                &expression.ty,
                Type::Reference { mutable: true, pointee }
                    if matches!(pointee.peel_references(), Type::Slice(_))
                        && matches!(place.ty.peel_references(), Type::Std(StdType::Vec, _) | Type::Array { .. })
            ) =>
            {
                let value = self.compile_expr(without_copy(place));
                let name = self.spill("slice", value, &place.ty);
                let length = js.call(
                    self.runtime_member(RuntimeValue::Vec, VecMethod::Len.as_str()),
                    [js.ident(&name)],
                );
                js.call(
                    self.runtime_member(RuntimeValue::Vec, VecMethod::SliceMut.as_str()),
                    [js.ident(&name), js.number(0.0), length],
                )
            }
            ExpressionKind::Borrow {
                mutable: true,
                place,
            } if matches!(
                place.ty.peel_references(),
                Type::Adt(_, _) | Type::Std(StdType::Vec, _)
            ) && !self.reference_is_boxed(&place.ty) =>
            {
                self.compile_expr(without_copy(place))
            }
            ExpressionKind::Borrow {
                mutable: true,
                place,
            } => self.mutable_borrow(place, expression.span),
            ExpressionKind::Deref(inner) if self.generic_reference(&inner.ty) => js.call(
                self.runtime(RuntimeValue::Deref),
                [self.compile_expr(without_copy(inner))],
            ),
            ExpressionKind::Deref(inner)
                if matches!(
                    &inner.ty,
                    Type::Reference {
                        mutable: true,
                        pointee
                    } if self.reference_is_boxed(pointee)
                ) =>
            {
                js.member(
                    self.compile_expr(without_copy(inner)),
                    ReferenceField::Value.as_str(),
                )
            }
            ExpressionKind::Deref(inner) => self.compile_expr(without_copy(inner)),
            ExpressionKind::Tuple(fields) => self.tuple_literal(fields, expression),
            ExpressionKind::Array(elements) => self.array_literal(elements, expression),
            ExpressionKind::Repeat {
                value,
                length,
                bound_parts,
                each,
            } => self.repeat_literal(value, length, bound_parts, *each, expression),
            ExpressionKind::Adt {
                symbol,
                variant,
                destructor,
                fields,
                base,
                copied_base_fields,
                bound_parts,
            } => self.adt_literal(
                AdtParts {
                    symbol,
                    variant,
                    destructor,
                    fields,
                    base,
                    copied_base_fields,
                    bound_parts,
                },
                expression,
            ),
            ExpressionKind::StdAdt {
                constructor,
                fields,
            } => self.std_adt_literal(constructor, fields, &expression.ty, expression.span),
            ExpressionKind::Range { start, end } => self.range(start, end),
            ExpressionKind::Index {
                base,
                index,
                proof,
                caller,
                ..
            } => self.index_read(base, index, proof, *caller, expression),
            ExpressionKind::TupleField { base, index } => self.tuple_field(base, index),
            ExpressionKind::Field {
                base,
                symbol,
                variant,
                field,
            } => self.field_read(base, symbol, variant, field, expression),
            ExpressionKind::StdField { base, field } => self.std_field_read(base, field),
            ExpressionKind::FormatArguments {
                template,
                arguments,
            } => self.format_arguments(template, arguments, expression.span),
            ExpressionKind::IntegerCrossing {
                value,
                sites,
                crossing,
                callee,
            } => {
                let compiled = self.compile_expr(value);
                // Where `isize` and `usize` are bigints, an iterator the runtime counts in them
                // itself (`enumerateWide`, `charIndicesWide`, ...) gives its items as they are
                // held, and keeps the iterator it is.
                let counted =
                    self.program.integers == IntegerHolding::Bigint && counts_held_items(*callee);
                let sites: Vec<&IntegerSite> = sites
                    .iter()
                    .filter(|site| !counted || site.steps.first() != Some(&CrossingStep::Item))
                    .collect();
                self.crossed(compiled, &sites, 0, *crossing, expression.span)
            }
        }
    }
}

/// Whether `callee` makes an iterator whose items' integers the runtime counts as a crate whose
/// `usize` is a bigint holds them: `enumerate`, `char_indices`, `match_indices` and
/// `rmatch_indices`, each of which has a form of its own for one.
fn counts_held_items(callee: StdCallee) -> bool {
    matches!(
        callee,
        StdCallee::Item(
            StdItem::Iter(IterFunction::Enumerate)
                | StdItem::String(StringFunction::CharIndices)
                | StdItem::Library(
                    LibraryFunction::StrMatchIndices | LibraryFunction::StrRmatchIndices
                )
        )
    )
}
