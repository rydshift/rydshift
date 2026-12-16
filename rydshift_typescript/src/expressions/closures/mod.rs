//! Closure expressions.

mod called;
mod crossing;
mod taken;
mod trait_functions;

pub(crate) use crossing::{ClosureSupply, Crossing};
pub(crate) use trait_functions::TraitFunctionValue;

use oxc_ast::ast::{Expression as JsExpression, Statement};
use rydshift_ir::call::Proof;
use rydshift_ir::expression::{Capture, ClosureKind, Expression};
use rydshift_ir::item::Param;
use rydshift_ir::std_sites::LibrarySite;
use rydshift_ir::symbol::{LocalId, SpanId, StdPanicSite};
use rydshift_ir::types::{Ty, Type, Tys};

use super::super::body::Dest;
use super::super::js::Param as JsParam;
use super::super::locations::TRAIT_CALLER;
use super::super::names::value_case;
use super::super::runtime::RuntimeValue;
use super::super::runtime::dynamic::ClosureMethod;
use super::super::runtime::methods::FutureMethod;
use super::super::runtime::trait_records::TraitMethod;
use super::super::runtime::trait_records::TraitRecordMember;
use super::super::runtime::types::RuntimeType;
use super::super::{TsCodegen, index_number};

impl<'a> TsCodegen<'_, 'a> {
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
        // It is the program's code wherever the runtime is handed it: what crosses into it from
        // the runtime is converted by a crossing of its own.
        self.as_program(|| self.closure_made(closure, ty, span))
    }

    fn closure_made(&self, closure: Closure<'_>, ty: &Type, span: SpanId) -> JsExpression<'a> {
        if let Some(crossing) = self.crossing(&closure, span) {
            return self.crossing_closure(closure, ty, span, crossing);
        }
        let js = &self.js;
        let Closure {
            kind,
            params,
            body,
            captures,
            lent,
            borrowed: _,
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
            // as any move of a part is. Made by its module's function, it is what that is handed.
            let has_glue = self.needs_drop(&ty);
            let supplied = self.supplied(capture.local);
            let value = match (&supplied, outer.as_deref().filter(|_| has_glue)) {
                (Some(param), _) => js.ident(param),
                (None, Some(outer)) => self.captured_whole(outer, &capture.value),
                (None, None) => self.compile_expr(&capture.value),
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
            if whole && supplied.is_none() {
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
        // What it borrows of a part of a local it reads through a binding of its own, which
        // owns nothing.
        for capture in lent {
            let hint = self
                .body
                .get()
                .and_then(|body| body.local(capture.local))
                .map_or_else(|| "lent".to_string(), |declared| value_case(&declared.name));
            let value = match self.supplied(capture.local) {
                Some(param) => js.ident(&param),
                None => self.compile_expr(&capture.value),
            };
            let read = self.temp(&hint);
            // A slice is held as a reference to it is, which may be a mutable one's view.
            let held = if self.resolved_slice_element(&capture.value.ty).is_some() {
                Type::Reference {
                    mutable: false,
                    pointee: Ty::new(capture.value.ty.clone()),
                }
            } else {
                capture.value.ty.clone()
            };
            self.push(js.let_decl(&read, Some(self.compile_type(&held)), Some(value), true));
            taken.push((capture.local, self.local_name(capture.local), read));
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
            ClosureKind::Function | ClosureKind::StandardFunction | ClosureKind::AsyncFunction => {
                self.closure_function(kind, params, body, Vec::new(), tracks, span)
            }
            ClosureKind::Coroutine { .. } => {
                let generator =
                    self.closure_function(kind, params, body, owned_drops(), false, span);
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
        // Marked, so that generic code of another crate's hands it the lines the library calls it
        // from, which code of this crate's hands it itself.
        let function = if tracks {
            js.call(
                self.runtime_member(RuntimeValue::Closure, ClosureMethod::Tracked.as_str()),
                [function],
            )
        } else {
            function
        };
        let function = if owned.is_empty() || matches!(kind, ClosureKind::Coroutine { .. }) {
            function
        } else {
            let owning = if kind == ClosureKind::AsyncFunction {
                ClosureMethod::OwningAsync
            } else {
                ClosureMethod::Owning
            };
            js.call(
                self.runtime_member(RuntimeValue::Closure, owning.as_str()),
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
                // A function of the standard library that is one value is the module's constant,
                // which it registers, so that a worker's message can name it.
                if kind == ClosureKind::StandardFunction {
                    if self.makes_one_value(span) {
                        return self.hoisted_pointer(function, ty, span);
                    }
                    if let Some(values) = self.value_instances_here() {
                        return self.instance_value(values, span, ty, || function);
                    }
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
        let tuple = Type::Tuple(Tys::new(parts.clone()));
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
        // A closure its module's function makes is cloned by that function, which marks the
        // clone as it does the closure, handed what it shares as they are.
        let (remake, shared) = self
            .remaking(span)
            .unwrap_or_else(|| (make.clone(), Vec::new()));
        let again = js.call(
            js.ident(&remake),
            (0..bindings.len())
                .map(|index| js.index(js.ident(&made), js.number(index_number(index))))
                .chain(shared.iter().map(|name| js.ident(name))),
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

    /// The function a closure is, or the generator an async block runs as. `finally` is what
    /// the body does last however it ends.
    fn closure_function(
        &self,
        kind: ClosureKind,
        params: &[Param],
        body: &Expression,
        finally: Vec<Statement<'a>>,
        tracks: bool,
        span: SpanId,
    ) -> JsExpression<'a> {
        // A callable only the standard library calls is handed references as they are held here.
        let handed_by_any = matches!(kind, ClosureKind::Function | ClosureKind::AsyncFunction)
            && !self.standard_callables.borrow().contains(&span);
        let mut taken = Vec::new();
        // What the standard call it is handed to yields: references of it its items, placed.
        let fed = self.fed_items.borrow().clone();
        let mut kept = Vec::new();
        let mut emitted: Vec<JsParam<'a>> = params
            .iter()
            .map(|param| {
                let wanted = self
                    .body
                    .get()
                    .and_then(|body| body.local(param.local))
                    .map_or_else(|| "parameter".to_string(), |local| value_case(&local.name));
                // An addressed reference is handed as its `Ref` or, by code that holds it as the
                // value, as that value, which has no place the back end names.
                if let Type::Reference {
                    mutable: false,
                    pointee,
                } = &param.ty
                    && self.addressed_pointee(pointee)
                {
                    let handed = self.temp("handed");
                    let name = self.bind_local(param.local, &wanted);
                    if fed.as_ref() != Some(&param.ty) {
                        self.taint_addressed(param.local);
                    }
                    kept.push((name, handed.clone(), param.ty.clone()));
                    let ty = self.js.ty_union(vec![
                        self.compile_type(pointee),
                        self.compile_type(&param.ty),
                    ]);
                    return JsParam {
                        name: handed,
                        ty: Some(ty),
                        optional: false,
                    };
                }
                if handed_by_any && self.may_hold_made_reference(&param.ty) {
                    let handed = self.temp("handed");
                    let name = self.bind_local(param.local, &wanted);
                    let value = self.retyped(self.js.ident(&handed), &param.ty);
                    let ty = self.taken_type(&param.ty);
                    let mutable = self
                        .body
                        .get()
                        .and_then(|body| body.local(param.local))
                        .is_some_and(|local| local.mutable);
                    taken.push((param, name, mutable, value));
                    return JsParam {
                        name: handed,
                        ty: Some(ty),
                        optional: false,
                    };
                }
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
            trait_caller.name = TRAIT_CALLER.to_owned();
            emitted.push(trait_caller);
        }
        // A `#[track_caller]` async body's caller is where the poll resuming it was called; a
        // closure's is its own.
        let resumed = matches!(kind, ClosureKind::Coroutine { caller } if caller.tracks());
        let outer = self.resumed_caller.replace(resumed);
        let mut statements = self.collect(|| {
            for (name, handed, ty) in kept {
                let made = self.js.call(
                    self.runtime_member(RuntimeValue::Ptr, "kept"),
                    [self.js.ident(&handed)],
                );
                self.push(
                    self.js
                        .let_decl(&name, Some(self.compile_type(&ty)), Some(made), true),
                );
            }
            for (param, name, mutable, value) in taken {
                let value = self.taken_from_any(value, &param.ty, param.span);
                self.push(self.js.let_decl(
                    &name,
                    Some(self.compile_type(&param.ty)),
                    Some(value),
                    !mutable,
                ));
            }
        });
        // A closure gives an addressed reference it returns as its `Ref`, which the items of an
        // iterator that maps by it are.
        let returns_addressed = self
            .returns_addressed
            .replace(self.addressed_reference(&body.ty));
        statements
            .extend(self.bind_parameters(params, || self.expression_into(body, &Dest::Return)));
        self.returns_addressed.set(returns_addressed);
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
            ClosureKind::Function | ClosureKind::StandardFunction | ClosureKind::AsyncFunction => {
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
#[derive(Clone, Copy)]
pub(crate) struct Closure<'ir> {
    pub kind: ClosureKind,
    pub params: &'ir [Param],
    pub body: &'ir Expression,
    pub captures: &'ir [Capture],
    pub lent: &'ir [Capture],
    pub borrowed: &'ir [LocalId],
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
