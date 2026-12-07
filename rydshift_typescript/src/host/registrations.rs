//! What a module registers for each instance of its generic functions a worker's message may
//! hold something made in: each closure of one, made where its type parameters are bound to what a
//! call at the instance hands them, what makes it at any instance, for a crate that links this one,
//! each value one makes, and the closures of linked crates' generic functions the crate's messages
//! hold, for the instances it makes.

use oxc_ast::ast::{Expression as JsExpression, Statement};
use oxc_span::SPAN;
use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::item::Code;
use rydshift_ir::references::References;
use rydshift_ir::symbol::{SpanId, SymbolId};
use rydshift_ir::types::Type;

use super::super::TsCodegen;
use super::super::expressions::calls::SiteLayouts;
use super::super::expressions::closures::{Closure, Crossing};
use super::super::expressions::coercions::copies::place_key;
use super::super::runtime::island::IslandMember;

impl<'ir, 'a> TsCodegen<'ir, 'a> {
    /// What a registration hands a value parameter of the function it binds the type parameters
    /// of, which what it evaluates never reads.
    fn unhanded_value(&self) -> JsExpression<'a> {
        JsExpression::new_ts_as_expression(SPAN, self.js.undefined(), self.js.ty_never(), &self.js)
    }

    /// For each instance of each generic function of `values`, each value it makes evaluated
    /// where its type parameters are bound to what a call of it at the instance hands it, which
    /// registers the value for the instance.
    pub(super) fn value_registrations_of(
        &self,
        values: &[(SymbolId, Expression)],
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let mut functions: Vec<SymbolId> = values.iter().map(|(within, _)| *within).collect();
        functions.dedup();
        let mut statements = Vec::new();
        for function in functions {
            let (Some(instances), Some(declaration)) = (
                self.krate
                    .value_instances
                    .iter()
                    .find(|instances| instances.function == function),
                self.index.function(function),
            ) else {
                continue;
            };
            let Code::Body {
                params: parameters, ..
            } = &declaration.function.code
            else {
                continue;
            };
            let span = self.krate.symbols.get(function).map(|symbol| symbol.span);
            let Some(span) = span else {
                continue;
            };
            let made = || {
                js.array(
                    values
                        .iter()
                        .filter(|(within, _)| *within == function)
                        .map(|(_, value)| self.compile_expr(value)),
                )
            };
            for instance in &instances.instances {
                let registering =
                    self.function_made(declaration.function, declaration.parent_generics, &made);
                let mut arguments: Vec<JsExpression<'a>> =
                    parameters.iter().map(|_| self.unhanded_value()).collect();
                arguments.extend(self.generic_arguments_at(
                    &instance.enclosing,
                    function,
                    span,
                    SiteLayouts::Own,
                ));
                // No value is handed to show a type by, so each is what the instance proves.
                let type_arguments = self.explicit_type_arguments(
                    &instance.enclosing,
                    function,
                    std::iter::empty(),
                    &Type::Never,
                );
                statements.push(js.expr_stmt(js.call_typed(
                    js.function_expr(registering),
                    type_arguments,
                    arguments,
                )));
            }
            // What evaluates them at any instance, for a crate that links this one to register
            // the instances it makes.
            let maker =
                self.function_made(declaration.function, declaration.parent_generics, &made);
            statements.push(js.expr_stmt(js.call(
                self.island_member(IslandMember::RegisterMaker),
                [
                    js.string(&values_place(function)),
                    JsExpression::new_ts_as_expression(
                        SPAN,
                        js.function_expr(maker),
                        js.ty_never(),
                        js,
                    ),
                ],
            )));
        }
        statements
    }

    /// For each generic function of a linked crate that makes functions values the crate's
    /// messages may hold, and each instance of it the crate makes, its values registered as the
    /// linked crate's module evaluates them at that instance, written in the crate's root module.
    pub(super) fn linked_value_registrations(&self) -> Vec<Statement<'a>> {
        let js = &self.js;
        if self
            .krate
            .modules
            .first()
            .is_none_or(|root| root.id != self.module.id)
        {
            return Vec::new();
        }
        let mut statements = Vec::new();
        for linked in &self.krate.linked_value_instances {
            let (Some(declaration), Some(symbol)) = (
                self.index.function(linked.function),
                self.krate.symbols.get(linked.function),
            ) else {
                continue;
            };
            let Code::Body { params: values, .. } = &declaration.function.code else {
                continue;
            };
            for instance in &linked.instances {
                let mut handed = vec![js.string(&values_place(linked.function))];
                handed.extend(values.iter().map(|_| self.unhanded_value()));
                handed.extend(self.generic_arguments_at(
                    &instance.enclosing,
                    linked.function,
                    symbol.span,
                    SiteLayouts::Own,
                ));
                statements.push(js.expr_stmt(
                    js.call(self.island_member(IslandMember::RegisterMadeValues), handed),
                ));
            }
        }
        statements
    }

    /// For each instance of the generic function each of `closures` is written in, the
    /// function that makes it, registered where the function's type parameters are bound to
    /// what a call of it at the instance hands it.
    pub(super) fn closure_registrations(
        &self,
        closures: &[(SymbolId, Expression)],
    ) -> Vec<Statement<'a>> {
        let js = &self.js;
        let mut statements = Vec::new();
        for (within, closure) in closures {
            let ExpressionKind::Closure {
                kind,
                params,
                body,
                captures,
                lent,
                borrowed,
                clone,
            } = &closure.kind
            else {
                continue;
            };
            let (Some(instances), Some(declaration)) = (
                self.krate
                    .closure_instances
                    .iter()
                    .find(|instances| instances.span == closure.span),
                self.index.function(*within),
            ) else {
                continue;
            };
            let Code::Body { params: values, .. } = &declaration.function.code else {
                continue;
            };
            for instance in &instances.instances {
                let made = || {
                    self.crossing_closure(
                        Closure {
                            kind: *kind,
                            params,
                            body,
                            captures,
                            lent,
                            borrowed,
                            clone: clone.as_deref(),
                        },
                        &closure.ty,
                        closure.span,
                        Crossing::Registered(instance),
                    )
                };
                let registering =
                    self.function_made(declaration.function, declaration.parent_generics, &made);
                let mut arguments: Vec<JsExpression<'a>> =
                    values.iter().map(|_| self.unhanded_value()).collect();
                arguments.extend(self.generic_arguments_at(
                    &instance.enclosing,
                    *within,
                    closure.span,
                    SiteLayouts::Own,
                ));
                let type_arguments = self.explicit_type_arguments(
                    &instance.enclosing,
                    *within,
                    std::iter::empty(),
                    &Type::Never,
                );
                statements.push(js.expr_stmt(js.call_typed(
                    js.function_expr(registering),
                    type_arguments,
                    arguments,
                )));
            }
            // What makes it at any instance, for a crate that links this one to register the
            // instances it makes.
            let exported = || {
                self.crossing_closure(
                    Closure {
                        kind: *kind,
                        params,
                        body,
                        captures,
                        lent,
                        borrowed,
                        clone: clone.as_deref(),
                    },
                    &closure.ty,
                    closure.span,
                    Crossing::Exported(instances),
                )
            };
            let maker =
                self.function_made(declaration.function, declaration.parent_generics, &exported);
            statements.push(js.expr_stmt(js.call(
                self.island_member(IslandMember::RegisterMaker),
                [
                    js.string(&place_key(closure.span)),
                    // Any maker is handed what its function's call hands it, which it reads.
                    JsExpression::new_ts_as_expression(
                        SPAN,
                        js.function_expr(maker),
                        js.ty_never(),
                        js,
                    ),
                ],
            )));
        }
        statements
    }

    /// For each closure of a linked crate's generic function this crate's messages may hold,
    /// and each instance of the function this crate makes, the closure registered as the linked
    /// crate's module makes it at that instance, written in the crate's root module.
    pub(super) fn linked_closure_registrations(&self) -> Vec<Statement<'a>> {
        let js = &self.js;
        if self
            .krate
            .modules
            .first()
            .is_none_or(|root| root.id != self.module.id)
        {
            return Vec::new();
        }
        let mut statements = Vec::new();
        for linked in &self.krate.linked_closure_instances {
            let Some(written) = self
                .krate
                .linked
                .iter()
                .flat_map(|krate| &krate.closure_instances)
                .find(|instances| instances.key == linked.key)
            else {
                continue;
            };
            for instance in &linked.instances {
                let rydshift_ir::call::CallItem::Function(within) = instance.enclosing.item else {
                    continue;
                };
                let Some(declaration) = self.index.function(within) else {
                    continue;
                };
                let Code::Body { params: values, .. } = &declaration.function.code else {
                    continue;
                };
                let mut finder = ClosureAt {
                    span: written.span,
                    found: None,
                };
                rydshift_ir::references::function_symbols(declaration.function, &mut finder);
                let Some((mut captured, borrowed)) = finder.found else {
                    continue;
                };
                let Code::Body { body, .. } = &declaration.function.code else {
                    continue;
                };
                captured.extend(
                    borrowed
                        .iter()
                        .filter_map(|local| body.local(*local).map(|declared| declared.ty.clone())),
                );
                let captured = Type::Tuple(
                    captured
                        .iter()
                        .map(|ty| self.at_instance(ty, instance))
                        .collect(),
                );
                let mut handed = vec![
                    js.string(&place_key(written.span)),
                    self.message_wire(&captured, &[], written.span),
                ];
                handed.extend(values.iter().map(|_| self.unhanded_value()));
                handed.extend(self.generic_arguments_at(
                    &instance.enclosing,
                    within,
                    written.span,
                    SiteLayouts::Own,
                ));
                statements.push(js.expr_stmt(js.call(
                    self.island_member(IslandMember::RegisterMadeClosure),
                    handed,
                )));
            }
        }
        statements
    }
}

/// What finds the closure written at `span` and the types of what it captures, as its module's
/// function takes them: what it takes by value, what it reads of parts of locals, then the whole
/// locals it borrows.
struct ClosureAt {
    span: SpanId,
    found: Option<(Vec<Type>, Vec<rydshift_ir::symbol::LocalId>)>,
}

impl References for ClosureAt {
    fn symbol(&mut self, _symbol: SymbolId) {}

    fn closure(&mut self, closure: &Expression) {
        if closure.span != self.span {
            return;
        }
        if let ExpressionKind::Closure {
            captures,
            lent,
            borrowed,
            ..
        } = &closure.kind
        {
            self.found = Some((
                captures
                    .iter()
                    .chain(lent)
                    .map(|capture| capture.value.ty.clone())
                    .collect(),
                borrowed.clone(),
            ));
        }
    }
}

/// The key what evaluates the values `function` makes is registered under.
fn values_place(function: SymbolId) -> String {
    format!("values:{}", super::functions::key(function))
}
