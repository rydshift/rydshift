//! What a pattern's binding holds of what it matches.

use rydshift_ir::pattern::BindingRead;
use rydshift_ir::symbol::{LocalId, SpanId};
use rydshift_ir::types::Type;

use super::super::Lowering;
use super::{Matched, lends_itself};
use crate::swift::Expression as SwiftExpression;

impl<'ir> Lowering<'ir, '_> {
    /// What `local` binds of `place` as `read` says: the value, which a shared reference is, or
    /// by mutable reference the `MutRef` of the place, or the object of the runtime's or the
    /// `MutSlice` it holds.
    pub(super) fn bound(
        &mut self,
        local: LocalId,
        read: &BindingRead,
        place: SwiftExpression,
        span: SpanId,
        matched: &Matched,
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
                    let made = self.place_reference(place, pointee, span)?;
                    let behind = matched
                        .places
                        .iter()
                        .find_map(|(placed, lying)| (*placed == local).then(|| lying.clone()));
                    Some(match self.known_place(local).or(behind) {
                        Some(lying) => made.member("placed").call_labelled("at", lying),
                        None => made,
                    })
                }
            }
        }
    }
}
