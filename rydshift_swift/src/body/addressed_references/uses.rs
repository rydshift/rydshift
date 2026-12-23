//! What becomes of an addressed reference of no place: kept in a local, whose uses then refuse it, or
//! refused where its place may be read.

use rydshift_ir::places::{Keeping, Use};
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::Lowering;
use crate::swift::Expression as SwiftExpression;

impl Lowering<'_, '_> {
    /// `made`, a `MutRef` of no address, kept where `keeping` says.
    pub(super) fn unplaced_addressed(
        &self,
        made: SwiftExpression,
        pointee: &Type,
        keeping: Keeping,
        span: SpanId,
    ) -> SwiftExpression {
        match keeping {
            Keeping::Local(local) => self.taint_addressed(local),
            Keeping::Elsewhere if self.unread.contains(&span) => {}
            Keeping::Elsewhere => self.refuse(Use {
                pointee: pointee.clone(),
                span,
                to: self.handed_to,
            }),
        }
        made
    }

    /// `local` may hold a reference of no place, which each use of its place then refuses.
    pub(crate) fn taint_addressed(&self, local: LocalId) {
        let refused = self.kept_references.borrow_mut().unplaced_in(local);
        for used in refused {
            self.module.context.addresses.borrow_mut().refuse(used);
        }
    }

    /// `to` is given the reference `from` holds.
    pub(super) fn copy_addressed(&self, from: LocalId, to: LocalId) {
        let refused = self.kept_references.borrow_mut().copied(from, to);
        for used in refused {
            self.refuse(used);
        }
    }

    /// The place `local` refers to is read, or `local` is handed on, at `span`: to the parameter
    /// the reference being lowered is handed to, where it is one of the crate's.
    pub(crate) fn use_addressed(&self, local: LocalId, pointee: &Type, span: SpanId) {
        let used = Use {
            pointee: pointee.clone(),
            span,
            to: self.handed_to,
        };
        if self.kept_references.borrow_mut().used(local, used.clone()) {
            self.refuse(used);
        }
    }

    /// A use of a reference of no place, refused where its place may be read.
    pub(super) fn refuse(&self, used: Use) {
        if let Some(item) = self.yielding {
            self.taint_addressed(item);
            return;
        }
        self.module.context.addresses.borrow_mut().refuse(used);
    }
}
