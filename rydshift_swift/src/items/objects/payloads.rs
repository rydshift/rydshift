//! The `Box<dyn Error>` of a payload of an `io::Error` that crosses to the crate's island as its
//! value: made through the runtime's `IslandPayloads`, which keeps how the value is written and
//! registers, by rustc's identity of its type, how to make the object of one the island gives
//! back.

use rydshift_ir::call::{Proof, TypeIdentity};
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::errors::error_object;
use super::made::{Making, Pointer};
use super::standard::Principal;
use super::standard_kinds::Standard;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::runtime::thrown::panics;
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
            .find(|(payload, _)| payload == symbol)
            .map(|(_, identity)| *identity)
    }

    /// `value`, of `source`, whose identity is `identity`, as the `Box<dyn Error>` made of it by
    /// the impl `proof` selects, its layout `layout`: the object a maker closure makes of the
    /// value, which the runtime calls again for one the island gives back.
    pub(super) fn payload_error(
        &mut self,
        value: SwiftExpression,
        source: &Type,
        identity: TypeIdentity,
        proof: &Proof,
        layout: SwiftExpression,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let target = Type::Std(StdType::Box, vec![error_object()]);
        let codec = self.module.island_codec(source, span)?;
        let boxed = Type::Std(StdType::Box, vec![source.clone()]);
        let making = Making {
            pointer: Pointer::Boxed,
            pointer_type: &boxed,
            concrete: source,
            owned: Some(source),
            layout: Some(layout),
            value: SwiftExpression::TypeName(self.ty(&boxed, span)?)
                .call(vec![SwiftExpression::name(PAYLOAD)]),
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
        let make = SwiftExpression::Closure {
            params: vec![(PAYLOAD.to_owned(), self.ty(source, span)?)],
            throws: Some(panics()),
            output: self.ty(&target, span)?,
            body,
        };
        Some(
            Runtime::IslandPayloads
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
}
