//! `core::mem` operations on resolved places.

use oxc_ast::ast::Expression as JsExpression;

use super::super::TsCodegen;
use super::super::expressions::properties::is_inert;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::{MemMethod, RuntimeValue};
use super::super::types::boxed_mutable_reference;
use crate::codegen::traits::Codegen;
use crate::ir::call::Proof;
use crate::ir::expression::Expression;
use crate::ir::expression::ExpressionKind;
use crate::ir::std_item::StdType;
use crate::ir::std_item::mem::MemFunction;
use crate::ir::symbol::SpanId;
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(in crate::codegen::typescript) fn memory_call(
        &self,
        function: MemFunction,
        impls: &[Proof],
        arguments: &[&Expression],
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        match function {
            MemFunction::Drop => {
                return self.drop_value(arguments.first().copied(), values.next(), span);
            }
            MemFunction::Forget => return self.forget_value(values.next(), span),
            MemFunction::ManuallyDrop => {
                return values.next().unwrap_or_else(|| {
                    self.rejected(span, "rydshift: ManuallyDrop without a value")
                });
            }
            MemFunction::Discriminant => {
                if arguments
                    .first()
                    .and_then(|argument| self.discriminant_type(&argument.ty))
                    .is_none()
                {
                    return self.rejected(
                        span,
                        "rydshift: `mem::discriminant` reads the variant of an enum of the program's, and this value is of none: of a type parameter, or of a type that is no such enum",
                    );
                }
                return self.discriminant_value(arguments, values, span);
            }
            MemFunction::Swap | MemFunction::Replace | MemFunction::Take => {}
        }
        let Some(place_type) = arguments.first().and_then(|argument| {
            let Type::Reference { pointee, .. } = &argument.ty else {
                return None;
            };
            Some(pointee.as_ref())
        }) else {
            return self.rejected(span, "rydshift: memory operation without a place");
        };
        let generic = matches!(place_type, Type::Parameter(_) | Type::Projection { .. });
        let method = match function {
            MemFunction::Swap if generic => MemMethod::SwapThrough,
            MemFunction::Replace | MemFunction::Take if generic => MemMethod::ReplaceThrough,
            MemFunction::Swap => {
                if boxed_mutable_reference(place_type, self.index) {
                    MemMethod::Swap
                } else {
                    MemMethod::SwapObjects
                }
            }
            MemFunction::Replace | MemFunction::Take => {
                if boxed_mutable_reference(place_type, self.index) {
                    MemMethod::Replace
                } else if matches!(
                    place_type.peel_references(),
                    Type::Array { .. } | Type::Slice(_) | Type::Std(StdType::Vec, _)
                ) {
                    MemMethod::ReplaceArray
                } else {
                    MemMethod::ReplaceObject
                }
            }
            MemFunction::Drop
            | MemFunction::Forget
            | MemFunction::ManuallyDrop
            | MemFunction::Discriminant => {
                return self.rejected(span, "rydshift: this is not an operation on a place");
            }
        };
        let mut values: Vec<JsExpression<'a>> = values.collect();
        if !boxed_mutable_reference(place_type, self.index)
            && let (Some(argument), Some(place)) = (arguments.first(), values.first_mut())
        {
            let source = memory_place(argument);
            *place = self.compile_expr(source);
        }
        if function == MemFunction::Take {
            values.push(self.proved_default(place_type, impls.first(), span));
        }
        self.js.call(
            self.runtime_member(RuntimeValue::Mem, method.as_str()),
            values,
        )
    }
}

impl<'a> TsCodegen<'_, 'a> {
    /// `Clone::clone_from(&mut target, &source)`: the target takes a copy of the source, and
    /// what it held is replaced.
    pub(in crate::codegen::typescript) fn clone_from_call(
        &self,
        impls: &[Proof],
        arguments: &[&Expression],
        mut values: std::vec::IntoIter<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let (Some(target), Some(source), Some(record)) = (
            values.next(),
            values.next(),
            impls
                .first()
                .and_then(|proof| self.trait_record(proof, span)),
        ) else {
            return self.rejected(span, "rydshift: clone_from without its operands");
        };
        let copy = js.call(js.member(record, TraitMethod::Clone.as_str()), [source]);
        let replaced = self.memory_call(
            MemFunction::Replace,
            &[],
            arguments,
            span,
            vec![target, copy].into_iter(),
        );
        self.push(js.expr_stmt(replaced));
        js.undefined()
    }

    /// `mem::forget(value)`: the value is taken and nothing is done with it.
    fn forget_value(&self, value: Option<JsExpression<'a>>, span: SpanId) -> JsExpression<'a> {
        let Some(value) = value else {
            return self.rejected(span, "rydshift: forget without a value");
        };
        if !is_inert(&value) {
            self.push(self.js.expr_stmt(value));
        }
        self.js.undefined()
    }

    /// `mem::drop(value)`: the value is taken and dropped here.
    fn drop_value(
        &self,
        argument: Option<&Expression>,
        value: Option<JsExpression<'a>>,
        span: SpanId,
    ) -> JsExpression<'a> {
        let (Some(argument), Some(value)) = (argument, value) else {
            return self.rejected(span, "rydshift: drop without a value");
        };
        if !self.needs_drop(&argument.ty) {
            if !is_inert(&value) {
                self.push(self.js.expr_stmt(value));
            }
        } else if let Some(drop) = self.drop_statement(&argument.ty, value, span) {
            self.push(drop);
        }
        self.js.undefined()
    }
}

fn memory_place(expression: &Expression) -> &Expression {
    match &expression.kind {
        ExpressionKind::Borrow { place, .. }
        | ExpressionKind::Copy { operand: place, .. }
        | ExpressionKind::Coerce { operand: place, .. }
        | ExpressionKind::Deref(place) => memory_place(place),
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
        | ExpressionKind::Binary { .. }
        | ExpressionKind::Logical { .. }
        | ExpressionKind::Cast(_)
        | ExpressionKind::Assign { .. }
        | ExpressionKind::AssignOp { .. }
        | ExpressionKind::Let { .. }
        | ExpressionKind::Call { .. }
        | ExpressionKind::CallValue { .. }
        | ExpressionKind::Closure { .. }
        | ExpressionKind::Yield(_)
        | ExpressionKind::Scope { .. }
        | ExpressionKind::Temporary { .. }
        | ExpressionKind::If { .. }
        | ExpressionKind::Match { .. }
        | ExpressionKind::For { .. }
        | ExpressionKind::Loop { .. }
        | ExpressionKind::Labelled { .. }
        | ExpressionKind::Break { .. }
        | ExpressionKind::Continue { .. }
        | ExpressionKind::Return(_)
        | ExpressionKind::Block(_)
        | ExpressionKind::Try { .. }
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
        | ExpressionKind::PointerCrossing { .. } => expression,
    }
}
