//! Or-patterns that bind: each local is bound to what the first alternative that matches binds
//! it to. What moves out through one alternative moves where that alternative is the first that
//! holds.

use rydshift_ir::pattern::AlternativesId;
use rydshift_ir::symbol::{LocalId, SpanId};

use super::{Matched, Stage, all, not, tested};
use crate::body::Lowering;
use crate::body::addressed_references::bound::optional_place;
use crate::runtime::thrown::panics;
use crate::swift::{Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// An alternative of an or-pattern: whether it matches, and what it binds where it does.
pub(crate) struct Alternative {
    pub(crate) holds: SwiftExpression,
    pub(crate) bindings: Vec<(LocalId, SwiftExpression)>,
    pub(crate) places: Vec<(LocalId, SwiftExpression)>,
}

impl Lowering<'_, '_> {
    /// Alternatives that run staged deref patterns, in order and only until one matches. Each
    /// result holds the values that alternative binds, which ordinary alternative selection then
    /// reads from the first result that is present.
    pub(crate) fn staged_alternatives(
        &mut self,
        alternatives: Vec<Matched>,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<Vec<Alternative>> {
        let nil = || SwiftExpression::Literal(Literal::Nil);
        let mut results = Vec::new();
        let mut statements = Vec::new();
        let mut previous = Vec::new();
        for mut alternative in alternatives {
            let mut types = Vec::new();
            let mut values = Vec::new();
            let mut locals = Vec::new();
            for (local, value) in &alternative.bindings {
                let Some(declared) = self.body.local(*local) else {
                    self.module.error(
                        span,
                        "rydshift: a pattern binds a local its body does not declare",
                    );
                    return None;
                };
                types.push(self.ty(&declared.ty, span)?);
                values.push(value.clone());
                locals.push(*local);
            }
            let (output, payload) = match (types.as_slice(), values.as_slice()) {
                ([], []) => (SwiftType::unit(), SwiftExpression::Tuple(Vec::new())),
                ([output], [value]) => (output.clone(), value.clone()),
                (_, _) => (SwiftType::Tuple(types), SwiftExpression::Tuple(values)),
            };
            let optional = SwiftType::Named {
                path: vec!["Swift".to_owned(), "Optional".to_owned()],
                arguments: vec![output.clone()],
            };
            let mut body = Vec::new();
            tested(
                &mut alternative,
                &[Statement::Return(Some(nil()))],
                &mut body,
            );
            body.push(Statement::Return(Some(
                SwiftExpression::Implicit("some".to_owned()).call(vec![payload]),
            )));
            let result = self.fresh("alternative");
            statements.push(Statement::Var {
                name: result.clone(),
                ty: Some(optional.clone()),
                value: Some(nil()),
            });
            let call = SwiftExpression::Closure {
                params: Vec::new(),
                throws: Some(panics()),
                output: optional,
                body,
            }
            .call(Vec::new())
            .tried();
            let assign = Statement::Assign {
                target: SwiftExpression::name(&result),
                value: call,
            };
            if previous.is_empty() {
                statements.push(assign);
            } else {
                statements.push(Statement::If {
                    condition: all(previous.clone()),
                    then: vec![assign],
                    otherwise: None,
                });
            }
            let holds = SwiftExpression::Binary {
                operator: "!=",
                lhs: Box::new(SwiftExpression::name(&result)),
                rhs: Box::new(nil()),
            };
            previous.push(not(holds.clone()));
            let value = SwiftExpression::Forced(Box::new(SwiftExpression::name(&result)));
            let bindings = locals
                .into_iter()
                .enumerate()
                .map(|(index, local)| {
                    let value = if alternative.bindings.len() == 1 {
                        value.clone()
                    } else {
                        value.clone().member(&index.to_string())
                    };
                    (local, value)
                })
                .collect();
            // Where what a staged deref gives lies is the call's to say, which it does not.
            results.push(Alternative {
                holds,
                bindings,
                places: Vec::new(),
            });
        }
        matched.stages.push(Stage {
            conditions: std::mem::take(&mut matched.conditions),
            derefed: statements,
        });
        Some(results)
    }

    /// Binds each local `each`, the alternatives of an or-pattern, bind: to what the first of them
    /// that matches binds it to, in a closure called where it is bound.
    pub(crate) fn alternatives_bound(
        &mut self,
        each: &[Alternative],
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        let Some((last, leading)) = each.split_last() else {
            return Some(());
        };
        for (local, _) in &last.places {
            let lying = |alternative: &Alternative| {
                alternative
                    .places
                    .iter()
                    .find_map(|(placed, lying)| (placed == local).then(|| lying.clone()))
            };
            let mut body = Vec::new();
            for alternative in leading {
                let Some(lying) = lying(alternative) else {
                    body.clear();
                    break;
                };
                body.push(Statement::If {
                    condition: alternative.holds.clone(),
                    then: vec![Statement::Return(Some(lying))],
                    otherwise: None,
                });
            }
            // One an alternative names no place of is refused where it is read.
            if body.is_empty() {
                continue;
            }
            body.push(Statement::Return(lying(last)));
            let chosen = SwiftExpression::Closure {
                params: Vec::new(),
                throws: None,
                output: optional_place(),
                body,
            };
            matched.places.push((*local, chosen.call(Vec::new())));
        }
        if last.bindings.is_empty() {
            return Some(());
        }
        for (local, _) in &last.bindings {
            let Some(declared) = self.body.local(*local) else {
                self.module.error(
                    span,
                    "rydshift: a pattern binds a local its body does not declare",
                );
                return None;
            };
            let output = self.bound_type(*local, &declared.ty, span)?;
            let bound = |alternative: &Alternative| {
                alternative
                    .bindings
                    .iter()
                    .find(|(bound, _)| bound == local)
                    .map(|(_, value)| Statement::Return(Some(value.clone())))
            };
            let mut body = Vec::new();
            for alternative in leading {
                let Some(returned) = bound(alternative) else {
                    return self.unbound_alternative(span);
                };
                body.push(Statement::If {
                    condition: alternative.holds.clone(),
                    then: vec![returned],
                    otherwise: None,
                });
            }
            let Some(returned) = bound(last) else {
                return self.unbound_alternative(span);
            };
            body.push(returned);
            let chosen = SwiftExpression::Closure {
                params: Vec::new(),
                throws: None,
                output,
                body,
            };
            matched.bindings.push((*local, chosen.call(Vec::new())));
        }
        Some(())
    }

    fn unbound_alternative<T>(&self, span: SpanId) -> Option<T> {
        self.module.error(
            span,
            "rydshift: an alternative of an or-pattern that does not bind what the others bind",
        );
        None
    }

    /// Whether each of `through`, an alternative of an or-pattern by its index, is the first of
    /// its or-pattern that holds, so that what moves through them all moved.
    pub(crate) fn chosen_through(
        &self,
        through: &[(AlternativesId, usize)],
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let mut chosen = Vec::new();
        for (id, index) in through {
            let Some(holds) = self.alternatives.get(id) else {
                self.module.error(
                    span,
                    "rydshift: a part moved through an or-pattern no pattern matched",
                );
                return None;
            };
            let Some(matched) = holds.get(*index) else {
                self.module.error(
                    span,
                    "rydshift: a part moved through an alternative its or-pattern does not have",
                );
                return None;
            };
            chosen.extend(holds.iter().take(*index).cloned().map(not));
            chosen.push(matched.clone());
        }
        Some(all(chosen))
    }
}
