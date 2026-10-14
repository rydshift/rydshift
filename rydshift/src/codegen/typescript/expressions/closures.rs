//! Closure expressions.

use oxc_ast::ast::{Expression as JsExpression, Statement};

use super::super::TsCodegen;
use super::super::body::Dest;
use super::super::js::Param as JsParam;
use super::super::names::value_case;
use super::super::runtime::dynamic::ClosureMethod;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::{CharMethod, FutureMethod, RuntimeType, RuntimeValue, StrMethod};
use crate::codegen::traits::Codegen;
use crate::ir::call::{MethodArguments, Proof, StdTraitMethodName, TraitMethodId};
use crate::ir::expression::{CallReceiver, ClosureKind, Expression};
use crate::ir::item::Param;
use crate::ir::std_item::StdItem;
use crate::ir::std_item::num::NumFunction;
use crate::ir::std_item::string::StringFunction;
use crate::ir::symbol::{LocalId, SpanId};
use crate::ir::types::Type;

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn trait_function(
        &self,
        method: &TraitMethodId,
        proof: &Proof,
        own: &MethodArguments,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let Type::Function { params, output, .. } = ty else {
            return self.rejected(
                span,
                "rydshift: trait function value without a function type",
            );
        };
        let member = match method {
            TraitMethodId::User(symbol) => match self.krate.symbols.get(*symbol) {
                Some(symbol) => value_case(&symbol.name),
                None => return self.rejected(span, "rydshift: trait method without its name"),
            },
            TraitMethodId::Std(method) => match method.method {
                StdTraitMethodName::From => TraitMethod::From.as_str().to_string(),
                StdTraitMethodName::Into
                | StdTraitMethodName::Deref
                | StdTraitMethodName::IntoIterator
                | StdTraitMethodName::FromIterator
                | StdTraitMethodName::Index
                | StdTraitMethodName::Hash
                | StdTraitMethodName::Format(_) => {
                    return self
                        .rejected(span, "rydshift: this trait function value is not generated");
                }
            },
        };
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        let parameters: Vec<_> = params
            .iter()
            .enumerate()
            .map(|(index, ty)| JsParam {
                name: format!("argument{index}"),
                ty: Some(self.compile_type(ty)),
                optional: false,
            })
            .collect();
        let mut arguments: Vec<_> = parameters
            .iter()
            .map(|parameter| self.js.ident(&parameter.name))
            .collect();
        if let TraitMethodId::User(symbol) = method {
            arguments.extend(self.method_generic_arguments(
                proof.trait_ref.trait_id,
                *symbol,
                &own.const_arguments,
                &own.proofs,
                &own.type_arguments,
                span,
            ));
        }
        let value = self.js.call(self.js.member(record, &member), arguments);
        self.js.arrow(
            parameters,
            Some(self.compile_type(output)),
            vec![self.js.ret(Some(value))],
        )
    }

    pub(crate) fn std_function(&self, item: StdItem, ty: &Type, span: SpanId) -> JsExpression<'a> {
        let Type::Function { params, output, .. } = ty else {
            return self.rejected(
                span,
                "rydshift: standard function value without a function type",
            );
        };
        let names: Vec<String> = params.iter().map(|_| self.temp("argument")).collect();
        let arguments = || names.iter().map(|name| self.js.ident(name));
        let value = match (item, params.as_slice(), names.as_slice()) {
            // A numeric method takes what its function type says, `self` first.
            (StdItem::Num(NumFunction::Method(numeric, method)), _, _) => self
                .js
                .call(self.numeric_member(numeric, method), arguments()),
            (_, [input], [name]) => {
                let input_ty = input.peel_references();
                if item == StdItem::String(StringFunction::ToString) && input_ty == &Type::Str {
                    self.js.ident(name)
                } else if item == StdItem::String(StringFunction::Trim) && input_ty == &Type::Str {
                    self.js.call(
                        self.runtime_member(RuntimeValue::Str, StrMethod::Trim.as_str()),
                        [self.js.ident(name)],
                    )
                } else if item == StdItem::String(StringFunction::Len) && input_ty == &Type::Str {
                    self.js.call(
                        self.runtime_member(RuntimeValue::Str, StrMethod::Len.as_str()),
                        [self.js.ident(name)],
                    )
                } else if let (StdItem::Char(function), Type::Char) = (item, input_ty) {
                    self.js.call(
                        self.runtime_member(RuntimeValue::Char, CharMethod::of(function).as_str()),
                        [self.js.ident(name)],
                    )
                } else {
                    return self.rejected(
                        span,
                        "rydshift: this standard function value is not generated",
                    );
                }
            }
            _ => {
                return self.rejected(
                    span,
                    "rydshift: this standard function value is not generated",
                );
            }
        };
        let parameters = params
            .iter()
            .zip(&names)
            .map(|(param, name)| JsParam {
                name: name.clone(),
                ty: Some(self.compile_type(param)),
                optional: false,
            })
            .collect();
        self.js.arrow(
            parameters,
            Some(self.compile_type(output)),
            vec![self.js.ret(Some(value))],
        )
    }

    /// A closure. One that takes locals with drop glue by value owns them from here on: it
    /// keeps each in a binding of its own, with the flag that says it still holds it, and
    /// carries the drop its owner runs.
    pub(crate) fn closure(
        &self,
        kind: ClosureKind,
        params: &[Param],
        body: &Expression,
        captures: &[LocalId],
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let mut owned = Vec::new();
        for local in captures {
            let Some(ty) = self
                .body
                .get()
                .and_then(|body| body.local(*local))
                .map(|declared| declared.ty.clone())
                .filter(|ty| self.needs_drop(ty))
            else {
                continue;
            };
            let Some(outer) = self.local_name(*local) else {
                continue;
            };
            let captured = self.spill("captured", js.ident(&outer), &ty);
            let flag = self.temp("owned");
            self.push(js.let_decl(&flag, None, Some(js.bool(true)), false));
            self.clear_drop_flag(*local, span);
            let outer_flag = self.drop_flags.borrow_mut().insert(*local, flag.clone());
            self.locals.borrow_mut().insert(*local, captured.clone());
            owned.push(OwnedCapture {
                local: *local,
                ty,
                outer,
                outer_flag,
                captured,
                flag,
            });
        }
        // What the closure still holds of what it took, dropped in the order it took them.
        let owned_drops = || -> Vec<Statement<'a>> {
            owned
                .iter()
                .filter_map(|capture| {
                    let drop = self.drop_call(&capture.ty, js.ident(&capture.captured))?;
                    Some(js.if_stmt(js.ident(&capture.flag), vec![drop], None))
                })
                .collect()
        };
        // An async block drops what it took when its body is over, after the body's own
        // locals. One that is never polled drops it when the future is dropped.
        let function = match kind {
            ClosureKind::Function => self.closure_function(kind, params, body, Vec::new()),
            ClosureKind::Coroutine => {
                let generator = self.closure_function(kind, params, body, owned_drops());
                let mut arguments = vec![generator];
                if !owned.is_empty() {
                    arguments.push(js.arrow(Vec::new(), Some(js.ty_void()), owned_drops()));
                }
                js.call(
                    self.runtime_member(RuntimeValue::Future, FutureMethod::FromCoroutine.as_str()),
                    arguments,
                )
            }
        };
        // Outside the closure the locals are the enclosing function's again.
        for capture in &owned {
            self.locals
                .borrow_mut()
                .insert(capture.local, capture.outer.clone());
            let mut flags = self.drop_flags.borrow_mut();
            match &capture.outer_flag {
                Some(flag) => flags.insert(capture.local, flag.clone()),
                None => flags.remove(&capture.local),
            };
        }
        if owned.is_empty() || kind == ClosureKind::Coroutine {
            return function;
        }
        js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::Owning.as_str()),
            [
                function,
                js.arrow(Vec::new(), Some(js.ty_void()), owned_drops()),
            ],
        )
    }

    /// A call of a callable value. One that consumes a closure which owns captured values
    /// drops what the closure still holds when the call ends, however it ends.
    pub(crate) fn call_value(
        &self,
        callee: &Expression,
        arguments: &[Expression],
        receiver: CallReceiver,
        output: &Type,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let called = self.compile_expr(callee);
        let arguments: Vec<&Expression> = arguments.iter().collect();
        if receiver == CallReceiver::Borrowed || !self.needs_drop(&callee.ty) {
            return js.call(called, self.operands(&arguments));
        }
        let name = self.spill("once", called, &callee.ty);
        let values = self.operands(&arguments);
        let call = js.call(js.ident(&name), values);
        let finalizer: Vec<_> = self
            .drop_call(&callee.ty, js.ident(&name))
            .into_iter()
            .collect();
        if matches!(output, Type::Unit | Type::Never) {
            self.push(js.try_finally(vec![js.expr_stmt(call)], finalizer));
            return js.undefined();
        }
        let slot = self.temp("v");
        self.push(js.let_decl(&slot, Some(self.compile_type(output)), None, false));
        let store = js.expr_stmt(js.assign(js.target_ident(&slot), call));
        self.push(js.try_finally(vec![store], finalizer));
        js.ident(&slot)
    }

    /// The function a closure is, or the generator an async block runs as. `finally` is what
    /// the body does last however it ends.
    fn closure_function(
        &self,
        kind: ClosureKind,
        params: &[Param],
        body: &Expression,
        finally: Vec<Statement<'a>>,
    ) -> JsExpression<'a> {
        let emitted: Vec<JsParam<'a>> = params
            .iter()
            .map(|param| {
                let wanted = self
                    .body
                    .get()
                    .and_then(|body| body.local(param.local))
                    .map_or_else(|| "parameter".to_string(), |local| value_case(&local.name));
                JsParam {
                    name: self.bind_local(param.local, &wanted),
                    ty: Some(self.compile_type(&param.ty)),
                    optional: false,
                }
            })
            .collect();
        let flags = self.parameter_flags(params);
        let statements = self.collect(|| {
            for (declared, emitted) in params.iter().zip(&emitted) {
                if let Some(pattern) = &declared.pattern {
                    self.bind_pattern_value(pattern, self.js.ident(&emitted.name));
                }
            }
            self.expression_into(body, &Dest::Return);
        });
        let statements = self.dropping_parameters(params, flags, statements);
        let statements = if finally.is_empty() {
            statements
        } else {
            vec![self.js.try_finally(statements, finally)]
        };
        let output = match &body.ty {
            Type::Never => self.js.ty_never(),
            ty => self.compile_type(ty),
        };
        match kind {
            ClosureKind::Function => self.js.arrow(emitted, Some(output), statements),
            ClosureKind::Coroutine => {
                let generator_type = self.js.ty_ref(
                    "Generator",
                    vec![
                        self.js.ty_undefined(),
                        output,
                        self.runtime_type(RuntimeType::Context),
                    ],
                );
                self.js
                    .generator_expr(emitted, Some(generator_type), statements)
            }
        }
    }
}

/// A local a closure took by value, and the bindings the closure keeps it under.
struct OwnedCapture {
    local: LocalId,
    ty: Type,
    /// The name and the live flag the enclosing function knows the local by.
    outer: String,
    outer_flag: Option<String>,
    /// The closure's own binding of the value, and the flag that says it still holds it.
    captured: String,
    flag: String,
}
