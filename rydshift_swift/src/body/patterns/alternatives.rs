//! Or-patterns that bind: each local is bound to what the first alternative that matches binds
//! it to. What moves out through one alternative moves where that alternative is the first that
//! holds.

use rydshift_ir::pattern::AlternativesId;
use rydshift_ir::symbol::{LocalId, SpanId};

use super::{Matched, all, not};
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

/// An alternative of an or-pattern: whether it matches, and what it binds where it does.
pub(crate) struct Alternative {
    pub(crate) holds: SwiftExpression,
    pub(crate) bindings: Vec<(LocalId, SwiftExpression)>,
}

impl Lowering<'_, '_> {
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
            let output = self.ty(&declared.ty, span)?;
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
