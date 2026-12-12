//! A value crossed toward one side, the two sides of a crossing, and what a call gives back.

use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::{GivenBack, Instantiation, Toward};
use crate::body::Lowering;
use crate::runtime::thrown::panics;
use crate::swift::throws::{expression_throws, may_throw};
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

impl<'ir> Lowering<'ir, '_> {
    /// `value` as a constant the code after it reads as it is.
    pub(super) fn settle(
        &mut self,
        value: SwiftExpression,
        out: &mut Vec<Statement>,
    ) -> SwiftExpression {
        if self.settled(&value) {
            value
        } else {
            self.spill(value, out)
        }
    }

    /// The closure that crosses a value of `declared` toward `toward`, which a map hands each.
    pub(super) fn crossing(
        &mut self,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let (from, to) = self.sides(declared, instantiation, toward, span)?;
        let name = self.fresh("crossing");
        let mut body = Vec::new();
        let crossed = self.crossed(
            SwiftExpression::name(&name),
            declared,
            instantiation,
            toward,
            span,
            &mut body,
        )?;
        let throws = may_throw(&body) || expression_throws(&crossed);
        // Swift's compiler crashes on a closure that throws `Panic` given straight as a value of
        // a generic type, as a map's: it is held in a constant of its type first.
        let held = self.fresh("crossed");
        body.push(Statement::Let {
            name: held.clone(),
            ty: Some(to.clone()),
            value: Some(crossed),
        });
        body.push(Statement::Return(Some(SwiftExpression::name(&held))));
        Some(SwiftExpression::Closure {
            params: vec![(name, from)],
            throws: throws.then(panics),
            output: to,
            body,
        })
    }

    /// The Swift types a value of `declared` crosses from and to, toward `toward`.
    pub(super) fn sides(
        &self,
        declared: &Type,
        instantiation: &Instantiation,
        toward: Toward,
        span: SpanId,
    ) -> Option<(SwiftType, SwiftType)> {
        let declared = instantiation.declared_value(declared).unwrap_or(declared);
        let callee = self.module.callee_type(declared, instantiation, span)?;
        let caller = self.ty(&instantiation.instantiated(declared), span)?;
        Some(match toward {
            Toward::Callee => (caller, callee),
            Toward::Caller => (callee, caller),
        })
    }

    /// `target`, a place of what `given` says, as the place of the same value as its caller holds
    /// it: what is written to it is crossed back.
    pub(crate) fn given_place(
        &mut self,
        target: SwiftExpression,
        given: &GivenBack,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let place = self.crossed_target(
            target,
            &given.declared,
            &given.instantiation,
            Toward::Caller,
            span,
        )?;
        Some(place.member("value"))
    }

    /// What a call of a function the crate gives back, as its caller holds it.
    pub(crate) fn given_back(
        &mut self,
        value: SwiftExpression,
        given: Option<GivenBack>,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(given) = given else {
            return Some(value);
        };
        self.crossed(
            value,
            &given.declared,
            &given.instantiation,
            Toward::Caller,
            span,
            out,
        )
    }
}
