//! How what a collection, a sum or a product is made of, or extended by, is iterated, where the
//! trait names its item by a type parameter the code's bounds pin to the iterable's own item:
//! `FromA: Extend<A>` handed an iterable of `u8` where `Self: Iterator<Item = (A, B)>` and `Self`
//! gives `(u8, u8)`. Swift's generics cannot state that `A` is `u8`, so the items are read as `A`.

use rydshift_ir::call::Proof;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{AssociatedTypeId, StdAssociatedType, Type};

use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

use super::super::runtime_type;

impl SwiftCodegen<'_> {
    /// The witness of how `taken` is iterated, handed to the method of `gathering`'s impl.
    pub(super) fn iterated_witness(
        &self,
        gathering: &Proof,
        taken: &Proof,
        span: SpanId,
    ) -> Option<SwiftType> {
        let witness = self.witness_type(taken, span)?;
        let Some(named) = gathering
            .trait_ref
            .types()
            .next()
            .filter(|item| item.mentions_parameters())
        else {
            return Some(witness);
        };
        let given = self.known_projection(&Type::Projection {
            trait_ref: Box::new(taken.trait_ref.clone()),
            associated: AssociatedTypeId::Std(StdAssociatedType::Item),
        });
        if given.is_none_or(|given| given.mentions_parameters()) {
            return Some(witness);
        }
        Some(runtime_type(
            Runtime::RecastIntoIteratorItems,
            vec![witness, self.swift_type(named, Some(span))?],
        ))
    }
}
