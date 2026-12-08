//! `join` of a slice, by the impl of `Join` its parts and separator select: text joined by text
//! into a `String`, and values borrowing slices joined by an element or a slice into a `Vec`.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::{Ty, Type};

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
                self.module.error(
                    span,
                    "rydshift: resolved text joining has a separator other than `&str`",
                );
                return None;
            }
            let values = self.operands(arguments.iter(), out)?;
            return Some(Runtime::Str.value().member("join").call(values).tried());
        }
        let borrowing = proof_of(&call.proofs, StdTrait::View(ViewTrait::Borrow));
        let borrowed = borrowing.and_then(|proof| proof.trait_ref.types().next());
        if borrowed == Some(&Type::Str) {
            if !is_shared(&separator.ty, &Type::Str) {
                self.module.error(
                    span,
                    "rydshift: resolved text joining has a separator other than `&str`",
                );
                return None;
            }
            let Some(borrowing) = borrowing else {
                self.module.error(
                    span,
                    "rydshift: text joining without its `Borrow<str>` impl",
                );
                return None;
            };
            let mut values = self.operands(arguments.iter(), out)?;
            values.push(SwiftExpression::Metatype(
                self.module.witness_type(borrowing, span)?,
            ));
            return Some(
                Runtime::Str
                    .value()
                    .member("joinBorrowed")
                    .call(values)
                    .tried(),
            );
        }
        let (element, borrowed_parts) = match (elements_of(part), borrowed) {
            (Some(element), _) => (element, false),
            (None, Some(Type::Slice(element))) => (element.as_ref(), true),
            (None, Some(_) | None) => {
                self.module.error(
                    span,
                    "rydshift: resolved slice joining has parts that do not borrow text or a slice",
                );
                return None;
            }
        };
        // An element is joined by itself, and a slice by its elements.
        let name = if is_shared(&separator.ty, element) {
            "join"
        } else if is_shared(&separator.ty, &Type::Slice(Ty::new(element.clone()))) {
            "joinSlice"
        } else {
            self.module.error(
                span,
                "rydshift: resolved slice joining has a separator of the wrong type",
            );
            return None;
        };
        let Some(proof) = proof_of(&call.proofs, StdTrait::Clone) else {
            self.module
                .error(span, "rydshift: `join` without the `Clone` it clones by");
            return None;
        };
        let witness = self.module.witness_type(proof, span)?;
        let slices = Runtime::Slices.ty(vec![self.ty(part, span)?]);
        let mut values = self.operands(arguments.iter(), out)?;
        let name = if borrowed_parts {
            let Some(borrowing) = borrowing else {
                self.module.error(
                    span,
                    "rydshift: slice joining without its `Borrow<[T]>` impl",
                );
                return None;
            };
            values.push(SwiftExpression::Metatype(
                self.module.witness_type(borrowing, span)?,
            ));
            if name == "join" {
                "joinBorrowed"
            } else {
                "joinBorrowedSlice"
            }
        } else {
            name
        };
        values.push(SwiftExpression::Metatype(witness));
        values.push(self.vec_growth(call.layouts, span)?);
        values.extend(self.glue_drop(element, span)?);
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

/// The elements of a vector, array or slice a slice of it is joined into a `Vec` from.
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
    if let Type::Array { element, .. } = part {
        return Some(element.as_ref());
    }
    None
}
