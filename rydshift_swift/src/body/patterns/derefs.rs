//! Deref patterns on what is no box: the place matched is lent to its `Deref::deref`, or its
//! `DerefMut::deref_mut`, once what is tested before it holds, and the pattern is matched against
//! what the call gives a reference to.

use rydshift_ir::expression::Expression;
use rydshift_ir::pattern::{Pattern, ReferenceMutability};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::{Matched, Stage, lends_itself};
use crate::body::Lowering;
use crate::swift::{Expression as SwiftExpression, Statement};

/// A deref pattern: `call` is handed `operand`, a reference of the place matched as
/// `mutability` says, and gives a reference to what `pattern`, of `target`, is matched against.
pub(super) struct DerefCall<'ir> {
    pub(super) operand: LocalId,
    pub(super) call: &'ir Expression,
    pub(super) mutability: ReferenceMutability,
    pub(super) target: &'ir Type,
    pub(super) pattern: &'ir Pattern,
}

impl<'ir> Lowering<'ir, '_> {
    /// What a deref pattern asks of `place`, a value of `ty`: once what is tested before it
    /// holds, `place` is lent to the call of `Deref::deref` or `DerefMut::deref_mut`, once, and
    /// its pattern matched against what that gives a reference to.
    pub(super) fn deref_call(
        &mut self,
        deref: DerefCall<'ir>,
        place: SwiftExpression,
        ty: &Type,
        span: SpanId,
        matched: &mut Matched,
    ) -> Option<()> {
        let mut derefed = Vec::new();
        let lent = match deref.mutability {
            ReferenceMutability::Mutable if !lends_itself(ty) => {
                self.place_reference(place, ty, span)?
            }
            ReferenceMutability::Mutable | ReferenceMutability::Shared => place,
        };
        let Some(declared) = self.body.local(deref.operand) else {
            self.module.error(
                span,
                "rydshift: a deref pattern lends a local its body does not declare",
            );
            return None;
        };
        let lent_type = self.ty(&declared.ty, span)?;
        let operand = self.declare(deref.operand, span);
        derefed.push(Statement::Let {
            name: operand,
            ty: Some(lent_type),
            value: Some(lent),
        });
        let given = self.value(deref.call, &mut derefed)?;
        let name = self.fresh("derefed");
        let referred = match deref.mutability {
            ReferenceMutability::Mutable if !lends_itself(deref.target) => {
                SwiftExpression::name(&name).member("value")
            }
            ReferenceMutability::Mutable | ReferenceMutability::Shared => {
                SwiftExpression::name(&name)
            }
        };
        let mut inner = Matched::default();
        self.pattern(deref.pattern, referred, deref.target, span, &mut inner)?;
        // A pattern that reads nothing of what the call gives runs the call all the same.
        derefed.push(if inner.reads() {
            Statement::Let {
                name,
                // The pattern reads the value of what it is lent.
                ty: Some(match &deref.call.ty {
                    Type::Reference { pointee, .. }
                        if self.module.held_reference(&deref.call.ty) =>
                    {
                        self.ty(pointee, span)?
                    }
                    ty => self.ty(ty, span)?,
                }),
                value: Some(given),
            }
        } else {
            Statement::Assign {
                target: SwiftExpression::name("_"),
                value: given,
            }
        });
        matched.stages.push(Stage {
            conditions: std::mem::take(&mut matched.conditions),
            derefed,
        });
        matched.stages.extend(inner.stages);
        matched.conditions.extend(inner.conditions);
        matched.bindings.extend(inner.bindings);
        matched.places.extend(inner.places);
        Some(())
    }
}
