//! The locals that hold addressed references, each followed to where its place is read or it is
//! handed on: one that may hold a reference of no address is refused there.

use oxc_ast::ast::Expression as JsExpression;
use rydshift_ir::places::{Keeping, KeptReferences, Parameter, Use};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::super::TsCodegen;
use super::super::super::runtime::RuntimeValue;
use super::called::Handed;

impl<'a> TsCodegen<'_, 'a> {
    /// Where the place the addressed reference local `local` refers to lies, read at `span`.
    pub(crate) fn addressed_place(
        &self,
        local: LocalId,
        pointee: &Type,
        span: SpanId,
    ) -> Option<JsExpression<'a>> {
        let name = self.local_name(local)?;
        self.use_addressed(local, pointee, span);
        Some(self.held_place(self.js.ident(&name), pointee))
    }

    /// Where what `reference`, an addressed reference to `pointee`, refers to lies: an object generic
    /// code is handed lies in itself, and has no place of its own.
    pub(crate) fn held_place(
        &self,
        reference: JsExpression<'a>,
        pointee: &Type,
    ) -> JsExpression<'a> {
        let place = if self.of_either_form(pointee) {
            "genericPlace"
        } else {
            "placeOf"
        };
        self.js
            .call(self.runtime_member(RuntimeValue::Ptr, place), [reference])
    }

    /// Starts the addressed locals of a body: none.
    pub(crate) fn start_addressed_locals(&self) {
        *self.addressed_locals.borrow_mut() = KeptReferences::default();
        self.valued_locals.borrow_mut().clear();
        self.returns_addressed.set(false);
    }

    /// `made`, a `Ref` of no address, kept where `keeping` says: a local that holds it is followed,
    /// and one handed elsewhere is refused where the crate reads such addresses.
    pub(super) fn unplaced_addressed(
        &self,
        made: JsExpression<'a>,
        pointee: &Type,
        keeping: Keeping,
        span: SpanId,
    ) -> JsExpression<'a> {
        match keeping {
            Keeping::Local(local) => self.taint_addressed(local),
            Keeping::Elsewhere => {
                let to = match self.handed_on(span) {
                    Some(Handed::Unread) => return made,
                    Some(Handed::To(parameter)) => Some(parameter),
                    None => None,
                };
                self.addresses.borrow_mut().refuse(Use {
                    pointee: pointee.clone(),
                    span,
                    to,
                });
            }
        }
        made
    }

    /// `to` is given the reference `from` holds.
    pub(super) fn copy_addressed(&self, from: LocalId, to: LocalId) {
        let refused = self.addressed_locals.borrow_mut().copied(from, to);
        for used in refused {
            self.addresses.borrow_mut().refuse(used);
        }
    }

    /// The place `local` refers to is read, or `local` is handed on, at `span`.
    pub(crate) fn use_addressed(&self, local: LocalId, pointee: &Type, span: SpanId) {
        self.hand_addressed(local, pointee, span, None);
    }

    /// The same, where `local` is handed on to the parameter `to`, or anywhere else.
    pub(super) fn hand_addressed(
        &self,
        local: LocalId,
        pointee: &Type,
        span: SpanId,
        to: Option<Parameter>,
    ) {
        let used = Use {
            pointee: pointee.clone(),
            span,
            to,
        };
        let refused = self.addressed_locals.borrow_mut().used(local, used.clone());
        if refused {
            self.addresses.borrow_mut().refuse(used);
        }
    }

    /// `local`, of an addressed reference, holds the value it refers to, which has no place the
    /// back end names: a `Ref` made of it is followed to where its place is read.
    pub(crate) fn value_addressed(&self, local: LocalId) {
        let mut valued = self.valued_locals.borrow_mut();
        if !valued.contains(&local) {
            valued.push(local);
        }
    }

    /// `local` may hold a reference of no address.
    pub(crate) fn taint_addressed(&self, local: LocalId) {
        let refused = self.addressed_locals.borrow_mut().unplaced_in(local);
        for used in refused {
            self.addresses.borrow_mut().refuse(used);
        }
    }
}
