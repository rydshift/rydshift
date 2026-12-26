//! `Box::from_raw`: the box the pointer of what it held lies in. The pointer is what `Box::leak`
//! lent, made a pointer, so the box is taken back from the reference it was (`RawBoxes.swift`).

use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::Lowering;
use crate::runtime::Runtime;
use crate::swift::Expression as SwiftExpression;
use crate::types::mutable_reference_is_object;

impl Lowering<'_, '_> {
    /// `Box::from_raw(pointer)`, of the box type `ty`.
    pub(super) fn box_from_raw(
        &mut self,
        pointer: SwiftExpression,
        ty: &Type,
        span: SpanId,
    ) -> Option<SwiftExpression> {
        let held = match ty {
            Type::Std(StdType::Box, held) => held.first(),
            _ => None,
        };
        let Some(held) = held else {
            self.module
                .error(span, "rydshift: `Box::from_raw` of no box");
            return None;
        };
        let place = |pointer| {
            Runtime::RawPointers
                .value()
                .member("place")
                .call(vec![pointer])
        };
        let forced = SwiftExpression::Forced(Box::new(pointer.clone()));
        Some(match held {
            Type::Slice(_) => forced.member("boxedFromRaw"),
            Type::Unit => SwiftExpression::TypeName(self.ty(ty, span)?)
                .member("fromRaw")
                .call(vec![
                    Runtime::RawPointers
                        .value()
                        .member("unitPlace")
                        .call(vec![pointer]),
                ]),
            // A box of a function is its `Owning`, which the leak lent in a place of its own.
            _ if self.module.callable_signature(held).is_some() => place(pointer).member("value"),
            // An object lies in itself, which a box of it keeps.
            _ if mutable_reference_is_object(held) => {
                SwiftExpression::TypeName(self.ty(ty, span)?).call(vec![forced])
            }
            Type::Str => SwiftExpression::TypeName(self.ty(ty, span)?)
                .member("fromRaw")
                .call(vec![forced]),
            _ => SwiftExpression::TypeName(self.ty(ty, span)?)
                .member("fromRaw")
                .call(vec![place(pointer)]),
        })
    }
}
