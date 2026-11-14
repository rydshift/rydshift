//! Closure expressions.

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::call::{MethodArguments, Proof};
use rydshift_ir::expression::{CallReceiver, Capture, ClosureKind, Expression};
use rydshift_ir::item::Param;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{CallerLocation, LocalId, SpanId, StdPanicSite, SymbolId};
use rydshift_ir::types::Type;

use super::super::body::Dest;
use super::super::host::functions::plain_function;
use super::super::js::Param as JsParam;
use super::super::names::value_case;
use super::super::runtime::dynamic::ClosureMethod;
use super::super::runtime::javascript::ReferenceField;
use super::super::runtime::methods::FutureMethod;
use super::super::runtime::trait_records::TraitMethod;
use super::super::runtime::trait_records::TraitRecordMember;
use super::super::runtime::{RuntimeType, RuntimeValue};
use super::super::{TsCodegen, index_number};
use super::trait_calls::OwnArguments;

/// A method of a trait as a value, and where it reports a panic where it tracks its caller.
pub(crate) struct TraitFunctionValue<'value> {
    pub method: SymbolId,
    pub proof: &'value Proof,
    pub own: &'value MethodArguments,
    pub caller: Option<CallerLocation>,
}

impl<'a> TsCodegen<'_, 'a> {
    pub(crate) fn trait_function(
        &self,
        value: TraitFunctionValue<'_>,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let TraitFunctionValue {
            method,
            proof,
            own,
            caller,
        } = value;
        let Type::Function { params, output, .. } = ty else {
            return self.rejected(
                span,
                "rydshift: trait function value without a function type",
            );
        };
        let member = match self.krate.symbols.get(method) {
            Some(symbol) => value_case(&symbol.name),
            None => return self.rejected(span, "rydshift: trait method without its name"),
        };
        let Some(record) = self.trait_record(proof, span) else {
            return self.js.undefined();
        };
        let mut parameters: Vec<_> = params
            .iter()
            .enumerate()
            .map(|(index, ty)| JsParam {
                name: format!("argument{index}"),
                ty: Some(self.compile_type(ty)),
                optional: false,
            })
            .collect();
        if caller == Some(CallerLocation::Handed) {
            let mut call_site = self.caller_param();
            call_site.name = "callSite".to_owned();
            parameters.push(call_site);
            parameters.push(self.caller_param());
        }
        let mut arguments: Vec<_> = parameters
            .iter()
            .take(params.len())
            .map(|parameter| self.js.ident(&parameter.name))
            .collect();
        arguments.extend(self.method_generic_arguments(
            proof.trait_ref.trait_id,
            method,
            OwnArguments {
                const_arguments: &own.const_arguments,
                proofs: &own.proofs,
                layouts: own.layouts,
                // Where the value's use says a method that tracks its caller reports a panic.
                caller,
                type_arguments: &own.type_arguments,
            },
            span,
        ));
        let value = self.js.call(self.js.member(record, &member), arguments);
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
        let tracks = matches!(ty, Type::Function { caller, .. } if caller.tracks());
        let function = match kind {
            ClosureKind::Function | ClosureKind::StandardFunction => {
                self.closure_function(kind, params, body, Vec::new(), tracks)
            }
            ClosureKind::Coroutine { .. } => {
                let generator = self.closure_function(kind, params, body, owned_drops(), false);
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
        let function = if owned.is_empty() || matches!(kind, ClosureKind::Coroutine { .. }) {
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
                // A function of the standard library made a value in code of no type parameters
                // is the module's constant, which it registers, so that a worker's message can
                // name it.
                if kind == ClosureKind::StandardFunction
                    && self
                        .item
                        .get()
                        .is_some_and(|item| plain_function(self.index, item))
                {
                    return self.hoisted_pointer(function, span);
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
        let drops = parts
            .iter()
            .map(|part| self.drop_function(part).unwrap_or_else(|| js.undefined()));
        let made = self.temp("made");
        let cloned = js.call(
            js.member(
                js.call_typed(
                    self.runtime_member(RuntimeValue::Tuple, TraitRecordMember::Clone.as_str()),
                    vec![self.compile_type(&tuple)],
                    [
                        js.array(records),
                        js.array(drops),
                        self.std_location(StdPanicSite::Library(LibrarySite::ClosureCloneCapture)),
                    ],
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
        callers: (Option<CallerLocation>, Option<CallerLocation>),
        output: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let called = self.compile_expr(callee);
        // A mutable reference to a callable type parameter can be either the callable object
        // itself or a `Ref` when the caller's place must be replaceable, and one to any other
        // boxed place is its `Ref`. Read through it before invoking it so a preceding
        // `*function = other` is observed.
        let called = match &callee.ty {
            ty if self.generic_reference(ty) => {
                js.call(self.runtime(RuntimeValue::Deref), [called])
            }
            Type::Reference {
                mutable: true,
                pointee,
            } if self.reference_is_boxed(pointee) => {
                js.member(called, ReferenceField::Value.as_str())
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Slice(_)
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Host(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. } => called,
        };
        let arguments: Vec<&Expression> = arguments.iter().collect();
        // What may be a `#[track_caller]` closure is handed the locations the driver gives.
        let located = |mut values: Vec<JsExpression<'a>>| {
            if callers.0.is_some() {
                values.extend(self.handed_caller(callers.0, span));
                values.extend(self.handed_caller(callers.1, span));
            }
            values
        };
        if receiver == CallReceiver::Borrowed || !self.needs_drop(&callee.ty) {
            return js.call(called, located(self.operands(&arguments)));
        }
        let name = self.spill("once", called, &callee.ty);
        let values = located(self.operands(&arguments));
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
        tracks: bool,
    ) -> JsExpression<'a> {
        let mut emitted: Vec<JsParam<'a>> = params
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
        if tracks {
            emitted.push(self.caller_param());
            let mut trait_caller = self.caller_param();
            trait_caller.name = "traitCaller".to_owned();
            emitted.push(trait_caller);
        }
        // A `#[track_caller]` async body's caller is where the poll resuming it was called; a
        // closure's is its own.
        let resumed = matches!(kind, ClosureKind::Coroutine { caller } if caller.tracks());
        let outer = self.resumed_caller.replace(resumed);
        let statements = self.bind_parameters(params, || self.expression_into(body, &Dest::Return));
        self.resumed_caller.set(outer);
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
            ClosureKind::Function | ClosureKind::StandardFunction => {
                self.js.arrow(emitted, Some(output), statements)
            }
            ClosureKind::Coroutine { .. } => {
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
