//! The runtime's ranges, io adapters and iterators crossing a call, each made again around what
//! it holds crossed, as the program's own crossings make them (`generics/crossed/adapters.rs`): a
//! range and an adapter that holds what it wraps by `crossed` of each part, one that reaches it
//! through closures and an iterator by `crossed` of what makes each value the other's and back.

use super::{Crossing, Leaf, Remade, each, recast_crossing, runtime_arguments};
use crate::runtime::{Concurrency, Reading, Runtime};
use crate::swift::{Expression, Type as SwiftType};

/// Made again around each value they hold by `crossed` of what makes it the other's.
const HOLDING: [Runtime; 9] = [
    Runtime::ValueRange,
    Runtime::ValueRangeInclusive,
    Runtime::ValueRangeFrom,
    Runtime::RustRangeTo,
    Runtime::RustRangeToInclusive,
    Runtime::Reading(Reading::Cursor),
    Runtime::Reading(Reading::IoTake),
    Runtime::Reading(Reading::IoChain),
    Runtime::Reading(Reading::BufReader),
];

/// Reach what they wrap through closures: `crossed` of what makes it the other's and back. A
/// writer in a place both sides reach is a view of the original, which shares its buffer.
const REACHING: [Runtime; 5] = [
    Runtime::Reading(Reading::BufWriter),
    Runtime::Reading(Reading::LineWriter),
    Runtime::Reading(Reading::IoBytes),
    Runtime::Reading(Reading::IoLines),
    Runtime::Reading(Reading::IoSplit),
];

/// Iterators each of whose arguments is crossed by `crossed` of what makes it the other's and
/// back, as their own class, or as an `Iter` by `crossedItems`.
const ITERATORS: [Runtime; 20] = [
    Runtime::Elements,
    Runtime::Peekable,
    Runtime::RevIter,
    Runtime::TakeIter,
    Runtime::SkipIter,
    Runtime::StepByIter,
    Runtime::FuseIter,
    Runtime::ChainIter,
    Runtime::FilterIter,
    Runtime::TakeWhileIter,
    Runtime::SkipWhileIter,
    Runtime::InspectIter,
    Runtime::ClonedIter,
    Runtime::CopiedIter,
    Runtime::Repeat,
    Runtime::RepeatN,
    Runtime::EnumerateIter,
    Runtime::ZipIter,
    Runtime::MapIter,
    Runtime::FilterMapIter,
];

/// What `from` and `to` are generic at, where both are `runtime`'s with as many arguments.
fn both<'ty>(
    runtime: Runtime,
    from: &'ty SwiftType,
    to: &'ty SwiftType,
) -> Option<(&'ty [SwiftType], &'ty [SwiftType])> {
    let from = runtime_arguments(from, runtime)?;
    let to = runtime_arguments(to, runtime)?;
    (from.len() == to.len() && !from.is_empty()).then_some((from, to))
}

/// `value`, of `from`, as `to`, where both are the same range, io adapter or iterator of the
/// runtime's: none where they are not; a failure inside is `Some(None)`.
pub(super) fn recast_stream(
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
    crossing: Crossing,
) -> Option<Option<Expression>> {
    let find = |runtimes: &[Runtime]| {
        runtimes
            .iter()
            .find_map(|runtime| both(*runtime, from, to).map(|parts| (*runtime, parts)))
    };
    if let Some((_, (froms, tos))) = find(&HOLDING) {
        let crossings: Option<Vec<Expression>> = froms
            .iter()
            .zip(tos)
            .map(|(from, to)| each(from, to, leaf, remade, crossing))
            .collect();
        return Some(crossings.map(|crossings| value.member("crossed").call(crossings)));
    }
    if let Some((runtime, (froms, tos))) = find(&REACHING) {
        let (Some(from), Some(to)) = (froms.first(), tos.first()) else {
            return Some(None);
        };
        let writer = matches!(
            runtime,
            Runtime::Reading(Reading::BufWriter | Reading::LineWriter)
        );
        if writer && crossing == Crossing::Placed {
            return Some(
                each(from, to, leaf, remade, crossing)
                    .map(|there| value.member("viewed").call(vec![there])),
            );
        }
        return Some(both_ways(
            value,
            "crossed",
            (froms, tos),
            leaf,
            remade,
            crossing,
        ));
    }
    if let Some((_, parts)) = find(&ITERATORS) {
        return Some(both_ways(value, "crossed", parts, leaf, remade, crossing));
    }
    if let Some(parts) = both(Runtime::Iter, from, to) {
        return Some(both_ways(
            value,
            "crossedItems",
            parts,
            leaf,
            remade,
            crossing,
        ));
    }
    // A thread's key, a static, is a view of the original whose every thread's value is its own
    // (`LocalKeyPlaced.swift`), its value made in a place.
    if let Some(parts) = both(Runtime::Concurrency(Concurrency::LocalKey), from, to) {
        return Some(both_ways(
            value,
            "placed",
            parts,
            leaf,
            remade,
            Crossing::Placed,
        ));
    }
    // A writer a flush failed in is made again around the writer crossed, with the same error.
    let (froms, tos) = both(Runtime::Reading(Reading::IntoInnerError), from, to)?;
    let (Some(from), Some(to)) = (froms.first(), tos.first()) else {
        return Some(None);
    };
    let writer = recast_crossing(
        value.clone().member("writer"),
        (from, to),
        leaf,
        remade,
        crossing,
    );
    Some(writer.map(|writer| value.member("crossedWriter").call(vec![writer])))
}

/// `value.member(name)` called with, for each argument, what makes it the other's and what makes
/// it back.
fn both_ways(
    value: Expression,
    name: &str,
    (froms, tos): (&[SwiftType], &[SwiftType]),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
    crossing: Crossing,
) -> Option<Expression> {
    let mut crossings = Vec::new();
    for (from, to) in froms.iter().zip(tos) {
        crossings.push(each(from, to, leaf, remade, crossing)?);
        crossings.push(each(to, from, leaf, remade, Crossing::Moved)?);
    }
    Some(value.member(name).call(crossings))
}
