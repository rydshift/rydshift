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
        if arguments.first().is_some_and(|held| held.peel_references() == bounded))
}

/// The runtime's range a range of the standard library's is, where it has one, and what it
/// bounds.
fn runtime_range(held: &Type) -> Option<(Runtime, &Type)> {
    let (runtime, arguments) = if let Type::Std(StdType::Range, arguments) = held {
        (Runtime::RustRange, arguments)
    } else if let Type::Std(StdType::RangeInclusive, arguments) = held {
        (Runtime::RustRangeInclusive, arguments)
    } else if let Type::Std(StdType::RangeFrom, arguments) = held {
        (Runtime::RustRangeFrom, arguments)
    } else {
        return None;
    };
    arguments.first().map(|bound| (runtime, bound))
}

impl SwiftCodegen<'_> {
    /// The witness of the standard library's `RangeBounds` that `proof` selects: a pair of
    /// bounds, or a range of the runtime's of what it bounds. A range of borrows, and one Swift
    /// holds no range of, is refused.
    pub(super) fn range_bounds_witness(&self, proof: &Proof, span: SpanId) -> Option<SwiftType> {
        let bounded = self.library_argument(proof, span)?;
        let held = &proof.trait_ref.self_ty;
        if let Type::Tuple(parts) = held
            && let [start, end] = parts.as_slice()
            && bound_of(start, bounded)
            && bound_of(end, bounded)
        {
            return Some(runtime_type(
                Runtime::PairRangeBounds,
                vec![self.swift_type(bounded, Some(span))?],
            ));
        }
        if let Some((runtime, bound)) = runtime_range(held)
            && bound == bounded
        {
            let range = runtime_type(runtime, vec![self.swift_type(bound, Some(span))?]);
            if self.swift_type(held, Some(span))? == range {
                return Some(range.member("RangeBounds", Vec::new()));
            }
        }
        self.unsupported(
            Some(span),
            "the standard library's `RangeBounds` of this type handed on as a witness",
        )
    }
}
