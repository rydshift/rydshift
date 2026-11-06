//! `join` of a slice, by the impl of `Join` its parts and separator select: text joined by text
//! into a `String`, and vectors or slices joined by an element or a slice into a `Vec`.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::proof_of;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

impl<'ir> Lowering<'ir, '_> {
    /// `[S]::join(separator)` of a slice whose parts are `part`.
    pub(super) fn slice_join(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        part: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(separator) = arguments.get(1) else {
            self.module
                .error(span, "rydshift: `join` without its separator");
            return None;
        };
        if is_text(part) {
            if !is_shared(&separator.ty, &Type::Str) {
                return self
                    .module
                    .unsupported(Some(span), "`join` of text by a separator of this type");
            }
            let values = self.operands(arguments.iter(), out)?;
            return Some(Runtime::Str.value().member("join").call(values).tried());
        }
        let Some(element) = elements_of(part) else {
            return self
                .module
                .unsupported(Some(span), "`join` of parts of this type");
        };
        // An element is joined by itself, and a slice by its elements.
        let name = if is_shared(&separator.ty, element) {
            "join"
        } else if is_shared(&separator.ty, &Type::Slice(Box::new(element.clone()))) {
            "joinSlice"
        } else {
            return self
                .module
                .unsupported(Some(span), "`join` by a separator of this type");
        };
        // What was cloned is dropped as a clone panics, which the runtime does not do.
        if self.module.has_glue(element, span)? {
            return self.module.unsupported(
                Some(span),
                "`join` of elements with a destructor into a vector",
            );
        }
        let Some(proof) = proof_of(&call.proofs, StdTrait::Clone) else {
            self.module
                .error(span, "rydshift: `join` without the `Clone` it clones by");
            return None;
        };
        let witness = self.module.witness_type(proof, span)?;
        let slices = Runtime::Slices.ty(vec![self.ty(part, span)?]);
        let mut values = self.operands(arguments.iter(), out)?;
        values.push(SwiftExpression::Metatype(witness));
        values.push(self.vec_growth(call.layouts, span)?);
        Some(
            SwiftExpression::TypeName(slices)
                .member(name)
                .call(values)
                .tried(),
        )
    }
}

/// Whether `part` is text a slice of it is joined into a `String` from: a `String` or a `&str`.
fn is_text(part: &Type) -> bool {
    matches!(part, Type::Std(StdType::String, _)) || is_shared(part, &Type::Str)
}

/// Whether `ty` is a shared reference to `pointee`.
fn is_shared(ty: &Type, pointee: &Type) -> bool {
    matches!(ty, Type::Reference { mutable: false, pointee: referred } if **referred == *pointee)
}

/// The elements of a vector or a slice a slice of it is joined into a `Vec` from.
fn elements_of(part: &Type) -> Option<&Type> {
    if let Type::Std(StdType::Vec, arguments) = part {
        return arguments.first();
    }
    if let Type::Reference {
        mutable: false,
        pointee,
    } = part
        && let Type::Slice(element) = pointee.as_ref()
    {
        return Some(element.as_ref());
    }
    None
}
