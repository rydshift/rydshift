//! Conservative iterator chain fusion for TypeScript: lowers pure chains over integer ranges
//! (`a..b`, `a..=b`) and plain arrays/vectors (`&Vec<T>`, `&[T; N]`) with inline `map` / `filter`
//! / `copied` adapters directly into zero-allocation C-style `for` loops.

mod recognize;

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use rydshift_ir::expression::Expression;
use rydshift_ir::item::Param;
use rydshift_ir::std_item::iter::IterFunction;
use rydshift_ir::types::{IntType, Type};

use self::recognize::{
    Chain, ChainSource, ChainStep, StepKind, count_is_usize_safe, direct_step, is_plain_scalar,
    is_shared_scalar, pure_closure, recognize_chain,
};
use crate::TsCodegen;
use crate::body::Dest;
use crate::expressions::properties::is_constant;
use crate::names::value_case;
use crate::runtime::javascript::ArrayMember;

impl<'a> TsCodegen<'_, 'a> {
    /// Fuses a pure iterator consumer call over an inline integer range or plain array/vector
    /// chain into a direct C-style `for` loop. Returns `None` to fall back to the `Iter` runtime.
    pub(crate) fn try_fused_iter_call(
        &self,
        function: IterFunction,
        arguments: &[&Expression],
        output: &Type,
    ) -> Option<JsExpression<'a>> {
        if self.needs_drop(output) {
            return None;
        }
        let receiver = *arguments.first()?;
        let holding = self.held_integers();
        let chain = recognize_chain(receiver, holding)?;
        // A loop binds what it reads as values, where a reference the crate reads the address of
        // is the `Ref` of its place.
        if self.addressed_pointee(chain.item_ty.peel_references()) {
            return None;
        }
        match function {
            IterFunction::Fold if arguments.len() == 3 => {
                let init = *arguments.get(1)?;
                if self.needs_drop(&init.ty) {
                    return None;
                }
                let (params, body) = pure_closure(arguments.get(2)?, 2)?;
                let (acc_param, item_param) = (params.first()?, params.get(1)?);
                if self.needs_drop(&acc_param.ty) || !is_shared_scalar(&item_param.ty) {
                    return None;
                }
                Some(self.emit_fused_fold(&chain, init, acc_param, item_param, body, output))
            }
            IterFunction::ForEach if arguments.len() == 2 => {
                let (params, body) = pure_closure(arguments.get(1)?, 1)?;
                let item_param = params.first()?;
                if !is_shared_scalar(&item_param.ty) {
                    return None;
                }
                Some(self.emit_fused_for_each(&chain, item_param, body))
            }
            IterFunction::Any | IterFunction::All if arguments.len() == 2 => {
                let (params, body) = pure_closure(arguments.get(1)?, 1)?;
                let item_param = params.first()?;
                if !is_shared_scalar(&item_param.ty) {
                    return None;
                }
                Some(self.emit_fused_predicate(
                    &chain,
                    item_param,
                    body,
                    function == IterFunction::Any,
                ))
            }
            IterFunction::Find if arguments.len() == 2 => {
                if !is_plain_scalar(&chain.item_ty) {
                    return None;
                }
                let (params, body) = pure_closure(arguments.get(1)?, 1)?;
                let item_param = params.first()?;
                if !is_shared_scalar(&item_param.ty) {
                    return None;
                }
                Some(self.emit_fused_find(&chain, item_param, body, output))
            }
            IterFunction::Count if arguments.len() == 1 => {
                if !count_is_usize_safe(&chain.source) {
                    return None;
                }
                let step = direct_step(IntType::Usize, holding)?;
                Some(self.emit_fused_count(&chain, step, output))
            }
            _ => None,
        }
    }

    fn bind_fusion_param(&self, param: &Param, value: JsExpression<'a>) {
        if let Some(declared) = self.body.get().and_then(|body| body.local(param.local)) {
            let name = self.bind_local(param.local, &value_case(&declared.name));
            self.push(self.js.let_decl(
                &name,
                Some(self.compile_type(&declared.ty)),
                Some(value),
                !declared.mutable,
            ));
        }
    }

    fn apply_chain_steps(
        &self,
        steps: &[ChainStep<'_>],
        mut current: JsExpression<'a>,
        label: &str,
    ) -> JsExpression<'a> {
        let js = &self.js;
        for step in steps {
            match step {
                ChainStep::Copied => {}
                ChainStep::Filter { param, body } => {
                    let saved = match &current {
                        JsExpression::Identifier(id) => id.name.to_string(),
                        _ => self.spill("item", current, &param.ty),
                    };
                    self.bind_fusion_param(param, js.ident(&saved));
                    let pred = self.compile_expr(body);
                    self.push(js.if_stmt(js.not(pred), vec![js.continue_stmt(Some(label))], None));
                    current = js.ident(&saved);
                }
                ChainStep::Map { param, body } => {
                    self.bind_fusion_param(param, current);
                    current = self.compile_expr(body);
                }
            }
        }
        current
    }

    fn emit_fused_loop(
        &self,
        chain: &Chain<'_>,
        setup_after_source: impl FnOnce(),
        per_item: impl FnOnce(JsExpression<'a>, &str),
    ) {
        let js = &self.js;
        let label = self.temp("loop");
        match &chain.source {
            ChainSource::Range {
                start,
                end,
                inclusive,
                step,
                ..
            } => {
                let mut operands = self.operands(&[*start, *end]).into_iter();
                let (Some(start_expr), Some(end_expr)) = (operands.next(), operands.next()) else {
                    return;
                };
                let end_value = if is_constant(&end_expr) {
                    end_expr
                } else {
                    let end_name = self.spill("end", end_expr, &end.ty);
                    js.ident(&end_name)
                };
                setup_after_source();
                let cursor = self.temp("i");
                let body = self.collect(|| {
                    let value = self.apply_chain_steps(&chain.steps, js.ident(&cursor), &label);
                    per_item(value, &label);
                });
                let test_op = if *inclusive {
                    BinaryOperator::LessEqualThan
                } else {
                    BinaryOperator::LessThan
                };
                let one = match step {
                    StepKind::Number => js.number(1.0),
                    StepKind::Bigint => js.bigint("1"),
                };
                let test = js.binary(js.ident(&cursor), test_op, end_value);
                let update = js.assign(
                    js.target_ident(&cursor),
                    js.binary(js.ident(&cursor), BinaryOperator::Addition, one),
                );
                self.push(js.labeled(&label, js.for_stmt(&cursor, start_expr, test, update, body)));
            }
            ChainSource::Array { array } => {
                let compiled = self.compile_expr(array);
                let array_name = match &compiled {
                    JsExpression::Identifier(id) => id.name.to_string(),
                    _ => self.spill("items", compiled, &array.ty),
                };
                setup_after_source();
                let len_name = self.temp("len");
                self.push(js.let_decl(
                    &len_name,
                    None,
                    Some(js.member(js.ident(&array_name), ArrayMember::Length.as_str())),
                    true,
                ));
                let elem_ty = match array.ty.peel_references() {
                    Type::Array { element, .. } => Some(element.as_ref()),
                    Type::Std(rydshift_ir::std_item::StdType::Vec, args) => args.first(),
                    _ => None,
                };
                let index = self.temp("i");
                let body = self.collect(|| {
                    let raw = js.index(js.ident(&array_name), js.ident(&index));
                    let elem = match elem_ty {
                        Some(ty) => js.as_type(raw, self.compile_type(ty)),
                        None => raw,
                    };
                    let value = self.apply_chain_steps(&chain.steps, elem, &label);
                    per_item(value, &label);
                });
                let test = js.binary(
                    js.ident(&index),
                    BinaryOperator::LessThan,
                    js.ident(&len_name),
                );
                let update = js.assign(
                    js.target_ident(&index),
                    js.binary(js.ident(&index), BinaryOperator::Addition, js.number(1.0)),
                );
                self.push(js.labeled(
                    &label,
                    js.for_stmt(&index, js.number(0.0), test, update, body),
                ));
            }
        }
    }

    fn emit_fused_fold(
        &self,
        chain: &Chain<'_>,
        init: &Expression,
        acc_param: &Param,
        item_param: &Param,
        body: &Expression,
        output: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let acc = self.temp("acc");
        self.emit_fused_loop(
            chain,
            || {
                let init_expr = self.compile_expr(init);
                self.push(js.let_decl(
                    &acc,
                    Some(self.compile_type(output)),
                    Some(init_expr),
                    false,
                ));
            },
            |item, _| {
                self.bind_fusion_param(acc_param, js.ident(&acc));
                self.bind_fusion_param(item_param, item);
                let next = self.compile_expr(body);
                self.push(js.expr_stmt(js.assign(js.target_ident(&acc), next)));
            },
        );
        js.ident(&acc)
    }

    fn emit_fused_for_each(
        &self,
        chain: &Chain<'_>,
        item_param: &Param,
        body: &Expression,
    ) -> JsExpression<'a> {
        self.emit_fused_loop(
            chain,
            || {},
            |item, _| {
                self.bind_fusion_param(item_param, item);
                self.expression_into(body, &Dest::Discard);
            },
        );
        self.js.undefined()
    }

    fn emit_fused_predicate(
        &self,
        chain: &Chain<'_>,
        item_param: &Param,
        body: &Expression,
        is_any: bool,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let result = self.temp("found");
        self.emit_fused_loop(
            chain,
            || {
                self.push(js.let_decl(&result, None, Some(js.bool(!is_any)), false));
            },
            |item, label| {
                self.bind_fusion_param(item_param, item);
                let pred = self.compile_expr(body);
                let trigger = if is_any { pred } else { js.not(pred) };
                self.push(js.if_stmt(
                    trigger,
                    vec![
                        js.expr_stmt(js.assign(js.target_ident(&result), js.bool(is_any))),
                        js.break_stmt(Some(label)),
                    ],
                    None,
                ));
            },
        );
        js.ident(&result)
    }

    fn emit_fused_find(
        &self,
        chain: &Chain<'_>,
        item_param: &Param,
        body: &Expression,
        output: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let found = self.temp("found");
        self.emit_fused_loop(
            chain,
            || {
                self.push(js.let_decl(
                    &found,
                    Some(self.compile_type(output)),
                    Some(js.null()),
                    false,
                ));
            },
            |item, label| {
                let saved = match &item {
                    JsExpression::Identifier(id) => id.name.to_string(),
                    _ => self.spill("item", item, &chain.item_ty),
                };
                self.bind_fusion_param(item_param, js.ident(&saved));
                let pred = self.compile_expr(body);
                self.push(js.if_stmt(
                    pred,
                    vec![
                        js.expr_stmt(js.assign(js.target_ident(&found), js.ident(&saved))),
                        js.break_stmt(Some(label)),
                    ],
                    None,
                ));
            },
        );
        js.ident(&found)
    }

    fn emit_fused_count(
        &self,
        chain: &Chain<'_>,
        step: StepKind,
        output: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let count = self.temp("count");
        let (zero, one) = match step {
            StepKind::Number => (js.number(0.0), js.number(1.0)),
            StepKind::Bigint => (js.bigint("0"), js.bigint("1")),
        };
        self.emit_fused_loop(
            chain,
            || {
                self.push(js.let_decl(&count, Some(self.compile_type(output)), Some(zero), false));
            },
            |_, _| {
                self.push(js.expr_stmt(js.assign(
                    js.target_ident(&count),
                    js.binary(js.ident(&count), BinaryOperator::Addition, one),
                )));
            },
        );
        js.ident(&count)
    }
}
