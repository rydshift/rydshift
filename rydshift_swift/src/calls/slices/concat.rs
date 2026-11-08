//! `[V]::concat()`: text into a `String`, and vectors, arrays or slices into a `Vec` of their elements' clones.

use super::super::proof_of;
use crate::body::Lowering;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};
use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::traits::ViewTrait;
use rydshift_ir::std_item::{StdTrait, StdType};
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

impl<'ir> Lowering<'ir, '_> {
    /// `[V]::concat()` of a slice whose parts are `part`: text into a `String`, joined by no
    /// text, and vectors, arrays or slices into a `Vec` of their elements' clones.
    pub(super) fn slice_concat(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        part: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let text = matches!(part, Type::Std(StdType::String, _))
            || matches!(part, Type::Reference { mutable: false, pointee } if **pointee == Type::Str);
        if text {
            let parts = self.one(arguments, span, out)?;
            return Some(
                Runtime::Str
                    .value()
                    .member("concat")
                    .call(vec![parts])
                    .tried(),
            );
        }
        let borrowing = proof_of(&call.proofs, StdTrait::View(ViewTrait::Borrow));
        let borrowed = borrowing.and_then(|proof| proof.trait_ref.arguments.first());
        if borrowed == Some(&Type::Str) {
            let Some(borrowing) = borrowing else {
                self.module.error(
                    span,
                    "rydshift: text concatenation without its `Borrow<str>` impl",
                );
                return None;
            };
            return Some(
                Runtime::Str
                    .value()
                    .member("concatBorrowed")
                    .call(vec![
                        self.one(arguments, span, out)?,
                        SwiftExpression::Metatype(self.module.witness_type(borrowing, span)?),
                    ])
                    .tried(),
            );
        }
        let (element, borrowed_parts) = match (concatenated_element(part), borrowed) {
            (Some(element), _) => (element, false),
            (None, Some(Type::Slice(element))) => (element.as_ref(), true),
            (None, Some(_) | None) => {
                self.module.error(
                    span,
                    "rydshift: resolved slice concatenation has parts that do not borrow text or a slice",
                );
                return None;
            }
        };
        let clone = proof_of(&call.proofs, StdTrait::Clone).or_else(|| {
            call.proofs
                .iter()
                .find_map(|proof| proof_of(&proof.nested, StdTrait::Clone))
        });
        let Some(clone) = clone else {
            self.module
                .error(span, "rydshift: `concat` without the `Clone` it clones by");
            return None;
        };
        let witness = self.module.witness_type(clone, span)?;
        let dropping = self.glue_drop(element, span)?;
        let slices = Runtime::Slices.ty(vec![self.ty(part, span)?]);
        let mut handed = vec![self.one(arguments, span, out)?];
        let name = if borrowed_parts {
            let Some(borrowing) = borrowing else {
                self.module.error(
                    span,
                    "rydshift: slice concatenation without its `Borrow<[T]>` impl",
                );
                return None;
            };
            handed.push(SwiftExpression::Metatype(
                self.module.witness_type(borrowing, span)?,
            ));
            "concatBorrowed"
        } else {
            "concat"
        };
        handed.push(SwiftExpression::Metatype(witness));
        handed.push(self.vec_growth(call.layouts, span)?);
        handed.extend(dropping);
        Some(
            SwiftExpression::TypeName(slices)
                .member(name)
                .call(handed)
                .tried(),
        )
    }
}

/// The elements of a part a slice of it is concatenated into a `Vec` from: a vector, an array or
/// a shared slice.
fn concatenated_element(part: &Type) -> Option<&Type> {
    if let Type::Std(StdType::Vec, arguments) = part {
        return arguments.first();
    }
    if let Type::Array { element, .. } = part {
        return Some(element.as_ref());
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
