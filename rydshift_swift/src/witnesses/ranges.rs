//! The witnesses of the standard library's impls of `RangeBounds`: the runtime's ranges, each
//! asked its ends as Rust's are, and a pair of bounds.

use rydshift_ir::call::Proof;
use rydshift_ir::std_item::StdType;
use rydshift_ir::symbol::SpanId;
use rydshift_ir::types::Type;

use super::runtime_type;
use crate::SwiftCodegen;
use crate::runtime::Runtime;
use crate::swift::Type as SwiftType;

/// Whether `part` is a `Bound` of `bounded`, or of a borrow of it, which Swift holds as it.
fn bound_of(part: &Type, bounded: &Type) -> bool {
    matches!(part, Type::Std(StdType::Bound, arguments)
        if arguments.first().is_some_and(|held| held.peel_references() == bounded.peel_references()))
}

impl SwiftCodegen<'_> {
    /// The witness of the standard library's `RangeBounds` that `proof` selects: a pair of
    /// bounds, or a range of the runtime's of what it bounds. Swift holds a range of borrows as
    /// a range of their values.
    pub(super) fn range_bounds_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let bounded = self.library_argument(proof, span)?;
        self.std_range_bounds(&proof.trait_ref.self_ty, bounded, span)
    }

    /// The witness of the `RangeBounds` of `bounded` that `held`, a pair of bounds of it, has.
    pub(crate) fn pair_range_bounds(
        &self,
        held: &Type,
        bounded: &Type,
        span: SpanId,
    ) -> Option<Option<SwiftType>> {
        let Type::Tuple(parts) = held else {
            return None;
        };
        let [start, end] = parts.as_slice() else {
            return None;
        };
        (bound_of(start, bounded) && bound_of(end, bounded)).then(|| {
            Some(runtime_type(
                Runtime::PairRangeBounds,
                vec![self.swift_type(bounded.peel_references(), Some(span))?],
            ))
        })
    }
}
