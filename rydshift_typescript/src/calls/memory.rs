//! `core::mem` operations on resolved places.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::call::Proof;
use rydshift_ir::expression::Expression;
use rydshift_ir::expression::ExpressionKind;
use rydshift_ir::layout::LayoutSite;
use rydshift_ir::std_item::StdType;
use rydshift_ir::std_item::mem::MemFunction;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::properties::is_inert;
use super::super::runtime::methods::DiscriminantMember;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::{MemMethod, RuntimeValue};
use super::super::types::boxed_mutable_reference;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn memory_call(
        &self,
        function: MemFunction,
        impls: &[Proof],
        layouts: Option<LayoutSite>,
        arguments: &[&Expression],
        span: SpanId,
        mut values: std::vec::IntoIter<JsExpression<'a>>,
    ) -> JsExpression<'a> {
        match function {
            MemFunction::Drop => {
                return self.drop_value(arguments.first().copied(), values.next(), span);
            }
            MemFunction::Forget => return self.forget_value(values.next(), span),
            MemFunction::ManuallyDrop | MemFunction::MaybeUninitNew => {
                return values.next().unwrap_or_else(|| {
                    self.rejected(span, "rydshift: memory wrapper without a value")
                });
            }
            MemFunction::Discriminant => {
                let (Some(argument), Some(value)) = (arguments.first(), values.next()) else {
                    return self.rejected(span, "rydshift: discriminant query without a value");
                };
                if let Some(int) = self.discriminant_type(&argument.ty) {
                    let Some((discriminant, _)) = self.discriminant(value, &argument.ty, span)
                    else {
                        return self
                            .rejected(span, "rydshift: discriminant query on an unknown enum");
                    };
                    let namespace = RuntimeValue::of_int(int, self.program.integers);
                    return self.js.call(
                        self.runtime_member(
                            RuntimeValue::Discriminant,
                            DiscriminantMember::Make.as_str(),
                        ),
                        [
                            discriminant,
                            self.runtime_member(namespace, "Debug"),
                            self.runtime_member(namespace, "Hash"),
                        ],
                    );
                }
                let Some(layout) = self.site_layouts(layouts, span).into_iter().next() else {
                    return self.rejected(
                        span,
                        "rydshift: `mem::discriminant` without its type layout",
                    );
                };
                return self.js.call(
                    self.runtime_member(
                        RuntimeValue::Discriminant,
                        DiscriminantMember::FromLayout.as_str(),
                    ),
                    [layout, value],
                );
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
            | MemFunction::MaybeUninitNew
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
    pub(crate) fn clone_from_call(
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
            None,
            arguments,
            span,
            vec![target, copy].into_iter(),
        );
        let place_ty = arguments.first().map(|target| target.ty.peel_references());
        match place_ty {
            Some(place_ty) if self.needs_drop(place_ty) => {
                if let Some(drop) = self.drop_statement(place_ty, replaced) {
                    self.push(drop);
                }
            }
            Some(_) | None => self.push(js.expr_stmt(replaced)),
        }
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
        } else if let Some(drop) = self.drop_statement(&argument.ty, value) {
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
        | ExpressionKind::IntegerCrossing { .. } => expression,
    }
}
