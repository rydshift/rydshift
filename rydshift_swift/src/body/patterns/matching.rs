//! What takes a value apart by a pattern: a `let` with an `else`, a `match`, and an `if let`.

use rydshift_ir::body::{Block, MoveSite};
use rydshift_ir::expression::{Expression, ExpressionKind, MatchArm};
use rydshift_ir::operator::LogicalOp;
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::{Matched, all, binds_in_place, contains_let, is_local_place, not, writes_through};
use crate::body::{Dest, Lowering};
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// What `patterns` are matched against: the place of `scrutinee` where one binds a part of
    /// it by mutable reference, and otherwise its value, held.
    fn matched<'pattern>(
        &mut self,
        scrutinee: &'ir Expression,
        mut patterns: impl Iterator<Item = &'pattern Pattern>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let body = self.body;
        let writes = |local: LocalId| {
            body.local(local)
                .is_some_and(|declared| writes_through(&declared.ty))
        };
        if patterns.any(|pattern| binds_in_place(pattern, &writes)) {
            return self.place(scrutinee, out);
        }
        let value = self.value(scrutinee, out)?;
        self.spill_typed(value, &scrutinee.ty, span, out)
    }

    /// `let pattern = initializer else { otherwise };`: the pattern's bindings, once it matched,
    /// and where it does not, the `else`, which never ends where it began; what it binds with glue
    /// is given, for what follows to own.
    pub(crate) fn destructure(
        &mut self,
        pattern: &'ir Pattern,
        initializer: &'ir Expression,
        otherwise: Option<&'ir Block>,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<(LocalId, String)>> {
        let span = initializer.span;
        // What a pattern leaves of a local stays the local's; what it leaves of a temporary
        // would be dropped as the statement ends, which nothing here does.
        if !is_local_place(initializer) && self.leaves_glue(pattern, &initializer.ty, span)? {
            return self.taken_from_temporary(span);
        }
        let place = self.matched(initializer, std::iter::once(pattern), span, out)?;
        let mut matched = Matched::default();
        self.pattern(pattern, place, &initializer.ty, span, &mut matched)?;
        let conditions = std::mem::take(&mut matched.conditions);
        if !conditions.is_empty() {
            let Some(otherwise) = otherwise else {
                self.module.error(
                    span,
                    "rydshift: a `let` of a pattern that may not match, with no `else`",
                );
                return None;
            };
            let mut diverging = Vec::new();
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
            out.push(Statement::If {
                condition: not(all(conditions)),
                then: diverging,
                otherwise: None,
            });
        }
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
            let conditions = std::mem::take(&mut matched.conditions);
            covered = conditions.is_empty() && arm.guard.is_none();
            if !conditions.is_empty() {
                arm_statements.push(Statement::If {
                    condition: not(all(conditions)),
                    then: vec![Statement::Break(Some(arm_label.clone()))],
                    otherwise: None,
                });
            }
            let bound = self.bind(matched, arm.body.span, &mut arm_statements)?;
            if !bound.is_empty()
                && !is_local_place(scrutinee)
                && self.leaves_glue(&arm.pattern, &scrutinee.ty, scrutinee.span)?
            {
                return self.taken_from_temporary(scrutinee.span);
            }
            if let Some(guard) = &arm.guard {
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
    /// leaves for the `else`, in a block the `then` leaves.
    pub(crate) fn lower_if_let(
        &mut self,
        condition: &'ir Expression,
        then: &'ir Expression,
        otherwise: Option<&'ir Expression>,
        dest: &Dest,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let done = self.label();
        let tested = self.label();
        let mut tests = Vec::new();
        let mut then_flows = false;
        let mut bound = Vec::new();
        if self
            .test(condition, &tested, &mut bound, &mut tests)
            .is_some()
        {
            // What the condition binds with glue moves out as `then` is entered, which owns it.
            let span = then.span;
            let entered = self.owning(bound, span, &mut tests, |lowering, inner| {
                lowering.mark_moved_parts(MoveSite::Matched(span), span, inner)?;
                lowering.lower_into(then, dest, inner)
            });
            if entered.is_some() {
                then_flows = true;
                tests.push(Statement::Break(Some(done.clone())));
            }
        }
        let mut statements = vec![Statement::Do {
            label: Some(tested),
            body: tests,
            catch: None,
        }];
        let otherwise_flows = match otherwise {
            Some(otherwise) => self.lower_into(otherwise, dest, &mut statements),
            None => self.deliver(
                SwiftExpression::Tuple(Vec::new()),
                &Type::Unit,
                dest,
                &mut statements,
            ),
        };
        out.push(Statement::Do {
            label: Some(done),
            body: statements,
            catch: None,
        });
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
            let conditions = std::mem::take(&mut matched.conditions);
            if !conditions.is_empty() {
                out.push(Statement::If {
                    condition: not(all(conditions)),
                    then: vec![Statement::Break(Some(failed.to_owned()))],
                    otherwise: None,
                });
            }
            let binds = self.bind(matched, condition.span, out)?;
            if !binds.is_empty()
                && !is_local_place(scrutinee)
                && self.leaves_glue(pattern, &scrutinee.ty, scrutinee.span)?
            {
                return self.taken_from_temporary(scrutinee.span);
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

    /// Refuses a pattern that binds a value with glue out of a temporary: what it leaves would be
    /// dropped as the statement ends, which nothing here does.
    fn taken_from_temporary<T>(&self, span: SpanId) -> Option<T> {
        self.module.unsupported(
            Some(span),
            "a pattern that takes apart a temporary with a destructor",
        )
    }
}
