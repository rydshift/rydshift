//! Closure expressions.

use oxc_ast::ast::{Expression as JsExpression, Statement};

use super::super::body::Dest;
use super::super::js::Param as JsParam;
use super::super::names::value_case;
use super::super::runtime::dynamic::ClosureMethod;
use super::super::runtime::ordering::TraitMethod;
use super::super::runtime::ordering::TraitRecordMember;
use super::super::runtime::{CharMethod, FutureMethod, RuntimeType, RuntimeValue, StrMethod};
use super::super::{TsCodegen, index_number};
use crate::codegen::traits::Codegen;
use crate::ir::call::{MethodArguments, Proof, StdTraitMethodName, TraitMethodId};
use crate::ir::expression::{CallReceiver, Capture, ClosureKind, Expression};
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
                | StdTraitMethodName::FromStr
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

    /// A closure. What it takes by value it keeps in a binding of its own, made where it is
    /// made; one with drop glue with the flag that says it still holds it, and the closure
    /// carries the drop its owner runs. One whose clone copies what it took is made by a
    /// function of what it took, which its clone calls again with clones of that.
    pub(crate) fn closure(
        &self,
        closure: Closure<'_>,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let Closure {
            kind,
            params,
            body,
            captures,
            clone,
        } = closure;
        let clone = clone.filter(|proofs| proofs.len() == captures.len());
        let mut owned = Vec::new();
        // Each value the closure takes is its own from here on: a copy, or what was moved in.
        let mut taken = Vec::new();
        // The bindings of what it took, and the flags of what it owns.
        let mut bindings = Vec::new();
        let mut flags = Vec::new();
        for capture in captures {
            let ty = capture.value.ty.clone();
            let declared = self.body.get().and_then(|body| body.local(capture.local));
            let mutable = declared.is_some_and(|declared| declared.mutable);
            let hint = declared.map_or_else(
                || "captured".to_string(),
                |declared| value_case(&declared.name),
            );
            let outer = self.local_name(capture.local);
            // What has a destructor is the closure's to drop, under a live flag of its own. A
            // whole local is moved in, its own flag cleared; a part is moved out of its local
            // as any move of a part is.
            let has_glue = self.needs_drop(&ty);
            let value = match outer.as_deref().filter(|_| has_glue) {
                Some(outer) => js.ident(outer),
                None => self.compile_expr(&capture.value),
            };
            let captured = self.temp(&hint);
            bindings.push(TakenBinding {
                name: captured.clone(),
                ty: ty.clone(),
                value,
                mutable,
            });
            let whole = outer.is_some();
            taken.push((capture.local, outer, captured.clone()));
            if !has_glue {
                continue;
            }
            let flag = self.temp("owned");
            flags.push(js.let_decl(&flag, None, Some(js.bool(true)), false));
            if whole {
                self.clear_drop_flag(capture.local, span);
            }
            let outer_flag = self
                .drop_flags
                .borrow_mut()
                .insert(capture.local, flag.clone());
            owned.push(OwnedCapture {
                local: capture.local,
                ty,
                outer_flag,
                captured,
                flag,
            });
        }
        for (local, _, captured) in &taken {
            self.locals.borrow_mut().insert(*local, captured.clone());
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
        let function = if owned.is_empty() || kind == ClosureKind::Coroutine {
            function
        } else {
            js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::Owning.as_str()),
                [
                    function,
                    js.arrow(Vec::new(), Some(js.ty_void()), owned_drops()),
                ],
            )
        };
        // Outside the closure the locals are the enclosing function's again.
        for (local, outer, _) in taken {
            let mut locals = self.locals.borrow_mut();
            match outer {
                Some(outer) => locals.insert(local, outer),
                None => locals.remove(&local),
            };
        }
        for capture in &owned {
            let mut flags = self.drop_flags.borrow_mut();
            match &capture.outer_flag {
                Some(flag) => flags.insert(capture.local, flag.clone()),
                None => flags.remove(&capture.local),
            };
        }
        match clone {
            Some(proofs) => self.cloneable_closure(function, bindings, flags, proofs, ty, span),
            None => {
                for binding in bindings {
                    self.push(js.let_decl(
                        &binding.name,
                        Some(self.compile_type(&binding.ty)),
                        Some(binding.value),
                        !binding.mutable,
                    ));
                }
                for flag in flags {
                    self.push(flag);
                }
                function
            }
        }
    }

    /// A closure made by a function of what it took, `make`, which its clone calls again with
    /// clones of what it holds then, made by `proofs` as the parts of a tuple are.
    fn cloneable_closure(
        &self,
        function: JsExpression<'a>,
        bindings: Vec<TakenBinding<'a>>,
        flags: Vec<Statement<'a>>,
        proofs: &[Proof],
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let make = self.temp("make");
        let parts: Vec<Type> = bindings.iter().map(|binding| binding.ty.clone()).collect();
        let tuple = Type::Tuple(parts.clone());
        let records: Option<Vec<_>> = proofs
            .iter()
            .map(|proof| self.trait_record(proof, span))
            .collect();
        // A record that cannot be made has been reported where it was asked for.
        let Some(records) = records else {
            return js.undefined();
        };
        let drops = parts.iter().map(|part| {
            self.drop_function(part, span)
                .unwrap_or_else(|| js.undefined())
        });
        let made = self.temp("made");
        let cloned = js.call(
            js.member(
                js.call_typed(
                    self.runtime_member(RuntimeValue::Tuple, TraitRecordMember::Clone.as_str()),
                    vec![self.compile_type(&tuple)],
                    [js.array(records), js.array(drops)],
                ),
                TraitMethod::Clone.as_str(),
            ),
            [js.array(bindings.iter().map(|binding| js.ident(&binding.name)))],
        );
        let again = js.call(
            js.ident(&make),
            (0..bindings.len())
                .map(|index| js.index(js.ident(&made), js.number(index_number(index)))),
        );
        let clone_thunk = js.arrow(
            Vec::new(),
            Some(self.compile_type(ty)),
            vec![
                js.let_decl(&made, Some(self.compile_type(&tuple)), Some(cloned), true),
                js.ret(Some(again)),
            ],
        );
        let mut statements = flags;
        statements.push(js.ret(Some(js.call(
            self.runtime_member(RuntimeValue::Closure, ClosureMethod::Remade.as_str()),
            [function, clone_thunk],
        ))));
        let params = bindings
            .iter()
            .map(|binding| JsParam {
                name: binding.name.clone(),
                ty: Some(self.compile_type(&binding.ty)),
                optional: false,
            })
            .collect();
        self.push(js.let_decl(
            &make,
            None,
            Some(js.arrow(params, Some(self.compile_type(ty)), statements)),
            true,
        ));
        js.call(
            js.ident(&make),
            bindings.into_iter().map(|binding| binding.value),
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
            self.push(self.cleanup(vec![js.expr_stmt(call)], finalizer));
            return js.undefined();
        }
        let slot = self.temp("v");
        self.push(js.let_decl(&slot, Some(self.compile_type(output)), None, false));
        let store = js.expr_stmt(js.assign(js.target_ident(&slot), call));
        self.push(self.cleanup(vec![store], finalizer));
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
        let statements =
            self.bind_parameters(params, || {}, || self.expression_into(body, &Dest::Return));
        let statements = if finally.is_empty() {
            statements
        } else {
            vec![self.cleanup(statements, finally)]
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

/// What `closure` is made of.
pub(crate) struct Closure<'ir> {
    pub kind: ClosureKind,
    pub params: &'ir [Param],
    pub body: &'ir Expression,
    pub captures: &'ir [Capture],
    pub clone: Option<&'ir [Proof]>,
}

/// The binding a closure keeps a value it took under, and what it starts as.
struct TakenBinding<'a> {
    name: String,
    ty: Type,
    value: JsExpression<'a>,
    mutable: bool,
}

/// A value with a destructor a closure took, and the bindings the closure keeps it under.
struct OwnedCapture {
    local: LocalId,
    ty: Type,
    /// The live flag the enclosing function knows the local by.
    outer_flag: Option<String>,
    /// The closure's own binding of the value, and the flag that says it still holds it.
    captured: String,
    flag: String,
}
