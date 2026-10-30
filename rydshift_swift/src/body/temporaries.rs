//! Temporaries with drop glue, dropped as Rust drops them: when the scope they name ends, in the
//! reverse of the order they were made in, however it ends. Each is held in an optional declared
//! before the scope's code, which is a `do` whose `catch` drops those made so far as a panic
//! unwinds through it; a `return`, a `break` or a `continue` drops those of the scopes it leaves.

use rydshift_ir::expression::{Expression, TemporaryScope};
use rydshift_ir::symbol::{LocalId, ScopeId, SpanId};
use rydshift_ir::types::Type;

use super::{Dest, Lowering};
use crate::drops::drop_each;
use crate::runtime::panic_type;
use crate::swift::throws::may_throw;
use crate::swift::{Catch, Expression as SwiftExpression, Literal, Statement, Type as SwiftType};

/// A temporary with glue, held in the optional named `name` while it holds its value.
struct Held {
    name: String,
    ty: Type,
    span: SpanId,
}

/// The temporaries with glue of one scope, and how deep the scopes that own locals were where
/// it opened.
pub(super) struct TemporaryScopeFrame {
    scope: ScopeId,
    depth: usize,
    held: Vec<Held>,
}

impl<'ir> Lowering<'ir, '_> {
    /// `value`, whose temporaries that name `scope` are dropped once it is computed.
    pub(super) fn scoped(
        &mut self,
        scope: ScopeId,
        value: &'ir Expression,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        self.temporaries.push(TemporaryScopeFrame {
            scope,
            depth: self.drops.len(),
            held: Vec::new(),
        });
        let mut body = Vec::new();
        let flows = self.lower_into(value, dest, &mut body);
        let Some(frame) = self.temporaries.pop() else {
            self.module.error(
                value.span,
                "rydshift: a scope's temporaries were lost while it was lowered",
            );
            return None;
        };
        if frame.held.is_empty() {
            out.extend(body);
            return flows;
        }
        let mut ended = Vec::new();
        for held in &frame.held {
            out.push(Statement::Var {
                name: held.name.clone(),
                ty: Some(SwiftType::Named {
                    path: vec!["Swift".to_owned(), "Optional".to_owned()],
                    arguments: vec![self.ty(&held.ty, held.span)?],
                }),
                value: Some(SwiftExpression::Literal(Literal::Nil)),
            });
        }
        for held in frame.held.iter().rev() {
            ended.push(self.held_drop(held)?);
        }
        let unwound: Vec<Statement> = ended.iter().flatten().cloned().collect();
        if may_throw(&body) {
            let panic = self.fresh("panic");
            out.push(Statement::Do {
                label: None,
                body,
                catch: Some(Catch {
                    name: panic.clone(),
                    thrown: panic_type(),
                    body: self.unwinding_catch(&panic, unwound),
                }),
            });
        } else {
            out.extend(body);
        }
        if flows.is_some() {
            out.extend(drop_each(ended));
        }
        flows
    }

    /// The temporary of `value` as `local`, which has glue, held until the scope it names ends,
    /// and read as the value it holds.
    pub(super) fn glue_temporary(
        &mut self,
        value: &'ir Expression,
        local: LocalId,
        scope: &TemporaryScope,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let refuse = |lowering: &Self, what: &str| lowering.module.unsupported(Some(span), what);
        let TemporaryScope::Scope(named) = scope else {
            return refuse(
                self,
                "a temporary with a destructor that lives to the end of its block",
            );
        };
        if self.suspending {
            return refuse(self, "a temporary with a destructor in an async body");
        }
        // What moves out of a temporary would be dropped with it.
        let moves = self
            .body
            .local(local)
            .is_some_and(|declared| !declared.usage.moves.is_empty());
        if moves || !self.body.moved_parts(local).is_empty() {
            return refuse(
                self,
                "a temporary with a destructor that a value moves out of",
            );
        }
        let Some(position) = self
            .temporaries
            .iter()
            .rposition(|frame| frame.scope == *named)
        else {
            return refuse(
                self,
                "a temporary with a destructor outside the scope it names",
            );
        };
        let held = self.value(value, out)?;
        let name = self.declare(local, span);
        out.push(Statement::Assign {
            target: SwiftExpression::name(&name),
            value: held,
        });
        let frame = self.temporaries.get_mut(position)?;
        frame.held.push(Held {
            name: name.clone(),
            ty: value.ty.clone(),
            span,
        });
        Some(SwiftExpression::Forced(Box::new(SwiftExpression::Name(
            name,
        ))))
    }

    /// The drop of `held`, where it still holds its value, which it then no longer does.
    fn held_drop(&mut self, held: &Held) -> Option<Vec<Statement>> {
        let binding = self.fresh("dropped");
        let dropped =
            self.module
                .drop_value(&held.ty, SwiftExpression::name(&binding), held.span)?;
        Some(vec![Statement::IfCase {
            case: "some".to_owned(),
            bindings: vec![Some(binding)],
            value: SwiftExpression::name(&held.name),
            then: std::iter::once(Statement::Assign {
                target: SwiftExpression::name(&held.name),
                value: SwiftExpression::Literal(Literal::Nil),
            })
            .chain(dropped)
            .collect(),
        }])
    }

    /// What a jump drops of the temporaries made in the scopes opened since `opened` were, that
    /// opened inside `level` scopes that own locals: the innermost first, each in the reverse of
    /// the order it was made in.
    pub(super) fn temporaries_leaving(
        &mut self,
        opened: usize,
        level: usize,
    ) -> Option<Vec<Vec<Statement>>> {
        let leaving: Vec<(String, Type, SpanId)> = self
            .temporaries
            .iter()
            .skip(opened)
            .filter(|frame| frame.depth == level)
            .rev()
            .flat_map(|frame| {
                frame
                    .held
                    .iter()
                    .rev()
                    .map(|held| (held.name.clone(), held.ty.clone(), held.span))
            })
            .collect();
        let mut drops = Vec::new();
        for (name, ty, span) in leaving {
            drops.push(self.held_drop(&Held { name, ty, span })?);
        }
        Some(drops)
    }
}
