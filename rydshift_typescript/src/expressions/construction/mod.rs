//! Composite expressions and operators.

pub(crate) mod binary;
mod unchecked;

use oxc_ast::ast::{Expression as JsExpression, UnaryOperator};
use rydshift_ir::adt::AdtKind;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Destructor;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::operator::{Overflow, UnaryOp};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{CallerLocation, SpanId, SymbolId};
use rydshift_ir::types::{IntType, Type};

use super::super::TsCodegen;
use super::super::body::Dest;
use super::super::runtime::RuntimeValue;
use super::super::runtime::integer::IntMethod;
use crate::runtime::javascript::AdtField;

pub(super) struct AdtLiteral<'ir> {
    pub symbol: SymbolId,
    pub variant_index: usize,
    pub destructor: &'ir Option<Destructor>,
    pub fields: &'ir [(usize, Expression)],
    pub base: Option<&'ir Expression>,
    pub copied_base_fields: &'ir [usize],
    pub bound_parts: &'ir [Proof],
    pub ty: &'ir Type,
    pub span: SpanId,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(super) fn adt(&self, literal: AdtLiteral<'_>) -> JsExpression<'a> {
        let AdtLiteral {
            symbol,
            variant_index,
            destructor,
            fields,
            base,
            copied_base_fields,
            bound_parts,
            ty,
            span,
        } = literal;
        let Some(adt) = self.index.adt(symbol) else {
            return self.rejected(span, "rydshift: unresolved algebraic data type literal");
        };
        let Some(definition) = self.built_fields(adt) else {
            return self.js.null();
        };
        let Some(variant) = definition.variants.get(variant_index) else {
            return self.rejected(span, "rydshift: unresolved enum variant");
        };
        if definition.kind == AdtKind::Enum
            && definition
                .variants
                .iter()
                .all(|candidate| candidate.fields.is_empty())
        {
            return self.checked_adt_literal(
                self.js.string(&variant.name),
                ty,
                definition.variants.len() > 1,
            );
        }
        let values: Vec<JsExpression<'a>> = if base.is_some() {
            fields
                .iter()
                .map(|(_, value)| {
                    let compiled = self.compile_held(value);
                    let name = self.spill("field", compiled, &value.ty);
                    self.js.ident(&name)
                })
                .collect()
        } else {
            let expressions: Vec<&Expression> = fields.iter().map(|(_, value)| value).collect();
            self.held_operands(&expressions)
        };
        let base = base.map(|base| {
            let compiled = self.compile_expr(base);
            self.spill("base", compiled, &base.ty)
        });
        let mut properties = Vec::new();
        if definition.kind == AdtKind::Enum {
            properties.push((
                AdtField::Tag.as_str().to_string(),
                self.js.string(&variant.name),
            ));
        }
        for ((field_index, _), value) in fields.iter().zip(values) {
            let Some(key) = self
                .naming
                .fields
                .get(&(symbol, variant_index, *field_index))
            else {
                self.error(span, "rydshift: unresolved field name in struct literal");
                continue;
            };
            properties.push((key.clone(), value));
        }
        if let Some(base) = base {
            for (field_index, field) in variant.fields.iter().enumerate() {
                if fields.iter().any(|(provided, _)| *provided == field_index) {
                    continue;
                }
                let Some(key) = self
                    .naming
                    .fields
                    .get(&(symbol, variant_index, field_index))
                else {
                    self.error(span, "rydshift: unresolved field name in struct update");
                    continue;
                };
                let value = self.js.member(self.js.ident(&base), key);
                let value = if copied_base_fields.contains(&field_index) {
                    let field_ty = if let Type::Adt(_, arguments, constants) = ty {
                        adt.field_type(&field.ty, arguments, constants)
                    } else {
                        field.ty.clone()
                    };
                    self.copy_value(value, &field_ty, bound_parts, span)
                } else {
                    value
                };
                properties.push((key.clone(), value));
            }
        }
        let kept = self.destructor_kept(destructor, span);
        let literal = self.js.object_with_computed(None, properties, kept);
        self.checked_adt_literal(
            literal,
            ty,
            definition.kind == AdtKind::Enum && definition.variants.len() > 1,
        )
    }

    pub(super) fn compile_inline_if(
        &self,
        condition: &Expression,
        then: &Expression,
        otherwise: &Expression,
        ty: &Type,
    ) -> JsExpression<'a> {
        let test = self.compile_expr(condition);
        let mut then_value = None;
        let then_statements = self.collect(|| then_value = Some(self.compile_expr(then)));
        let mut else_value = None;
        let else_statements = self.collect(|| else_value = Some(self.compile_expr(otherwise)));
        match (then_value, else_value) {
            (Some(then_value), Some(else_value))
                if then_statements.is_empty() && else_statements.is_empty() =>
            {
                self.js.conditional(test, then_value, else_value)
            }
            (Some(then_value), Some(else_value)) => {
                let condition = self.spill("c", test, &Type::Bool);
                self.if_compiled_through_temporary(
                    &condition,
                    (then_statements, then_value, &then.ty),
                    (else_statements, else_value, &otherwise.ty),
                    ty,
                )
            }
            _ => {
                let condition = self.spill("c", test, &Type::Bool);
                self.if_through_temporary(&condition, then, otherwise, ty)
            }
        }
    }

    pub(super) fn if_compiled_through_temporary(
        &self,
        condition: &str,
        (mut then_body, then_value, then_ty): (
            Vec<oxc_ast::ast::Statement<'a>>,
            JsExpression<'a>,
            &Type,
        ),
        (mut else_body, else_value, else_ty): (
            Vec<oxc_ast::ast::Statement<'a>>,
            JsExpression<'a>,
            &Type,
        ),
        ty: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let name = self.temp("v");
        self.push(js.let_decl(&name, Some(self.compile_type(ty)), None, false));
        let dest = Dest::Assign(name.clone());
        if *then_ty != Type::Never {
            then_body.extend(self.collect(|| self.deliver(&dest, then_value, then_ty)));
        }
        if *else_ty != Type::Never {
            else_body.extend(self.collect(|| self.deliver(&dest, else_value, else_ty)));
        }
        self.push(js.if_stmt(js.ident(condition), then_body, Some(else_body)));
        js.ident(&name)
    }

    pub(super) fn if_through_temporary(
        &self,
        condition: &str,
        then: &Expression,
        otherwise: &Expression,
        ty: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let name = self.temp("v");
        self.push(js.let_decl(&name, Some(self.compile_type(ty)), None, false));
        let dest = Dest::Assign(name.clone());
        let then_body = self.collect(|| self.expression_into(then, &dest));
        let else_body = self.collect(|| self.expression_into(otherwise, &dest));
        self.push(js.if_stmt(js.ident(condition), then_body, Some(else_body)));
        js.ident(&name)
    }

    pub(crate) fn unary(
        &self,
        op: UnaryOp,
        operand: JsExpression<'a>,
        ty: &Type,
        caller: Option<CallerLocation>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        match (op, ty) {
            (UnaryOp::Not, Type::Bool) => js.not(operand),
            (UnaryOp::Not, Type::Int(int))
                if matches!(
                    int,
                    IntType::I8
                        | IntType::I16
                        | IntType::I32
                        | IntType::U8
                        | IntType::U16
                        | IntType::U32
                ) =>
            {
                let inverted = js.unary(UnaryOperator::BitwiseNot, operand);
                match int {
                    IntType::I8 | IntType::I16 | IntType::I32 => inverted,
                    IntType::U8 | IntType::U16 | IntType::U32 => self.wrap_narrow(*int, inverted),
                    _ => inverted,
                }
            }
            (UnaryOp::Not, Type::Int(int)) if self.decided().overflow == Overflow::Unchecked => {
                match self.rounded_wide(*int, IntMethod::Not, vec![operand], 1) {
                    Ok(rounded) => rounded,
                    Err(operands) => js.call(self.int_method(*int, IntMethod::Not), operands),
                }
            }
            (UnaryOp::Not, Type::Int(int)) => {
                js.call(self.int_method(*int, IntMethod::Not), [operand])
            }
            (UnaryOp::Neg, Type::Float(_)) => js.unary(UnaryOperator::UnaryNegation, operand),
            (UnaryOp::Neg, Type::Int(int)) => {
                let method = match self.decided().overflow {
                    Overflow::Checked => IntMethod::Neg,
                    Overflow::Wrapping
                        if matches!(
                            int,
                            IntType::I8
                                | IntType::I16
                                | IntType::I32
                                | IntType::U8
                                | IntType::U16
                                | IntType::U32
                        ) =>
                    {
                        return self
                            .wrap_narrow(*int, js.unary(UnaryOperator::UnaryNegation, operand));
                    }
                    Overflow::Wrapping => IntMethod::WrappingNeg,
                    Overflow::Unchecked => return js.unary(UnaryOperator::UnaryNegation, operand),
                };
                js.call(
                    self.int_method(*int, method),
                    std::iter::once(operand).chain(self.handed_caller(caller, span)),
                )
            }
            (
                UnaryOp::Not,
                Type::Unit
                | Type::Never
                | Type::Char
                | Type::Str
                | Type::Float(_)
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Std(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. },
            )
            | (
                UnaryOp::Neg,
                Type::Unit
                | Type::Never
                | Type::Bool
                | Type::Char
                | Type::Str
                | Type::Reference { .. }
                | Type::RawPointer { .. }
                | Type::Tuple(_)
                | Type::Array { .. }
                | Type::Slice(_)
                | Type::Function { .. }
                | Type::TraitObject(_)
                | Type::Host(_)
                | Type::Adt(..)
                | Type::Std(_, _)
                | Type::Parameter(_)
                | Type::Projection { .. },
            ) => self.rejected(span, "rydshift: this operand type is not generated"),
        }
    }

    /// `$Int.method`.
    pub(crate) fn int_method(&self, int: IntType, method: IntMethod) -> JsExpression<'a> {
        self.runtime_member(
            RuntimeValue::of_int(int, self.program.integers),
            method.as_str(),
        )
    }
}

pub(super) fn mutable_slice_source(expression: &Expression) -> bool {
    match &expression.kind {
        ExpressionKind::Borrow {
            mutable: true,
            place,
        } => matches!(
            place.ty.peel_references(),
            Type::Std(StdType::Vec, _) | Type::Array { .. }
        ),
        ExpressionKind::Coerce { operand: inner, .. }
        | ExpressionKind::Copy { operand: inner, .. } => mutable_slice_source(inner),
        ExpressionKind::Literal(_)
        | ExpressionKind::Local(_)
        | ExpressionKind::Item(_)
        | ExpressionKind::Static(_)
        | ExpressionKind::StaticMut(_)
        | ExpressionKind::Function(_)
        | ExpressionKind::Constructor { .. }
        | ExpressionKind::Constant { .. }
        | ExpressionKind::TraitFunction { .. }
        | ExpressionKind::Unary { .. }
        | ExpressionKind::Cast(_)
        | ExpressionKind::Binary { .. }
        | ExpressionKind::Logical { .. }
        | ExpressionKind::Let { .. }
        | ExpressionKind::Call { .. }
        | ExpressionKind::CallValue { .. }
        | ExpressionKind::Closure { .. }
        | ExpressionKind::Yield(_)
        | ExpressionKind::Scope { .. }
        | ExpressionKind::Computed { .. }
        | ExpressionKind::Temporary { .. }
        | ExpressionKind::Try { .. }
        | ExpressionKind::If { .. }
        | ExpressionKind::Match { .. }
        | ExpressionKind::For { .. }
        | ExpressionKind::Loop { .. }
        | ExpressionKind::Labelled { .. }
        | ExpressionKind::Block(_)
        | ExpressionKind::Assign { .. }
        | ExpressionKind::AssignOp { .. }
        | ExpressionKind::Return(_)
        | ExpressionKind::Break { .. }
        | ExpressionKind::Continue { .. }
        | ExpressionKind::Borrow { mutable: false, .. }
        | ExpressionKind::Deref(_)
        | ExpressionKind::Tuple(_)
        | ExpressionKind::Array(_)
        | ExpressionKind::Repeat { .. }
        | ExpressionKind::Adt { .. }
        | ExpressionKind::StdAdt { .. }
        | ExpressionKind::Range { .. }
        | ExpressionKind::Index { .. }
        | ExpressionKind::TupleField { .. }
        | ExpressionKind::Field { .. }
        | ExpressionKind::StdField { .. }
        | ExpressionKind::FormatArguments { .. }
        | ExpressionKind::IntegerCrossing { .. } => false,
    }
}
