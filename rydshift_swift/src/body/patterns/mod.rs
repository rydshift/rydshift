//! Patterns, matched against a place: what has to hold for one to match, and what it binds.

mod alternatives;
pub(in crate::body) mod bound;
mod derefs;
mod left;
mod matching;
mod slices;

use rydshift_ir::expression::{Expression, ExpressionKind};
use rydshift_ir::operator::LogicalOp;
use rydshift_ir::pattern::{BindingRead, Pattern, ReferenceMutability};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::{Type, Tys};

use super::Lowering;
use super::adts::VariantOf;
use super::operators::infix;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};
use crate::types::mutable_reference_is_object;
use alternatives::Alternative;
use derefs::DerefCall;
use slices::Sliced;

/// What matching a pattern asks of the place it is matched against, and binds once it holds.
#[derive(Default)]
pub(crate) struct Matched {
    /// What is tested before each deref the pattern runs, with the deref, in the order they run.
    stages: Vec<Stage>,
    /// Each holds when the pattern matches; none reads anything but the place and what the
    /// derefs before gave.
    conditions: Vec<SwiftExpression>,
    /// Each local the pattern binds, with what it binds it to.
    bindings: Vec<(LocalId, SwiftExpression)>,
}

/// The conditions tested before a deref of a deref pattern, and the deref, which runs once they
/// hold.
struct Stage {
    conditions: Vec<SwiftExpression>,
    derefed: Vec<Statement>,
}

impl Matched {
    /// Whether the pattern asks anything of the value, so that it may not match.
    pub(crate) fn refutable(&self) -> bool {
        !self.conditions.is_empty() || self.stages.iter().any(|stage| !stage.conditions.is_empty())
    }

    /// Drops what the pattern tests, where Rust has proved it matches whatever value reaches it:
    /// a variant it tests holds where every other variant is uninhabited.
    pub(crate) fn irrefutable(&mut self) {
        self.conditions.clear();
        for stage in &mut self.stages {
            stage.conditions.clear();
        }
    }

    /// Asks that `condition` holds.
    pub(crate) fn condition(&mut self, condition: SwiftExpression) {
        self.conditions.push(condition);
    }

    /// Whether matching reads the place: it tests or binds it.
    fn reads(&self) -> bool {
        !self.stages.is_empty() || !self.conditions.is_empty() || !self.bindings.is_empty()
    }
}

/// What tests `matched`, each test that fails running `failed`, and each deref once the tests
/// before it hold, which leaves its bindings to bind.
pub(crate) fn tested(matched: &mut Matched, failed: &[Statement], out: &mut Vec<Statement>) {
    let test = |conditions: Vec<SwiftExpression>, out: &mut Vec<Statement>| {
        if !conditions.is_empty() {
            out.push(Statement::If {
                condition: not(all(conditions)),
                then: failed.to_vec(),
                otherwise: None,
            });
        }
    };
    for stage in std::mem::take(&mut matched.stages) {
        test(stage.conditions, out);
        out.extend(stage.derefed);
    }
    test(std::mem::take(&mut matched.conditions), out);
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
        // A pattern on what a box holds tests the value the box, an object of the runtime's,
        // holds; a binding of the whole binds the box.
        if let Type::Std(StdType::Box, held) = ty
            && let Some(held) = held.first()
            && !matches!(
                pattern,
                Pattern::Wildcard | Pattern::Binding { .. } | Pattern::BindingAt { .. }
            )
        {
            return self.pattern(pattern, place.member("value"), held, span, matched);
        }
        match pattern {
            Pattern::Wildcard => Some(()),
            Pattern::Never => {
                matched.condition(SwiftExpression::Literal(Literal::Bool(false)));
                Some(())
            }
            Pattern::Binding { local, read } => {
                let bound = self.bound(*local, read, place, span)?;
                matched.bindings.push((*local, bound));
                Some(())
            }
            Pattern::BindingAt {
                local,
                read,
                pattern,
            } => {
                let bound = self.bound(*local, read, place.clone(), span)?;
                matched.bindings.push((*local, bound));
                self.pattern(pattern, place, ty, span, matched)
            }
            // What a shared reference refers to is the reference, and so is what a mutable one
            // of an object of the runtime's or of a slice does; a mutable one of anything else is
            // a `MutRef`.
            Pattern::Deref {
                pattern,
                mutability,
                pointee,
            } => {
                // An addressed reference is matched in the `MutRef` that holds it.
                let held = self.module.held_reference(&Type::Reference {
                    mutable: false,
                    pointee: rydshift_ir::types::Ty::new(pointee.clone()),
                });
                let referred = match mutability {
                    ReferenceMutability::Mutable if !lends_itself(pointee) => place.member("value"),
                    ReferenceMutability::Shared if held => place.member("value"),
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
            Pattern::Or { id, alternatives } => {
                let mut lowered = Vec::new();
                for alternative in alternatives {
                    let mut inner = Matched::default();
                    self.pattern(alternative, place.clone(), ty, span, &mut inner)?;
                    lowered.push(inner);
                }
                let staged = lowered.iter().any(|inner| !inner.stages.is_empty());
                let each = if staged {
                    self.staged_alternatives(lowered, span, matched)?
                } else {
                    lowered
                        .into_iter()
                        .map(|inner| Alternative {
                            holds: all(inner.conditions),
                            bindings: inner.bindings,
                        })
                        .collect()
                };
                self.alternatives.insert(
                    *id,
                    each.iter()
                        .map(|alternative| alternative.holds.clone())
                        .collect(),
                );
                self.alternatives_bound(&each, span, matched)?;
                if let Some(any) = each
                    .into_iter()
                    .map(|alternative| alternative.holds)
                    .reduce(|left, right| infix("||", left, right))
                {
                    matched.conditions.push(any);
                }
                Some(())
            }
            Pattern::Tuple(fields) => {
                let parts = match ty.peel_references() {
                    Type::Tuple(parts) => parts.clone(),
                    Type::Unit => Tys::new(Vec::new()),
                    Type::Never
                    | Type::Bool
                    | Type::Char
                    | Type::Str
                    | Type::Int(_)
                    | Type::Float(_)
                    | Type::Parameter(_)
                    | Type::Projection { .. }
                    | Type::Reference { .. }
                    | Type::RawPointer { .. }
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
            Pattern::Slice {
                kind,
                prefix,
                rest,
                suffix,
            } => self.slice_pattern(
                Sliced {
                    kind: *kind,
                    prefix,
                    rest: rest.as_ref(),
                    suffix,
                },
                place,
                ty,
                span,
                matched,
            ),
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
            Pattern::DerefCall {
                operand,
                call,
                mutability,
                target,
                pattern,
            } => self.deref_call(
                DerefCall {
                    operand: *operand,
                    call,
                    mutability: *mutability,
                    target,
                    pattern,
                },
                place,
                ty,
                span,
                matched,
            ),
        }
    }

    /// What `local` binds of `place` as `read` says: the value, which a shared reference is, or
    /// by mutable reference the `MutRef` of the place, or the object of the runtime's or the
    /// `MutSlice` it holds.
    fn bound(
        &mut self,
        local: LocalId,
        read: &BindingRead,
        place: SwiftExpression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        match read {
            // A binding by reference of a value held by value holds the value, which has no
            // place the back end names.
            BindingRead::Shared
                if self
                    .body
                    .local(local)
                    .is_some_and(|declared| self.module.held_reference(&declared.ty)) =>
            {
                self.value_local(local);
                Some(place)
            }
            // A slice moved or copied out of what holds it is the `MutSlice` it held, placed
            // where it was made.
            BindingRead::Move | BindingRead::Copy { .. }
                if self.body.local(local).is_some_and(|declared| {
                    self.module.addressed_reference(&declared.ty)
                        && !self.module.held_reference(&declared.ty)
                }) =>
            {
                self.hold_addressed(local);
                Some(place)
            }
            BindingRead::Move | BindingRead::Copy { .. } | BindingRead::Shared => Some(place),
            BindingRead::Relocated(storage) => {
                let ty = self.body.local(local)?.ty.clone();
                self.relocated(place, &ty, storage, span)
            }
            BindingRead::Mutable => {
                let Some(Type::Reference {
                    mutable: true,
                    pointee,
                }) = self.body.local(local).map(|declared| &declared.ty)
                else {
                    self.module.error(
                        span,
                        "rydshift: a binding by mutable reference of what is no mutable reference",
                    );
                    return None;
                };
                if lends_itself(pointee) {
                    Some(place)
                } else {
                    self.place_reference(place, pointee, span)
                }
            }
        }
    }

    /// Declares each local `matched` binds, and gives those with glue, which the code the
    /// pattern guards owns.
    pub(crate) fn bind(
        &mut self,
        matched: Matched,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<Vec<(LocalId, String)>> {
        let mut owned = Vec::new();
        for (local, value) in matched.bindings {
            let Some(declared) = self.body.local(local) else {
                self.module.error(
                    span,
                    "rydshift: a pattern binds a local its body does not declare",
                );
                return None;
            };
            let ty = declared.ty.clone();
            let glue = self.module.has_glue(&ty, declared.span)?;
            let mutable = self.variable(local);
            let swift_type = match &ty {
                Type::Reference { pointee, .. } if self.valued.contains(&local) => {
                    self.ty(pointee, span)?
                }
                _ => self.ty(&ty, span)?,
            };
            let name = self.declare(local, span);
            if glue {
                owned.push((local, name.clone()));
            }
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
        Some(owned)
    }
}

/// Whether a `&mut` of `pointee` is what it refers to: an object of the runtime's, which changes
/// in place, or a slice, whose `MutSlice` is the place of its elements.
pub(crate) fn lends_itself(pointee: &Type) -> bool {
    mutable_reference_is_object(pointee) || matches!(pointee, Type::Slice(_))
}

/// Whether a local of `ty` binds a place to write it: a mutable reference of what is no object
/// of the runtime's, which is its `MutRef`, or of a slice, whose `MutSlice` a pattern lends only
/// of a place, where a `&mut` of an object is the object.
pub(crate) fn writes_through(ty: &Type) -> bool {
    matches!(ty, Type::Reference { mutable: true, pointee } if !mutable_reference_is_object(pointee))
}

/// Whether `pattern` binds a part of the place it matches by mutable reference to write it, as
/// `writes` says of each local: a copy of the place would leave it as it was. Under a
/// dereference what it binds is what the reference refers to, which a copy reaches as well.
pub(crate) fn binds_in_place(pattern: &Pattern, writes: &impl Fn(LocalId) -> bool) -> bool {
    let within = |inner: &Pattern| binds_in_place(inner, writes);
    let bound = |local: &LocalId, read: &BindingRead| {
        matches!(read, BindingRead::Mutable) && writes(*local)
    };
    match pattern {
        Pattern::Binding { local, read } => bound(local, read),
        Pattern::BindingAt {
            local,
            read,
            pattern,
        } => bound(local, read) || within(pattern),
        Pattern::Or { alternatives, .. } => alternatives.iter().any(within),
        Pattern::Tuple(fields) | Pattern::Adt { fields, .. } | Pattern::StdAdt { fields, .. } => {
            fields.iter().any(|(_, field)| within(field))
        }
        Pattern::Slice {
            prefix,
            rest,
            suffix,
            ..
        } => {
            prefix.iter().chain(suffix).any(within)
                || rest.as_ref().is_some_and(|rest| within(&rest.pattern))
        }
        // What `deref_mut` gives a reference into is the place it is lent.
        Pattern::DerefCall {
            mutability: ReferenceMutability::Mutable,
            pattern,
            ..
        } => within(pattern),
        Pattern::Deref { .. }
        | Pattern::DerefCall {
            mutability: ReferenceMutability::Shared,
            ..
        }
        | Pattern::Wildcard
        | Pattern::Never
        | Pattern::Literal { .. }
        | Pattern::Range { .. } => false,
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
