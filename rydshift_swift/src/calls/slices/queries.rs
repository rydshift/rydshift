//! What a slice is asked of its elements: whether it begins or ends with others, whether it is
//! sorted, and `fill` and `repeat` of primitives, whose copies are Rust's.

use rydshift_ir::call::Call;
use rydshift_ir::expression::Expression;
use rydshift_ir::std_item::StdTrait;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use crate::body::Lowering;
use crate::calls::proof_of;
use crate::runtime::Runtime;
use crate::swift::{Expression as SwiftExpression, Statement};

/// What a method of a slice reports where its call has no proof of the bound it compares by.
const UNPROVED: &str = "rydshift: a method of a slice without the impl it compares by";

/// What a slice is asked by a bound on its elements.
#[derive(Clone, Copy)]
pub(super) enum Compared {
    StartsWith,
    EndsWith,
    IsSorted,
}

impl Compared {
    /// The runtime's method of `Slices`, and the bound it compares by.
    fn asked(self) -> (&'static str, StdTrait) {
        match self {
            Compared::StartsWith => ("startsWith", StdTrait::PartialEq),
            Compared::EndsWith => ("endsWith", StdTrait::PartialEq),
            Compared::IsSorted => ("isSorted", StdTrait::PartialOrd),
        }
    }
}

/// Whether a value of `ty` is a primitive, whose clone is a copy and whose size Swift's is.
fn primitive(ty: &Type) -> bool {
    matches!(ty, Type::Bool | Type::Char | Type::Int(_) | Type::Float(_))
}

impl<'ir> Lowering<'ir, '_> {
    /// `compared` of a slice of `element`s: the runtime's method, handed `arguments` and then
    /// the witness of the bound its call proves.
    pub(super) fn slice_compared(
        &mut self,
        compared: Compared,
        call: &'ir Call,
        arguments: &'ir [Expression],
        element: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let (method, bound) = compared.asked();
        let Some(proof) = proof_of(&call.proofs, bound) else {
            self.module.error(span, UNPROVED);
            return None;
        };
        let witness = SwiftExpression::Metatype(self.module.witness_type(proof, span)?);
        let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
        let mut values = self.operands(arguments.iter(), out)?;
        values.push(witness);
        Some(
            SwiftExpression::TypeName(slices)
                .member(method)
                .call(values)
                .tried(),
        )
    }

    /// `is_sorted_by_key`: the slice's iterator's, which sorts the keys a map of it makes, each
    /// dropped where the check lets go of it.
    pub(super) fn slice_sorted_by_key(
        &mut self,
        call: &'ir Call,
        arguments: &'ir [Expression],
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        let Some(proof) = proof_of(&call.proofs, StdTrait::PartialOrd) else {
            self.module.error(span, UNPROVED);
            return None;
        };
        let key_drop = self.glue_drop(&proof.trait_ref.self_ty, span)?;
        let witness = SwiftExpression::Metatype(self.module.witness_type(proof, span)?);
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let (Some(slice), Some(key)) = (values.next(), values.next()) else {
            self.module
                .error(span, "rydshift: `is_sorted_by_key` without its key");
            return None;
        };
        let elements = SwiftExpression::TypeName(Runtime::Elements.ty(Vec::new())).call(vec![
            slice,
            SwiftExpression::Implicit("coercible".to_owned()),
        ]);
        let mut handed = vec![key, witness];
        handed.extend(key_drop);
        Some(elements.member("isSortedByKey").call(handed).tried())
    }

    /// `fill` of a slice of primitives: each element the value.
    pub(super) fn slice_fill(
        &mut self,
        arguments: &'ir [Expression],
        element: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !primitive(element) {
            return self
                .module
                .unsupported(Some(span), "`fill` of a slice of other than primitives");
        }
        let mut values = self.operands(arguments.iter(), out)?.into_iter();
        let (Some(slice), Some(value)) = (values.next(), values.next()) else {
            self.module
                .error(span, "rydshift: `fill` without its value");
            return None;
        };
        Some(slice.member("fill").call(vec![value]))
    }

    /// `repeat` of a slice of primitives, whose size the runtime reads as Rust's.
    pub(super) fn slice_repeat(
        &mut self,
        arguments: &'ir [Expression],
        element: &Type,
        span: SpanId,
        out: &mut Vec<Statement>,
    ) -> Option<SwiftExpression> {
        if !primitive(element) {
            return self
                .module
                .unsupported(Some(span), "`repeat` of a slice of other than primitives");
        }
        let slices = Runtime::Slices.ty(vec![self.ty(element, span)?]);
        let values = self.operands(arguments.iter(), out)?;
        Some(
            SwiftExpression::TypeName(slices)
                .member("repeat")
                .call(values)
                .tried(),
        )
    }
}
