//! A closure a worker's message may hold. It is made by a function of what it captured, which
//! the module registers under the place's key with the codec of those captures, so a message
//! carries the key and the captures, and the other side makes the closure again by the same
//! function. Each closure it makes is marked with the key and what it was handed, as is each
//! clone of one, which that function makes too. One written in generic code is made by a
//! function of its own where it is written, under the key of the place and of the instance the
//! code runs as, and the module registers that function once for each instance.

use rydshift_ir::types::Tys;
use std::collections::HashMap;

use oxc_ast::ast::{BinaryOperator, Expression as JsExpression};
use oxc_span::SPAN;
use rydshift_ir::coercion::CoercionKind;
use rydshift_ir::expression::{ClosureKind, Expression, ExpressionKind};
use rydshift_ir::generics::GenericParamKind;
use rydshift_ir::host::web::workers::{ClosureInstances, EnclosingInstance};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::host::functions::plain_function;
use super::super::super::js::Param as JsParam;
use super::super::super::names::value_case;
use super::super::super::runtime::island_iterators::IslandIterator;
use super::super::coercions::copies::place_key;
use super::Closure;

/// Where a closure a worker's message may hold is made, and under what key.
#[derive(Clone, Copy)]
pub(crate) enum Crossing<'ir> {
    /// In code of no type parameters: by a function of the module's, under the place's key.
    Plain,
    /// In generic code: by a function of its own, under the key of the place and of the
    /// instance the code runs as.
    Instanced(&'ir ClosureInstances),
    /// The function the module registers for `instance`, written where the enclosing
    /// function's type parameters are bound to it.
    Registered(&'ir EnclosingInstance),
    /// What makes it at whatever instance the enclosing function's type parameters are bound
    /// to: the key it is registered under there, and the function that makes it, which a crate
    /// that links this one registers for the instances it makes.
    Exported(&'ir ClosureInstances),
}

/// What the module's function that makes a closure hands it: each capture's value by its local,
/// the function itself, which a clone calls again, and the names of what it shares rather than
/// owns, which a clone hands on as they are.
pub(crate) struct ClosureSupply {
    span: SpanId,
    params: HashMap<LocalId, String>,
    remake: String,
    shared: Vec<String>,
}

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// How `closure`, written at `span`, is made where a worker's message may hold it: by a
    /// function of the module's in code of no type parameters, and by one of its own in
    /// generic code the driver found the instances of.
    pub(super) fn crossing(&self, closure: &Closure<'_>, span: SpanId) -> Option<Crossing<'ir>> {
        let crosses = matches!(
            closure.kind,
            ClosureKind::Function | ClosureKind::AsyncFunction
        ) && self.krate.crossing_closures.contains(&span)
            && self
                .closure_supply
                .borrow()
                .as_ref()
                .is_none_or(|supply| supply.span != span);
        if !crosses {
            return None;
        }
        let item = self.item.get()?;
        if plain_function(self.index, item) {
            return Some(Crossing::Plain);
        }
        self.krate
            .closure_instances
            .iter()
            .find(|instances| instances.span == span)
            .map(Crossing::Instanced)
    }

    /// The value the module's function that makes the closure being made hands what it took
    /// into `local`, where it is that function that makes it.
    pub(super) fn supplied(&self, local: LocalId) -> Option<String> {
        self.closure_supply
            .borrow()
            .as_ref()
            .and_then(|supply| supply.params.get(&local).cloned())
    }

    /// The module's function that makes the closure written at `span` and what it shares, where
    /// that function makes it.
    pub(super) fn remaking(&self, span: SpanId) -> Option<(String, Vec<String>)> {
        self.closure_supply
            .borrow()
            .as_ref()
            .filter(|supply| supply.span == span)
            .map(|supply| (supply.remake.clone(), supply.shared.clone()))
    }

    /// `closure` made by its module's function, handed what it captures where it is made: what
    /// it takes by value, as a closure takes it, what it reads of parts of locals, and the whole
    /// locals it borrows.
    pub(crate) fn crossing_closure(
        &self,
        closure: Closure<'_>,
        ty: &Type,
        span: SpanId,
        crossing: Crossing<'ir>,
    ) -> JsExpression<'a> {
        let js = &self.js;
        // What the function is handed is written only where the closure is made.
        let made_here = !matches!(crossing, Crossing::Registered(_) | Crossing::Exported(_));
        let mut values = Vec::new();
        let mut params = HashMap::new();
        let mut signature = Vec::new();
        let mut types = Vec::new();
        let mut shared = Vec::new();
        for capture in closure.captures {
            let ty = capture.value.ty.clone();
            let outer = self.local_name(capture.local);
            let has_glue = self.needs_drop(&ty);
            if made_here {
                values.push(match outer.as_deref().filter(|_| has_glue) {
                    Some(outer) => {
                        let moved = self.captured_whole(outer, &capture.value);
                        self.clear_drop_flag(capture.local, span);
                        moved
                    }
                    None => self.compile_expr(&capture.value),
                });
            }
            let param = self.temp(&self.capture_hint(capture.local, "captured"));
            params.insert(capture.local, param.clone());
            signature.push(param);
            types.push(ty);
        }
        for capture in closure.lent {
            if made_here {
                values.push(self.compile_expr(&capture.value));
            }
            let param = self.temp(&self.capture_hint(capture.local, "lent"));
            params.insert(capture.local, param.clone());
            shared.push(param.clone());
            signature.push(param);
            types.push(capture.value.ty.clone());
        }
        // A whole local it borrows is named by the closure's body as it is, so the function is
        // handed it under the name it has here.
        for local in closure.borrowed {
            let (Some(name), Some(declared)) = (
                self.local_name(*local),
                self.body.get().and_then(|body| body.local(*local)),
            ) else {
                return self.rejected(
                    span,
                    "rydshift: a closure borrows a local this body does not declare",
                );
            };
            values.push(js.ident(&name));
            shared.push(name.clone());
            signature.push(name);
            types.push(declared.ty.clone());
        }
        let factory = match crossing {
            // Module-level, named by the place, as no name of the program's can be.
            Crossing::Plain => format!("closureOf${}_{}", span.krate.0, span.index),
            Crossing::Instanced(_) | Crossing::Registered(_) | Crossing::Exported(_) => {
                self.temp("closureOf")
            }
        };
        let previous = self.closure_supply.replace(Some(ClosureSupply {
            span,
            params,
            remake: factory.clone(),
            shared,
        }));
        let mut made = None;
        let statements = self.collect(|| {
            made = Some(self.closure(closure, ty, span));
        });
        self.closure_supply.replace(previous);
        let Some(made) = made else {
            return js.undefined();
        };
        let mut body = statements;
        body.push(js.ret(Some(js.call(
            self.island_iterator(IslandIterator::ClosureMade),
            [
                self.closure_key(crossing, span),
                js.array(signature.iter().map(|name| js.ident(name))),
                made,
            ],
        ))));
        let factory_params = signature
            .iter()
            .zip(&types)
            .map(|(name, ty)| JsParam {
                name: name.clone(),
                ty: Some(self.compile_type(ty)),
                optional: false,
            })
            .collect();
        let factory_made = js.let_decl(
            &factory,
            None,
            Some(js.arrow(factory_params, Some(self.compile_type(ty)), body)),
            true,
        );
        let registered = |wire: JsExpression<'a>| {
            js.call(
                self.island_iterator(IslandIterator::RegisterClosure),
                [self.closure_key(crossing, span), wire, js.ident(&factory)],
            )
        };
        match crossing {
            Crossing::Plain => {
                let registration = js.expr_stmt(registered(self.message_wire(
                    &Type::Tuple(Tys::new(types)),
                    &[],
                    span,
                )));
                let mut registrations = self.object_registrations.borrow_mut();
                registrations.push(factory_made);
                registrations.push(registration);
                drop(registrations);
                js.call(js.ident(&factory), values)
            }
            Crossing::Instanced(_) => {
                self.push(factory_made);
                js.call(js.ident(&factory), values)
            }
            Crossing::Exported(_) => {
                self.push(factory_made);
                js.array([self.closure_key(crossing, span), js.ident(&factory)])
            }
            // What it captures crosses as its types at the instance.
            Crossing::Registered(instance) => {
                self.push(factory_made);
                let captured = Type::Tuple(
                    types
                        .iter()
                        .map(|ty| self.at_instance(ty, instance))
                        .collect(),
                );
                // The factory is typed by the generic function's parameters, which this instance
                // fixes: the codec is of what they are here.
                registered(JsExpression::new_ts_as_expression(
                    SPAN,
                    self.message_wire(&captured, &[], span),
                    js.ty_never(),
                    js,
                ))
            }
        }
    }

    /// The key the closure written at `span` is registered and marked under.
    fn closure_key(&self, crossing: Crossing<'ir>, span: SpanId) -> JsExpression<'a> {
        let js = &self.js;
        let place = place_key(span);
        match crossing {
            Crossing::Plain => js.string(&place),
            Crossing::Instanced(instances) | Crossing::Exported(instances) => js.binary(
                js.string(&format!("{place}:")),
                BinaryOperator::Addition,
                self.instance_place_key(instances.keyed_by, &instances.consts, span),
            ),
            Crossing::Registered(instance) => js.binary(
                js.string(&format!("{place}:")),
                BinaryOperator::Addition,
                self.instance_key(&instance.key, span),
            ),
        }
    }

    /// `ty`, written in the function `instance` calls, at that instance.
    pub(crate) fn at_instance(&self, ty: &Type, instance: &EnclosingInstance) -> Type {
        let rydshift_ir::call::CallItem::Function(symbol) = instance.enclosing.item else {
            return ty.clone();
        };
        let Some(declaration) = self.index.function(symbol) else {
            return ty.clone();
        };
        let parameters: Vec<_> = declaration
            .parent_generics
            .into_iter()
            .flat_map(|generics| &generics.params)
            .chain(&declaration.function.generics.params)
            .filter(|param| matches!(param.kind, GenericParamKind::Type))
            .collect();
        ty.with_parameters(&|parameter| {
            parameters
                .iter()
                .position(|param| param.id == *parameter)
                .and_then(|position| instance.enclosing.type_arguments.get(position))
                .cloned()
        })
    }

    /// The local named `outer`, which a closure takes whole by `value`: where pointers to the
    /// local go on pointing at its place, what it takes is of objects of its own.
    pub(super) fn captured_whole(&self, outer: &str, value: &Expression) -> JsExpression<'a> {
        let held = self.js.ident(outer);
        match &value.kind {
            ExpressionKind::Coerce {
                kind: CoercionKind::Relocated(storage),
                ..
            } => self.relocated(held, storage, value.span),
            _ => held,
        }
    }

    /// The name a binding of what `local` holds starts from.
    fn capture_hint(&self, local: LocalId, otherwise: &str) -> String {
        self.body
            .get()
            .and_then(|body| body.local(local))
            .map_or_else(
                || otherwise.to_string(),
                |declared| value_case(&declared.name),
            )
    }
}
