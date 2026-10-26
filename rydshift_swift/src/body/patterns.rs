//! Patterns, matched against a place: what has to hold for one to match, and what it binds.

use rydshift_ir::expression::{Expression, ExpressionKind, MatchArm};
use rydshift_ir::operator::LogicalOp;
use rydshift_ir::pattern::{BindingRead, Pattern};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::adts::VariantOf;
use super::{Dest, Lowering};
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};

/// What matching a pattern asks of the place it is matched against, and binds once it holds.
#[derive(Default)]
pub(crate) struct Matched {
    /// Each holds when the pattern matches; none reads anything but the place.
    conditions: Vec<SwiftExpression>,
    /// Each local the pattern binds, with what it binds it to.
    bindings: Vec<(LocalId, SwiftExpression)>,
}

impl Matched {
    /// Whether the pattern asks anything of the value, so that it may not match.
    pub(crate) fn refutable(&self) -> bool {
        !self.conditions.is_empty()
    }

    /// Asks that `condition` holds.
    pub(crate) fn condition(&mut self, condition: SwiftExpression) {
        self.conditions.push(condition);
    }
}

fn infix(operator: &'static str, lhs: SwiftExpression, rhs: SwiftExpression) -> SwiftExpression {
    SwiftExpression::Binary {
        operator,
        lhs: Box::new(lhs),
        rhs: Box::new(rhs),
    }
}

/// Whether all of `conditions` hold.
fn all(conditions: Vec<SwiftExpression>) -> SwiftExpression {
    conditions
        .into_iter()
        .reduce(|left, right| infix("&&", left, right))
        .unwrap_or(SwiftExpression::Literal(Literal::Bool(true)))
}

fn not(condition: SwiftExpression) -> SwiftExpression {
    SwiftExpression::Prefix {
        operator: "!",
        operand: Box::new(condition),
    }
}

impl<'ir> Lowering<'ir, '_> {
    /// What `pattern` asks of `place`, a value of `ty`, and what it binds.
    pub(crate) fn pattern(
        &mut self,
        pattern: &'ir Pattern,
        place: SwiftExpression,
        ty: &Type,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        match pattern {
            Pattern::Wildcard => Some(()),
            Pattern::Binding { local, read } => {
                self.binding_read(Read::of(read), span)?;
                matched.bindings.push((*local, place));
                Some(())
            }
            Pattern::BindingAt {
                local,
                read,
                pattern,
            } => {
                self.binding_read(Read::of(read), span)?;
                matched.bindings.push((*local, place.clone()));
                self.pattern(pattern, place, ty, span, matched)
            }
            // What a shared reference refers to is the reference.
            Pattern::Deref {
                pattern, pointee, ..
            } => self.pattern(pattern, place, pointee, span, matched),
            Pattern::Literal { value, ty, span } => {
                let literal = self.literal(value, ty, *span)?;
                matched.conditions.push(infix("==", place, literal));
                Some(())
            }
            Pattern::Range {
                low,
                high,
                inclusive,
                ty,
                span,
            } => {
                if let Some(low) = low {
                    let low = self.literal(low, ty, *span)?;
                    matched.conditions.push(infix("<=", low, place.clone()));
                }
                if let Some(high) = high {
                    let high = self.literal(high, ty, *span)?;
                    matched.conditions.push(infix(
                        if *inclusive { "<=" } else { "<" },
                        place,
                        high,
                    ));
                }
                Some(())
            }
            Pattern::Or { alternatives, .. } => {
                let mut each = Vec::new();
                for alternative in alternatives {
                    let mut inner = Matched::default();
                    self.pattern(alternative, place.clone(), ty, span, &mut inner)?;
                    if !inner.bindings.is_empty() {
                        return self
                            .module
                            .unsupported(Some(span), "an or-pattern that binds");
                    }
                    each.push(all(inner.conditions));
                }
                if let Some(any) = each
                    .into_iter()
                    .reduce(|left, right| infix("||", left, right))
                {
                    matched.conditions.push(any);
                }
                Some(())
            }
            Pattern::Tuple(fields) => {
                let parts = match ty.peel_references() {
                    Type::Tuple(parts) => parts.clone(),
                    Type::Unit => Vec::new(),
                    Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Reference { .. }
                    | Type::Array { .. }
                    | Type::Slice(_)
                    | Type::Function { .. }
                    | Type::TraitObject(_)
                    | Type::Adt(..)
                    | Type::Std(..)
                    | Type::Host(_) => {
                        self.module
                            .error(span, "rydshift: a tuple pattern of what is no tuple");
                        return None;
                    }
                };
                for (index, field) in fields {
                    let Some(part) = parts.get(*index) else {
                        self.module
                            .error(span, "rydshift: a tuple pattern of a field the tuple lacks");
                        return None;
                    };
                    let field_place = if parts.len() == 1 {
                        place.clone().member("_0")
                    } else {
                        place.clone().member(&index.to_string())
                    };
                    self.pattern(field, field_place, part, span, matched)?;
                }
                Some(())
            }
            Pattern::Slice { .. } => self.module.unsupported(Some(span), "a slice pattern"),
            Pattern::Adt {
                symbol,
                variant,
                fields,
                ty,
            } => self.adt_pattern(
                VariantOf {
                    symbol: *symbol,
                    variant: *variant,
                },
                fields,
                ty,
                place,
                span,
                matched,
            ),
            Pattern::StdAdt {
                constructor,
                fields,
                ty,
            } => self.std_pattern(constructor, fields, ty, place, span, matched),
            Pattern::DerefCall { .. } => self.module.unsupported(Some(span), "a deref pattern"),
        }
    }

    fn binding_read(&mut self, read: Read, span: SpanId) -> Option<()> {
        match read {
            Read::Value => Some(()),
            Read::Mutable => self
                .module
                .unsupported(Some(span), "a binding by mutable reference"),
        }
    }

    /// Declares each local `matched` binds.
    pub(crate) fn bind(
        &mut self,
        matched: Matched,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        for (local, value) in matched.bindings {
            let Some(declared) = self.body.local(local) else {
                self.module.error(
                    span,
                    "rydshift: a pattern binds a local its body does not declare",
                );
                return None;
            };
            let ty = declared.ty.clone();
            if self.module.has_glue(&ty, declared.span)? {
                return self.module.unsupported(
                    Some(declared.span),
                    "a binding of a value with a destructor in a pattern",
                );
            }
            let mutable = self.variable(local);
            let swift_type = self.ty(&ty, span)?;
            let name = self.declare(local, span);
            out.push(if mutable {
                Statement::Var {
                    name,
                    ty: Some(swift_type),
                    value: Some(value),
                }
            } else {
                Statement::Let {
                    name,
                    ty: Some(swift_type),
                    value: Some(value),
                }
            });
        }
        Some(())
    }

    /// `let pattern = initializer else { otherwise };`: the pattern's bindings, once it matched,
    /// and where it does not, the `else`, which never ends where it began.
    pub(crate) fn destructure(
        &mut self,
        pattern: &'ir Pattern,
        initializer: &'ir Expression,
        otherwise: Option<&'ir rydshift_ir::body::Block>,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        let span = initializer.span;
        if self.module.has_glue(&initializer.ty, span)? {
            return self.module.unsupported(
                Some(span),
                "a pattern that takes apart a value with a destructor",
            );
        }
        let value = self.value(initializer, out)?;
        let place = self.spill(value, out);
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
        self.bind(matched, span, out)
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
        let value = self.value(scrutinee, out)?;
        let place = self.spill(value, out);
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
            self.bind(matched, arm.body.span, &mut arm_statements)?;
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
            if self
                .lower_into(&arm.body, dest, &mut arm_statements)
                .is_some()
            {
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
        if self.test(condition, &tested, &mut tests).is_some()
            && self.lower_into(then, dest, &mut tests).is_some()
        {
            then_flows = true;
            tests.push(Statement::Break(Some(done.clone())));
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
    /// binding what each `let` of it binds.
    fn test(
        &mut self,
        condition: &'ir Expression,
        failed: &str,
        out: &mut Vec<Statement>,
    ) -> Option<()> {
        if let ExpressionKind::Logical {
            op: LogicalOp::And,
            lhs,
            rhs,
        } = &condition.kind
            && contains_let(condition)
        {
            self.test(lhs, failed, out)?;
            return self.test(rhs, failed, out);
        }
        if let ExpressionKind::Let { scrutinee, pattern } = &condition.kind {
            let value = self.value(scrutinee, out)?;
            let place = self.spill(value, out);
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
            return self.bind(matched, condition.span, out);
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

/// How a binding reads what it binds: as a value, which a shared reference is, or by a mutable
/// reference.
#[derive(Clone, Copy)]
enum Read {
    Value,
    Mutable,
}

impl Read {
    fn of(read: &BindingRead) -> Read {
        match read {
            BindingRead::Move | BindingRead::Copy { .. } | BindingRead::Shared => Read::Value,
            BindingRead::Mutable => Read::Mutable,
        }
    }
}

/// Whether `condition` binds: it is a `let`, or an `&&` with one in it.
pub(crate) fn contains_let(condition: &Expression) -> bool {
    if let ExpressionKind::Logical {
        op: LogicalOp::And,
        lhs,
        rhs,
    } = &condition.kind
    {
        return contains_let(lhs) || contains_let(rhs);
    }
    matches!(condition.kind, ExpressionKind::Let { .. })
}
