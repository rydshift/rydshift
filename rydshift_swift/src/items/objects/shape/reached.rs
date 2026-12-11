//! The shape of a trait's object, reporting why it is not translated, and whether the object
//! calls a method of the value it is made of.

use super::{Inherited, ObjectShape, ShapeRefusal};
use crate::SwiftCodegen;
use rydshift_ir::call::{Proof, TraitId};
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

    /// Whether `method`, which `proof` proves the impl of by a trait object's vtable, declares
    /// bounds of its own, whose witnesses it is handed through the object's witness.
    pub(crate) fn object_method_bounded(&self, proof: &Proof, method: SymbolId) -> bool {
        let TraitId::User(called) = proof.trait_ref.trait_id else {
            return false;
        };
        self.object_shape(called).is_ok_and(|shape| {
            shape
                .methods
                .iter()
                .any(|held| held.method.symbol == method && held.bounded)
        })
    }

    /// Whether `proof`'s trait, of a trait object's vtable, takes a parameter as a function, which
    /// its object's protocol takes as the trait's does: a call through the object is a call of
    /// the object's witness, handed what a call through a bound hands, where it has one.
    pub(crate) fn object_trait_erases(&self, proof: &Proof) -> bool {
        let TraitId::User(called) = proof.trait_ref.trait_id else {
            return false;
        };
        self.object_shape(called)
            .is_ok_and(|shape| shape.complete && !self.erased_trait_parameters(&shape).is_empty())
    }

    /// Whether `Any` is a supertrait of `shape`'s trait, directly or through one of the crate's.
    pub(crate) fn object_holds_any(&self, shape: &ObjectShape<'_>) -> bool {
        shape
            .supertraits
            .iter()
            .any(|supertrait| match supertrait.inherited {
                Inherited::Any => true,
                Inherited::User(symbol) => self
                    .object_shape(symbol)
                    .is_ok_and(|inherited| self.object_holds_any(&inherited)),
                // One the object views the value as holds it in its own object.
                Inherited::Iterator
                | Inherited::Error
                | Inherited::Standard(_)
                | Inherited::Held
                | Inherited::Viewed(_) => false,
            })
    }

    /// Whether `Error` is a supertrait of `shape`'s trait, directly or through one of the crate's:
    /// a `dyn Error` made of its object downcasts by the identity of the value's type.
    pub(crate) fn object_holds_error(&self, shape: &ObjectShape<'_>) -> bool {
        shape
            .supertraits
            .iter()
            .any(|supertrait| match supertrait.inherited {
                Inherited::Error => true,
                Inherited::User(symbol) => self
                    .object_shape(symbol)
                    .is_ok_and(|inherited| self.object_holds_error(&inherited)),
                Inherited::Iterator
                | Inherited::Any
                | Inherited::Standard(_)
                | Inherited::Held
                | Inherited::Viewed(_) => false,
            })
    }

    /// Whether a trait object of the trait `symbol` calls a method of the value it is made of.
    pub(crate) fn object_reads(&self, symbol: SymbolId) -> bool {
        self.object_shape(symbol).is_ok_and(|shape| {
            !shape.methods.is_empty()
                || !shape.formats.is_empty()
                || !shape.callables.is_empty()
                || shape
                    .supertraits
                    .iter()
                    .any(|supertrait| match supertrait.inherited {
                        Inherited::User(symbol) | Inherited::Viewed(symbol) => {
                            self.object_reads(symbol)
                        }
                        Inherited::Any
                        | Inherited::Iterator
                        | Inherited::Error
                        | Inherited::Standard(_) => true,
                        // Rust calls no method of a supertrait whose methods take the value.
                        Inherited::Held => false,
                    })
        })
    }
}
