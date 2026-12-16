//! `ToString::to_string`, `ToOwned::to_owned` and `ToOwned::clone_into`: text made a string
//! directly, anything else through its impl.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Type, Tys};

use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Literal, Statement};
use crate::types::changed_in_place;

/// Whether `ty`, a type behind any references, is text: a `str` or a `String`.
fn text(ty: &Type) -> bool {
    matches!(
        ty.peel_references(),
        Type::Str | Type::Std(StdType::String, _)
    )
}

/// Whether the standard library's `to_string` of `ty` is its text made a string: `String`, and
/// `str` through as many as twelve shared references.
fn text_to_string(ty: &Type) -> bool {
    let mut depth = 0_usize;
    let mut current = ty;
    while let Type::Reference {
        mutable: false,
        pointee,
    } = current
    {
        depth = depth.saturating_add(1);
        current = pointee;
    }
    (*current == Type::Str && depth <= 12)
        || (matches!(current, Type::Std(StdType::String, _)) && depth == 0)
}

impl<'ir> Lowering<'ir, '_> {
    /// A call of `ToString::to_string` of `arguments`: text's own string, or what its `Display`
    /// writes.
    pub(super) fn std_to_string(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let self_type = call.type_arguments.first();
        if self_type.is_some_and(text_to_string) {
            let value = self.one(arguments, span, out)?;
            return Some(self.owned_text(value, self_type));
        }
        let Some(display) = call.proofs.first().and_then(|proof| proof.nested.first()) else {
            self.module.error(
                span,
                "rydshift: a standard `ToString` call has no nested `Display` proof",
            );
            return None;
        };
        let witness = self.module.witness_type(display, span)?;
        let value = self.one(arguments, span, out)?;
        Some(
            Runtime::RustString
                .value()
                .member("displayed")
                .call(vec![value, SwiftExpression::Metatype(witness)])
                .tried(),
        )
    }

    /// A call of `ToOwned::to_owned` of `arguments`. What the standard library's `ToOwned` makes,
    /// a clone or a vector of clones, is dropped as far as it was made where a clone panics.
    pub(super) fn std_to_owned(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let self_type = call.type_arguments.first();
        if self_type.is_some_and(text) {
            let value = self.one(arguments, span, out)?;
            return Some(self.owned_text(value, self_type));
        }
        let (Some(proof), Some(borrowed)) = (call.proofs.first(), self_type) else {
            self.module
                .error(span, "rydshift: a call of `ToOwned` without its impl");
            return None;
        };
        let owned = match borrowed {
            Type::Slice(element) => {
                Type::Std(StdType::Vec, Tys::new(vec![element.as_ref().clone()]))
            }
            Type::Unit
            | Type::Never
            | Type::Bool
            | Type::Char
            | Type::Str
            | Type::Int(_)
            | Type::Float(_)
            | Type::Reference { .. }
            | Type::RawPointer { .. }
            | Type::Tuple(_)
            | Type::Array { .. }
            | Type::Function { .. }
            | Type::TraitObject(_)
            | Type::Adt(..)
            | Type::Std(..)
            | Type::Parameter(_)
            | Type::Projection { .. }
            | Type::Host(_) => borrowed.clone(),
        };
        let witness = self.module.owned_witness(proof, span)?;
        let value = self.one(arguments, span, out)?;
        let dropping = self
            .glue_drop(&owned, span)?
            .unwrap_or(SwiftExpression::Literal(Literal::Nil));
        Some(
            SwiftExpression::TypeName(witness)
                .member("toOwned")
                .call(vec![value, dropping])
                .tried(),
        )
    }

    /// A call of `ToOwned::clone_into` of `arguments`, the value and the place it is cloned into,
    /// through the impl's witness, which is handed the place and what drops what it writes over.
    pub(super) fn std_clone_into(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (Some(proof), [value, target]) = (call.proofs.first(), arguments) else {
            self.module.error(
                span,
                "rydshift: a call of `ToOwned::clone_into` without its impl or its operands",
            );
            return None;
        };
        let Type::Reference { pointee: owned, .. } = &target.ty else {
            self.module.error(
                span,
                "rydshift: `ToOwned::clone_into` of no place to clone into",
            );
            return None;
        };
        let witness = self.module.owned_witness(proof, span)?;
        let mut values = self.operands([value, target].into_iter(), out)?.into_iter();
        let (Some(value), Some(target)) = (values.next(), values.next()) else {
            self.module.error(
                span,
                "rydshift: a call of `ToOwned::clone_into` without its operands",
            );
            return None;
        };
        // A `&mut` of an object of the runtime's that changes in place is the object.
        let place = if changed_in_place(owned) {
            Runtime::MutRef.value().member("of").call(vec![target])
        } else {
            target
        };
        let dropping = self
            .glue_drop(owned, span)?
            .unwrap_or(SwiftExpression::Literal(Literal::Nil));
        Some(
            SwiftExpression::TypeName(witness)
                .member("cloneInto")
                .call(vec![value, place, dropping])
                .tried(),
        )
    }
}
