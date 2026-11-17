//! A closure a worker's message may hold. It is made by a function of the module's of what it
//! captured, which the module registers under the place's key with the codec of those captures,
//! so a message carries the key and the captures, and the other side makes the closure again by
//! the same function. Each closure it makes is marked with the key and what it was handed, as is
//! each clone of one, which that function makes too.

use std::collections::HashMap;

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::expression::ClosureKind;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::host::functions::plain_function;
use super::super::super::js::Param as JsParam;
use super::super::super::names::value_case;
use super::super::super::runtime::island_iterators::IslandIterator;
use super::super::coercions::copies::place_key;
use super::Closure;

/// What the module's function that makes a closure hands it: each capture's value by its local,
/// the function itself, which a clone calls again, and the names of what it shares rather than
/// owns, which a clone hands on as they are.
pub(crate) struct ClosureSupply {
    span: SpanId,
    params: HashMap<LocalId, String>,
    remake: String,
    shared: Vec<String>,
}

impl<'a> TsCodegen<'_, 'a> {
    /// Whether `closure`, written at `span`, is one a worker's message may hold, made here by its
    /// module's function: one of code of no type parameters, which that function can be written
    /// outside of.
    pub(super) fn crosses(&self, closure: &Closure<'_>, span: SpanId) -> bool {
        closure.kind == ClosureKind::Function
            && self.krate.crossing_closures.contains(&span)
            && self
                .closure_supply
                .borrow()
                .as_ref()
                .is_none_or(|supply| supply.span != span)
            && self
                .item
                .get()
                .is_some_and(|item| plain_function(self.index, item))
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
    pub(super) fn crossing_closure(
        &self,
        closure: Closure<'_>,
        ty: &Type,
        span: SpanId,
    ) -> JsExpression<'a> {
        let js = &self.js;
        let mut values = Vec::new();
        let mut params = HashMap::new();
        let mut signature = Vec::new();
        let mut types = Vec::new();
        let mut shared = Vec::new();
        for capture in closure.captures {
            let ty = capture.value.ty.clone();
            let outer = self.local_name(capture.local);
            let has_glue = self.needs_drop(&ty);
            values.push(match outer.as_deref().filter(|_| has_glue) {
                Some(outer) => {
                    let moved = js.ident(outer);
                    self.clear_drop_flag(capture.local, span);
                    moved
                }
                None => self.compile_expr(&capture.value),
            });
            let param = self.temp(&self.capture_hint(capture.local, "captured"));
            params.insert(capture.local, param.clone());
            signature.push(param);
            types.push(ty);
        }
        for capture in closure.lent {
            values.push(self.compile_expr(&capture.value));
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
                return self.rejected(span, "rydshift: a closure borrows a local this body does not declare");
            };
            values.push(js.ident(&name));
            shared.push(name.clone());
            signature.push(name);
            types.push(declared.ty.clone());
        }
        // Module-level, named by the place, as no name of the program's can be.
        let factory = format!("closureOf${}_{}", span.krate.0, span.index);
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
        let key = place_key(span);
        let mut body = statements;
        body.push(js.ret(Some(js.call(
            self.island_iterator(IslandIterator::ClosureMade),
            [
                js.string(&key),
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
        let captured = Type::Tuple(types);
        let mut registrations = self.object_registrations.borrow_mut();
        registrations.push(js.let_decl(
            &factory,
            None,
            Some(js.arrow(factory_params, Some(self.compile_type(ty)), body)),
            true,
        ));
        registrations.push(js.expr_stmt(js.call(
            self.island_iterator(IslandIterator::RegisterClosure),
            [
                js.string(&key),
                self.message_wire(&captured, &[], span),
                js.ident(&factory),
            ],
        )));
        drop(registrations);
        js.call(js.ident(&factory), values)
    }

    /// The name a binding of what `local` holds starts from.
    fn capture_hint(&self, local: LocalId, otherwise: &str) -> String {
        self.body
            .get()
            .and_then(|body| body.local(local))
            .map_or_else(|| otherwise.to_string(), |declared| value_case(&declared.name))
    }
}
