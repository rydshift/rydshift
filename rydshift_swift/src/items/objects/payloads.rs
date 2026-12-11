//! The `Box<dyn Error>` of a payload of an `io::Error` that crosses to the crate's island as its
//! value: made through the runtime's `IslandPayloads`, which keeps how the value is written, and
//! registered there by rustc's identity of its type before any island call, with how to make the
//! object of one the island gives back.

use rydshift_ir::call::{Proof, TypeIdentity};
use rydshift_ir::island::payloads::IslandPayload;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use super::errors::{boxed_error_layout, error_object, error_proof};
use super::made::{HeldLayout, Making, Pointer};
use super::standard::Principal;
use super::standard_kinds::Standard;
use crate::body::Lowering;
use crate::runtime::thrown::panics;
use crate::runtime::{IslandType, Runtime};
use crate::swift::{Expression as SwiftExpression, Literal, Statement};

/// What the maker of the object calls the value it is made of.
const PAYLOAD: &str = "payload";

impl Lowering<'_, '_> {
    /// rustc's identity of `source`, where it is a type of the crate's whose values cross to its
    /// island as the payload of an `io::Error`.
    pub(super) fn payload_identity(&self, source: &Type) -> Option<TypeIdentity> {
        let Type::Adt(symbol, arguments, _) = source else {
            return None;
        };
        if !arguments.is_empty() {
            return None;
        }
        self.module
            .context
            .krate
            .island_payloads
            .iter()
            .find(|payload| payload.symbol == *symbol)
            .map(|payload| payload.identity)
    }

    /// `value`, of `source`, whose identity is `identity`, as the `Box<dyn Error>` made of it by
    /// the impl `proof` selects, its layout `layout`: the object a maker closure makes of the
    /// value, which carries how the value is written to the island.
    pub(super) fn payload_error(
        &mut self,
        value: SwiftExpression,
        source: &Type,
        identity: TypeIdentity,
        proof: &Proof,
        layout: HeldLayout,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let codec = self.module.island_codec(source, span)?;
        let make = self.payload_maker(source, proof, layout, span)?;
        Some(
            Runtime::Island(IslandType::Payloads)
                .value()
                .member("made")
                .call(vec![
                    SwiftExpression::Literal(Literal::String(identity.to_string())),
                    value,
                    codec,
                    make,
                ])
                .tried(),
        )
    }

    /// The registration of how to make the error object of `payload` the island gives back as its
    /// value, which the program makes before it calls the island: the island gives one as a value
    /// only of a type the program has registered.
    pub(crate) fn payload_registration(
        &mut self,
        payload: &IslandPayload,
    ) -> Option<SwiftExpression> {
        let span = payload.span;
        let source = Type::Adt(payload.symbol, Tys::new(Vec::new()), Box::default());
        let proofs = std::slice::from_ref(&payload.boxed);
        let Some(proof) = error_proof(proofs, &source) else {
            self.module.error(
                span,
                "rydshift: the payload of an `io::Error` without its `Error` proof",
            );
            return None;
        };
        let Some(site) = boxed_error_layout(proofs, &source) else {
            self.module.error(
                span,
                "rydshift: the payload of an `io::Error` without the layout of the error it boxes",
            );
            return None;
        };
        let layout = self.module.held_layout(site, span)?;
        let codec = self.module.island_codec(&source, span)?;
        let make = self.payload_maker(&source, proof, layout, span)?;
        Some(
            Runtime::Island(IslandType::Payloads)
                .value()
                .member("registered")
                .call(vec![
                    SwiftExpression::Literal(Literal::String(payload.identity.to_string())),
                    codec,
                    make,
                ]),
        )
    }

    /// The closure that makes the error object of a value of `source` by the impl `proof`
    /// selects, its layout `layout`.
    fn payload_maker(
        &mut self,
        source: &Type,
        proof: &Proof,
        layout: HeldLayout,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let target = Type::Std(StdType::Box, Tys::new(vec![error_object()]));
        let boxed = Type::Std(StdType::Box, Tys::new(vec![source.clone()]));
        let making = Making {
            pointer: Pointer::Boxed,
            pointer_type: &boxed,
            concrete: source,
            owned: Some(source),
            layout,
            value: SwiftExpression::TypeName(self.ty(&boxed, span)?)
                .call(vec![SwiftExpression::name(PAYLOAD)]),
            address: None,
        };
        let mut body = Vec::new();
        let object = self.made_trait_object(
            Principal::Standard(Standard::Error),
            proof,
            making,
            &target,
            span,
            &mut body,
        )?;
        body.push(Statement::Return(Some(object)));
        Some(SwiftExpression::Closure {
            params: vec![(PAYLOAD.to_owned(), self.ty(source, span)?)],
            throws: Some(panics()),
            output: self.ty(&target, span)?,
            body,
        })
    }
}
