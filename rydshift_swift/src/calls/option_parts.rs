//! Payloads of options and results, and the iterator a result makes over its value.

use rydshift_ir::call::{Proof, TraitId};
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::items::names::method_name;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement, Type as SwiftType};

/// `Deref::deref` of `value` by `witness`, the impl's or a bound's.
pub(super) fn deref_call(witness: SwiftType, value: SwiftExpression) -> SwiftExpression {
    SwiftExpression::TypeName(witness)
        .member(&method_name("deref", TraitId::Std(StdTrait::Deref)))
        .call(vec![value])
        .tried()
}

/// What an option of `ty`, behind any references, holds.
pub(super) fn payload(ty: &Type) -> Option<&Type> {
    if let Type::Std(StdType::Option, parts) = ty.peel_references() {
        parts.first()
    } else {
        None
    }
}

impl Lowering<'_, '_> {
    /// `IntoIterator::into_iter` of `value`, dropping a result's error where it is one.
    pub(super) fn owned_into_iter(
        &mut self,
        value: SwiftExpression,
        ty: &Type,
        proofs: &[Proof],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if matches!(ty.peel_references(), Type::Std(StdType::Result, _)) {
            self.result_items(value, ty, true, span, out)
        } else {
            self.iterator_of(value, ty, proofs, span)
        }
    }

    /// An iterator of what `Ok` holds of `result`, of `ty`: its `iter`, and its `into_iter`,
    /// which are one where a borrow is what it borrows.
    pub(super) fn result_items(
        &mut self,
        result: SwiftExpression,
        ty: &Type,
        drops_error: bool,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Type::Std(StdType::Result, parts) = ty.peel_references() else {
            self.module
                .error(span, "rydshift: an iterator of a result of no result");
            return None;
        };
        if drops_error {
            out.extend(self.dropped_case("err", &result, parts.get(1), span)?);
        }
        let ok = result.member("ok").call(Vec::new());
        let made = SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new()))
            .call_labelled("optional", ok);
        if drops_error && let Some(value) = parts.first() {
            return self.module.items_dropped(made, value, span);
        }
        Some(made)
    }
}
