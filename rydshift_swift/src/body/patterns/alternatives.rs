//! Or-patterns that bind: each local is bound to what the first alternative that matches binds
//! it to. One that moves a value with a destructor out is refused, as what moved would be what the
//! alternative that matched moved.

use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::symbol::{LocalId, SpanId};

use super::Matched;
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

/// An alternative of an or-pattern: whether it matches, and what it binds where it does.
pub(crate) struct Alternative {
    pub(crate) holds: SwiftExpression,
    pub(crate) bindings: Vec<(LocalId, SwiftExpression)>,
}

impl Lowering<'_, '_> {
    /// Binds each local `each`, the alternatives of `alternatives`, bind: to what the first of them
    /// that matches binds it to, in a closure called where it is bound.
    pub(crate) fn alternatives_bound(
        &mut self,
        alternatives: &[Pattern],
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
        for alternative in alternatives {
            if self.moves_glue(alternative, span)? {
                return self.module.unsupported(
                    Some(span),
                    "an or-pattern that moves a value with a destructor out",
                );
            }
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

    /// Whether `pattern` moves a value with a destructor out of what it matches.
    fn moves_glue(&self, pattern: &Pattern, span: SpanId) -> Option<bool> {
        let parts: Vec<&Pattern> = match pattern {
            Pattern::Binding { local, read } => return self.moved_with_glue(*local, read, span),
            Pattern::BindingAt {
                local,
                read,
                pattern,
            } => {
                if self.moved_with_glue(*local, read, span)? {
                    return Some(true);
                }
                vec![pattern.as_ref()]
            }
            Pattern::Or { alternatives, .. } => alternatives.iter().collect(),
            Pattern::Tuple(fields)
            | Pattern::Adt { fields, .. }
            | Pattern::StdAdt { fields, .. } => fields.iter().map(|(_, field)| field).collect(),
            Pattern::Slice {
                prefix,
                rest,
                suffix,
                ..
            } => prefix
                .iter()
                .chain(suffix)
                .chain(rest.iter().map(|rest| rest.pattern.as_ref()))
                .collect(),
            Pattern::Deref { pattern, .. } | Pattern::DerefCall { pattern, .. } => {
                vec![pattern.as_ref()]
            }
            Pattern::Wildcard | Pattern::Literal { .. } | Pattern::Range { .. } => Vec::new(),
        };
        for part in parts {
            if self.moves_glue(part, span)? {
                return Some(true);
            }
        }
        Some(false)
    }

    /// Whether `local`, bound as `read` says, moves a value with a destructor out.
    fn moved_with_glue(&self, local: LocalId, read: &BindingRead, span: SpanId) -> Option<bool> {
        if !matches!(read, BindingRead::Move) {
            return Some(false);
        }
        let Some(declared) = self.body.local(local) else {
            self.module.error(
                span,
                "rydshift: a pattern binds a local its body does not declare",
            );
            return None;
        };
        self.module.has_glue(&declared.ty, declared.span)
    }
}
