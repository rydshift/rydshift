//! Where what a pin pins lies, which a shared pin made of it keeps.

use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

/// How a shared pin made of another pin refers to what that one pins.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum PinnedPlace {
    /// As the `MutRef` a pinned `&mut` is, which keeps where it lies.
    Kept,
    /// As a `MutRef` of what a pinned box holds, which lies where the box keeps it.
    Boxed,
}

impl Lowering<'_, '_> {
    /// The `MutRef` of what `boxed`, a box of `held`, holds, where the box keeps it.
    pub(crate) fn changed_in_box(
        &mut self,
        boxed: SwiftExpression,
        held: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !self.module.addressed_pointee(held) {
            return self.place_reference(boxed.member("value"), held, span);
        }
        let boxed = self.spill(boxed, out);
        let lying = Runtime::RawPointers
            .value()
            .member("placeAddress")
            .call_labelled("ofBox", boxed.clone());
        Some(
            self.place_reference(boxed.member("value"), held, span)?
                .member("placed")
                .call_labelled("at", lying),
        )
    }

    /// How the shared reference the `as_ref` or `into_ref` of `pin` gives keeps where what it refers
    /// to lies, where the crate reads the addresses of references to it. `None` for any other pin.
    pub(crate) fn placed_pin(&self, pin: &Expression) -> Option<PinnedPlace> {
        let Type::Std(StdType::Pin, pinned) = pin.ty.peel_references() else {
            return None;
        };
        match pinned.first()? {
            Type::Reference {
                mutable: true,
                pointee,
            } => self
                .module
                .addressed_pointee(pointee)
                .then_some(PinnedPlace::Kept),
            Type::Std(StdType::Box, held) => self
                .module
                .addressed_pointee(held.first()?)
                .then_some(PinnedPlace::Boxed),
            _ => None,
        }
    }
}
