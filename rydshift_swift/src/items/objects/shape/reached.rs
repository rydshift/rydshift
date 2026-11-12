//! The shape of a trait's object, reporting why it is not translated, and whether the object
//! calls a method of the value it is made of.

use super::{Inherited, ObjectShape, ShapeRefusal};
use crate::SwiftCodegen;
use rydshift_ir::symbol::{SpanId, SymbolId};

impl<'ir> SwiftCodegen<'ir> {
    /// `object_shape`, reporting at `span` why it is not translated.
    pub(crate) fn object_shape_at(
        &self,
        symbol: SymbolId,
        span: Option<SpanId>,
    ) -> Option<ObjectShape<'ir>> {
        match self.object_shape(symbol) {
            Ok(shape) => Some(shape),
            Err(ShapeRefusal::Unsupported(reason)) => self.unsupported(span, reason),
            Err(ShapeRefusal::Internal(message)) => {
                self.error_at(span, message);
                None
            }
        }
    }

    /// Whether a trait object of the trait `symbol` calls a method of the value it is made of.
    pub(crate) fn object_reads(&self, symbol: SymbolId) -> bool {
        self.object_shape(symbol).is_ok_and(|shape| {
            !shape.methods.is_empty()
                || !shape.formats.is_empty()
                || shape
                    .supertraits
                    .iter()
                    .any(|supertrait| match supertrait.inherited {
                        Inherited::User(symbol) => self.object_reads(symbol),
                        Inherited::Any | Inherited::Iterator => true,
                    })
        })
    }
}
