//! The runtime's other holders of what a value of theirs holds crossing a call, each by its own
//! crossing (`lang/Crossed.swift` and beside each type): a counted pointer shares its counts, and a
//! cell, a lock, a guard, a channel's end and a heap are views that read and write the original's
//! through what makes each value the other's and back.

use super::{Crossing, Leaf, Remade, each, runtime_arguments};
use crate::runtime::{Concurrency, Runtime};
use crate::swift::{Expression, Type as SwiftType};

/// Made again around what they hold by `crossed` of what makes it the other's.
const ONE_WAY: [Runtime; 11] = [
    Runtime::Rc,
    Runtime::Weak,
    Runtime::LinkedList,
    Runtime::Ref,
    Runtime::LazyCell,
    Runtime::Future,
    Runtime::Concurrency(Concurrency::PoisonError),
    Runtime::Concurrency(Concurrency::TryLockError),
    Runtime::Concurrency(Concurrency::SendError),
    Runtime::Concurrency(Concurrency::TrySendError),
    Runtime::Concurrency(Concurrency::JoinHandle),
];

/// Views by `crossed` of what makes each value the other's and what makes it back.
const BOTH_WAYS: [Runtime; 14] = [
    Runtime::Cell,
    Runtime::RefCell,
    Runtime::OnceCell,
    Runtime::BinaryHeap,
    Runtime::PeekMut,
    Runtime::RefMut,
    Runtime::Concurrency(Concurrency::Mutex),
    Runtime::Concurrency(Concurrency::RwLock),
    Runtime::Concurrency(Concurrency::MutexGuard),
    Runtime::Concurrency(Concurrency::RwLockReadGuard),
    Runtime::Concurrency(Concurrency::RwLockWriteGuard),
    Runtime::Concurrency(Concurrency::Sender),
    Runtime::Concurrency(Concurrency::SyncSender),
    Runtime::Concurrency(Concurrency::Receiver),
];

/// Whether `ty` holds a view of `BOTH_WAYS`, which a crossing makes of what makes each value the
/// other's and what makes it back.
pub(crate) fn holds_two_way_view(ty: &SwiftType) -> bool {
    if BOTH_WAYS
        .iter()
        .any(|runtime| runtime_arguments(ty, *runtime).is_some())
    {
        return true;
    }
    match ty {
        SwiftType::Named { arguments, .. }
        | SwiftType::Tuple(arguments)
        | SwiftType::Opaque(arguments) => arguments.iter().any(holds_two_way_view),
        SwiftType::Member {
            base, arguments, ..
        } => holds_two_way_view(base) || arguments.iter().any(holds_two_way_view),
        SwiftType::Metatype(held) | SwiftType::Existential(held) => holds_two_way_view(held),
        SwiftType::Function { params, output, .. } => {
            params.iter().any(holds_two_way_view) || holds_two_way_view(output)
        }
        SwiftType::Conforming | SwiftType::Any => false,
    }
}

/// Enums made again around what they hold by `placed`, which throws nothing.
const MAPPED: [Runtime; 2] = [Runtime::Poll, Runtime::Bound];

/// Structs of the one field `_0`, made again around it.
const WRAPPED: [Runtime; 2] = [Runtime::Reverse, Runtime::AssertUnwindSafe];

/// `value`, of `from`, as `to`, where both are the same holder of the runtime's above: none where
/// they are not; a failure inside is `Some(None)`.
pub(super) fn recast_held(
    value: Expression,
    (from, to): (&SwiftType, &SwiftType),
    leaf: Leaf<'_>,
    remade: &dyn Remade,
    crossing: Crossing,
) -> Option<Option<Expression>> {
    let held = |runtimes: &[Runtime]| {
        runtimes.iter().find_map(|runtime| {
            match (
                runtime_arguments(from, *runtime),
                runtime_arguments(to, *runtime),
            ) {
                (Some([from]), Some([to])) => Some((from, to)),
                _ => None,
            }
        })
    };
    if let Some((from, to)) = held(&ONE_WAY) {
        return Some(
            each(from, to, leaf, remade, crossing)
                .map(|there| value.member("crossed").call(vec![there])),
        );
    }
    if let Some((from, to)) = held(&BOTH_WAYS) {
        let crossings = each(from, to, leaf, remade, crossing).zip(each(
            to,
            from,
            leaf,
            remade,
            Crossing::Moved,
        ));
        return Some(
            crossings.map(|(there, back)| value.member("crossed").call(vec![there, back])),
        );
    }
    if let Some((from, to)) = held(&MAPPED) {
        return Some(
            each(from, to, leaf, remade, crossing)
                .map(|there| value.member("placed").call(vec![there])),
        );
    }
    let (runtime, from, to) = WRAPPED.iter().find_map(|runtime| {
        match (
            runtime_arguments(from, *runtime),
            runtime_arguments(to, *runtime),
        ) {
            (Some([from]), Some([to])) => Some((*runtime, from, to)),
            _ => None,
        }
    })?;
    let field = super::recast_crossing(value.member("_0"), (from, to), leaf, remade, crossing);
    Some(field.map(|field| runtime.value().call(vec![field])))
}
