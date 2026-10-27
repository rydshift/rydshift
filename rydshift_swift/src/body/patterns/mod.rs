//! Patterns, matched against a place: what has to hold for one to match, and what it binds.

mod matching;

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::operator::LogicalOp;
use rydshift_ir::pattern::{BindingRead, Pattern, ReferenceMutability};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::Lowering;
use super::adts::VariantOf;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};
use crate::types::changed_in_place;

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
            // What a shared reference refers to is the reference, and so is what a mutable one
            // of an object of the runtime's does; a mutable one of anything else is a `MutRef`.
            Pattern::Deref {
                pattern,
                mutability,
                pointee,
            } => {
                let referred = match mutability {
                    ReferenceMutability::Mutable if !changed_in_place(pointee) => {
                        place.member("value")
                    }
                    ReferenceMutability::Mutable | ReferenceMutability::Shared => place,
                };
                self.pattern(pattern, referred, pointee, span, matched)
            }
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
