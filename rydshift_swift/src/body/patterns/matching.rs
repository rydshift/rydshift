//! What takes a value apart by a pattern: a `let` with an `else`, a `match`, and an `if let`.

use rydshift_ir::body::{Block, MoveSite, UnsupportedMoveKind};
use rydshift_ir::expression::{Expression, ExpressionKind, MatchArm};
use rydshift_ir::operator::LogicalOp;
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::symbol::{LocalId, ScopeId, SpanId};
use rydshift_ir::types::Type;

use super::{Matched, binds_in_place, contains_let, not, tested, writes_through};
use crate::body::{Dest, Lowering};
use crate::drops::drop_each;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// What `patterns` are matched against: the place of `scrutinee` where one binds a part of
    /// it by mutable reference, and otherwise its value, held.
    fn matched<'pattern>(
        &mut self,
        scrutinee: &'ir Expression,
        patterns: impl Iterator<Item = &'pattern Pattern>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let patterns: Vec<&Pattern> = patterns.collect();
        let depth = self.standing.len();
        self.place_bound(scrutinee, &patterns, out);
        let matched = self.matched_value(scrutinee, &patterns, span, out);
        self.standing.truncate(depth);
        matched
    }

    /// `matched`, where the parts the patterns bind lie said.
    fn matched_value(
        &mut self,
        scrutinee: &'ir Expression,
        patterns: &[&Pattern],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let body = self.body;
        let writes = |local: LocalId| {
            body.local(local)
                .is_some_and(|declared| writes_through(&declared.ty))
        };
        // Every legal partial move is assigned to a local or synthetic temporary by the driver.
        if self
            .body
            .unsupported_move_at(scrutinee.span)
            .is_some_and(|kind| {
                matches!(
                    kind,
                    UnsupportedMoveKind::Partial(_) | UnsupportedMoveKind::Place
                )
            })
            && self.module.has_glue(&scrutinee.ty, span)?
        {
            self.module.error(
                span,
                "rydshift: a pattern partial move was not assigned an owner",
            );
            return None;
        }
        if patterns
            .iter()
            .any(|pattern| binds_in_place(pattern, &writes))
        {
            return self.place(scrutinee, out);
        }
        // A reference patterns only take apart is no place of theirs: each part they bind says
        // where it lies (`place_bound`).
        let value = if patterns.iter().all(|pattern| takes_apart(pattern)) {
            self.unread_in(std::slice::from_ref(scrutinee), |lowering| {
                lowering.held_operand(scrutinee, out)
            })?
        } else {
            self.held_operand(scrutinee, out)?
        };
        self.spill_typed(value, &scrutinee.ty, span, out)
    }

    /// `let pattern = initializer else { otherwise };`, whose temporaries name `scope`: the
    /// pattern's bindings, once it matched, and where it does not, the `else`, which never ends
    /// where it began; what it binds with glue is given, for what follows to own.
    pub(crate) fn destructure(
        &mut self,
        pattern: &'ir Pattern,
        initializer: &'ir Expression,
        otherwise: Option<&'ir Block>,
        scope: Option<ScopeId>,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<(LocalId, String)>> {
        let span = initializer.span;
        // What a pattern leaves of a local stays the local's, and of a temporary its scope's;
        // what it leaves of any other value would be dropped as the statement ends.
        if !keeps_rest(initializer) && self.leaves_glue(pattern, &initializer.ty, span)? {
            self.module.error(
                span,
                "rydshift: a pattern left a destructor outside its scrutinee's owner",
            );
            return None;
        }
        let place = self.matched(initializer, std::iter::once(pattern), span, out)?;
        let mut matched = Matched::default();
        self.pattern(pattern, place, &initializer.ty, span, &mut matched)?;
        // A `let` with no `else` is of a pattern Rust has proved irrefutable.
        if otherwise.is_none() {
            matched.irrefutable();
        }
        // An irrefutable pattern of no fields still evaluates its initializer, but needs no name
        // for the value it immediately discards.
        if !matched.reads() {
            let Some(statement) = out.last_mut() else {
                self.module
                    .error_unplaced("rydshift: a pattern that reads no value had no spilled value");
                return None;
            };
            let Statement::Let {
                value: Some(value), ..
            } = statement
            else {
                self.module
                    .error_unplaced("rydshift: a pattern that reads no value had no spilled value");
                return None;
            };
            let value = std::mem::replace(value, SwiftExpression::Tuple(Vec::new()));
            *statement = Statement::Assign {
                target: SwiftExpression::name("_"),
                value,
            };
        }
        let mut diverging = Vec::new();
        if let Some(otherwise) = otherwise.filter(|_| matched.refutable()) {
            // The `else` runs once the temporaries of the `let` are dropped, those it extends too.
            let mut leaving = match scope {
                Some(scope) => self.drops_of(scope)?,
                None => Vec::new(),
            };
            leaving.extend(self.extended_drops());
            diverging.extend(drop_each(leaving));
            if self
                .block(otherwise, &Dest::Discard, &mut diverging)
                .is_some()
            {
                self.module.error(
                    span,
                    "rydshift: the `else` of a `let` that ends where it began",
                );
                return None;
            }
        }
        tested(&mut matched, &diverging, out);
        let bound = self.bind(matched, span, out)?;
        // The parts it binds move out of the local once it has matched.
        self.mark_moved_parts(MoveSite::Evaluated(span), span, out)?;
        self.mark_moved_parts(MoveSite::Matched(span), span, out)?;
        Some(bound)
    }

    /// A `match`: each arm in a block of its own, which a pattern or guard that fails leaves,
    /// in a block the arm that matched leaves.
    pub(crate) fn lower_match(
        &mut self,
        scrutinee: &'ir Expression,
        arms: &'ir [MatchArm],
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        // `match value { name => body }`, which an `.await` is made of: a `let` of the value in a
        // scope of its own, which owns it.
        if let [arm] = arms
            && arm.guard.is_none()
            && let Pattern::Binding {
                local,
                read: BindingRead::Move,
            } = &arm.pattern
        {
            return self.bound_whole(*local, scrutinee, &arm.body, dest, out);
        }
        let patterns = arms.iter().map(|arm| &arm.pattern);
        let place = self.matched(scrutinee, patterns, scrutinee.span, out)?;
        let matched_label = self.label();
        let mut statements = Vec::new();
        let mut flows = false;
        // Whether the last arm matches whatever reaches it, after which nothing is reached.
        let mut covered = false;
        for arm in arms {
            let arm_label = self.label();
            let mut arm_statements = Vec::new();
            let mut matched = Matched::default();
            self.pattern(
                &arm.pattern,
                place.clone(),
                &scrutinee.ty,
                arm.body.span,
                &mut matched,
            )?;
            covered = !matched.refutable() && arm.guard.is_none();
            let failed = [Statement::Break(Some(arm_label.clone()))];
            tested(&mut matched, &failed, &mut arm_statements);
            let mut bound = self.bind(matched, arm.body.span, &mut arm_statements)?;
            if !bound.is_empty()
                && !keeps_rest(scrutinee)
                && self.leaves_glue(&arm.pattern, &scrutinee.ty, scrutinee.span)?
            {
                self.module.error(
                    scrutinee.span,
                    "rydshift: a pattern left a destructor outside its scrutinee's owner",
                );
                return None;
            }
            if let Some(guard) = &arm.guard {
                if contains_let(guard) {
                    if self
                        .test(guard, &arm_label, &mut bound, &mut arm_statements)
                        .is_none()
                    {
                        statements.push(Statement::Do {
                            label: Some(arm_label),
                            body: arm_statements,
                            catch: None,
                        });
                        continue;
                    }
                } else {
                    let Some(holds) = self.value(guard, &mut arm_statements) else {
                        statements.push(Statement::Do {
                            label: Some(arm_label),
                            body: arm_statements,
                            catch: None,
                        });
                        continue;
                    };
                    arm_statements.push(Statement::If {
                        condition: not(holds),
                        then: vec![Statement::Break(Some(arm_label.clone()))],
                        otherwise: None,
                    });
                }
            }
            // What the arm binds with glue moves out of the scrutinee as its body is entered,
            // which owns it.
            let span = arm.body.span;
            let entered = self.owning(bound, span, &mut arm_statements, |lowering, inner| {
                lowering.mark_moved_parts(MoveSite::Matched(span), span, inner)?;
                lowering.lower_into(&arm.body, dest, inner)
            });
            if entered.is_some() {
                flows = true;
                arm_statements.push(Statement::Break(Some(matched_label.clone())));
            }
            statements.push(Statement::Do {
                label: Some(arm_label),
                body: arm_statements,
                catch: None,
            });
        }
        // Rust has checked that an arm matches whatever the value is.
        if !covered {
            statements.push(Statement::Expression(
                Runtime::Panics.value().member("unmatched").call(Vec::new()),
            ));
        }
        out.push(Statement::Do {
            label: Some(matched_label),
            body: statements,
            catch: None,
        });
        flows.then_some(())
    }

    /// `body` with `local` bound to the whole of `value`, moved into it, which the scope of
    /// `body` owns: dropped where it ends unless it moved on.
    fn bound_whole(
        &mut self,
        local: LocalId,
        value: &'ir Expression,
        body: &'ir Expression,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let span = value.span;
        let held = self.value(value, out)?;
        let ty = self.ty(&value.ty, span)?;
        let mutable = self.variable(local);
        let name = self.declare(local, span);
        out.push(if mutable {
            Statement::Var {
                name: name.clone(),
                ty: Some(ty),
                value: Some(held),
            }
        } else {
            Statement::Let {
                name: name.clone(),
                ty: Some(ty),
                value: Some(held),
            }
        });
        self.owning(vec![(local, name)], span, out, |lowering, inner| {
            lowering.lower_into(body, dest, inner)
        })
    }

    /// An `if` whose condition binds: each part of it tested in a block that a part that fails
    /// leaves for the `else`, in a block the `then` leaves. The condition's temporaries that name
    /// `scope` are dropped once `then` ends, or before the `else`.
    pub(crate) fn lower_if_let(
        &mut self,
        scope: Option<ScopeId>,
        condition: &'ir Expression,
        then: &'ir Expression,
        otherwise: Option<&'ir Expression>,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let done = self.label();
        let failed = self.label();
        self.open_temporaries(scope);
        let mut tests = Vec::new();
        let mut entered = None;
        let mut bound = Vec::new();
        if self
            .test(condition, &failed, &mut bound, &mut tests)
            .is_some()
        {
            // What the condition binds with glue moves out as `then` is entered, which owns it.
            let span = then.span;
            entered = self.owning(bound, span, &mut tests, |lowering, inner| {
                lowering.mark_moved_parts(MoveSite::Matched(span), span, inner)?;
                lowering.lower_into(then, dest, inner)
            });
        }
        let then_drops = self.innermost_drops();
        let frame = self.close_temporaries(condition.span)?;
        let then_flows = entered.is_some();
        if then_flows {
            tests.extend(drop_each(then_drops?));
            tests.push(Statement::Break(Some(done.clone())));
        }
        let ended = self.frame_drops(&frame)?;
        let mut statements = vec![Statement::Do {
            label: Some(failed),
            body: tests,
            catch: None,
        }];
        statements.extend(drop_each(ended.clone()));
        let otherwise_flows = match otherwise {
            Some(otherwise) => self.lower_into(otherwise, dest, &mut statements),
            None => self.deliver(
                SwiftExpression::Tuple(Vec::new()),
                &Type::Unit,
                dest,
                &mut statements,
            ),
        };
        let body = vec![Statement::Do {
            label: Some(done),
            body: statements,
            catch: None,
        }];
        self.guarded_by(&frame, &ended, body, out)?;
        (then_flows || otherwise_flows.is_some()).then_some(())
    }

    /// Tests `condition`, a `let` or `&&` of tests, leaving `failed` when it does not hold, and
    /// binding what each `let` of it binds: those with glue are added to `bound`.
    fn test(
        &mut self,
        condition: &'ir Expression,
        failed: &str,
        bound: &mut Vec<(LocalId, String)>,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        if let ExpressionKind::Logical {
            op: LogicalOp::And,
            lhs,
            rhs,
        } = &condition.kind
            && contains_let(condition)
        {
            self.test(lhs, failed, bound, out)?;
            return self.test(rhs, failed, bound, out);
        }
        if let ExpressionKind::Let { scrutinee, pattern } = &condition.kind {
            let patterns = std::iter::once(pattern);
            let place = self.matched(scrutinee, patterns, condition.span, out)?;
            let mut matched = Matched::default();
            self.pattern(pattern, place, &scrutinee.ty, condition.span, &mut matched)?;
            tested(
                &mut matched,
                &[Statement::Break(Some(failed.to_owned()))],
                out,
            );
            let binds = self.bind(matched, condition.span, out)?;
            if !binds.is_empty()
                && !keeps_rest(scrutinee)
                && self.leaves_glue(pattern, &scrutinee.ty, scrutinee.span)?
            {
                self.module.error(
                    scrutinee.span,
                    "rydshift: a pattern left a destructor outside its scrutinee's owner",
                );
                return None;
            }
            bound.extend(binds);
            return Some(());
        }
        let holds = self.value(condition, out)?;
        out.push(Statement::If {
            condition: not(holds),
            then: vec![Statement::Break(Some(failed.to_owned()))],
            otherwise: None,
        });
        Some(())
    }
}

/// The value `scrutinee` holds, past the scope of its temporaries.
fn held(scrutinee: &Expression) -> &Expression {
    let mut held = scrutinee;
    while let ExpressionKind::Scope { value, .. } = &held.kind {
        held = value;
    }
    held
}

/// Whether what a pattern leaves of `scrutinee` is dropped as Rust drops it: by a local, of which
/// it is a part, or by the scope of a temporary.
fn keeps_rest(scrutinee: &Expression) -> bool {
    held(scrutinee).part_of_local().is_some()
}

/// Whether `pattern`, matched against a reference, goes through it and binds nothing to the
/// reference itself.
fn takes_apart(pattern: &Pattern) -> bool {
    match pattern {
        Pattern::Deref { .. } | Pattern::Wildcard | Pattern::Never => true,
        Pattern::Or { alternatives, .. } => alternatives.iter().all(takes_apart),
        Pattern::Binding { .. }
        | Pattern::BindingAt { .. }
        | Pattern::DerefCall { .. }
        | Pattern::Literal { .. }
        | Pattern::Range { .. }
        | Pattern::Slice { .. }
        | Pattern::Tuple(_)
        | Pattern::Adt { .. }
        | Pattern::StdAdt { .. } => false,
    }
}
