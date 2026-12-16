//! Where the standard library calls a closure that tracks its caller from more than one of its
//! lines, or after the call that takes it returns: each method of an adapter that holds one, a
//! slice's and a deque's searches and splits, a vector's `dedup_by`, a deque's `retain_mut` and a
//! fold over a chain. Each closure panics at the location it is handed.

use std::collections::VecDeque;
use std::io;
use std::iter;

use super::super::record_caught;

/// The oracle fields of the sites this module records.
const FIELDS: &[&str] = &[
    "iterators.filterNextCalled",
    "iterators.filterNextBackCalled",
    "iterators.filterFoldCalled",
    "iterators.filterRfoldCalled",
    "iterators.filterTryFoldCalled",
    "iterators.filterTryRfoldCalled",
    "iterators.filterCountCalled",
    "iterators.filterMapNextCalled",
    "iterators.filterMapNextBackCalled",
    "iterators.filterMapFoldCalled",
    "iterators.filterMapRfoldCalled",
    "iterators.filterMapTryFoldCalled",
    "iterators.filterMapTryRfoldCalled",
    "iterators.inspectNextCalled",
    "iterators.inspectNextBackCalled",
    "iterators.inspectFoldCalled",
    "iterators.inspectRfoldCalled",
    "iterators.inspectTryFoldCalled",
    "iterators.inspectTryRfoldCalled",
    "iterators.takeWhileNextCalled",
    "iterators.takeWhileTryFoldCalled",
    "iterators.skipWhileNextCalled",
    "iterators.mapWhileNextCalled",
    "iterators.mapWhileTryFoldCalled",
    "iterators.scanNextCalled",
    "iterators.scanTryFoldCalled",
    "iterators.repeatWithNextCalled",
    "iterators.repeatWithTryFoldCalled",
    "iterators.fromFnNextCalled",
    "iterators.successorsNextCalled",
    "iterators.onceWithNextCalled",
    "iterators.sliceSplitNextCalled",
    "iterators.sliceSplitNextBackCalled",
    "iterators.sliceSplitInclusiveNextCalled",
    "iterators.sliceSplitInclusiveNextBackCalled",
    "iterators.sliceSplitMutNextCalled",
    "iterators.sliceSplitMutNextBackCalled",
    "iterators.sliceSplitInclusiveMutNextCalled",
    "iterators.sliceSplitInclusiveMutNextBackCalled",
    "iterators.chunkByNextCalled",
    "iterators.chunkByNextBackCalled",
    "iterators.chunkByMutNextCalled",
    "iterators.chunkByMutNextBackCalled",
    "iterators.binarySearchByLoopCalled",
    "iterators.binarySearchByEndCalled",
    "iterators.dequeBinarySearchByBackCalled",
    "iterators.dedupByFirstCalled",
    "iterators.dedupByRestCalled",
    "iterators.dequeRetainMutFrontCalled",
    "iterators.dequeRetainMutBackCalled",
    "iterators.chainFoldFirstCalled",
    "iterators.chainRfoldFirstCalled",
    "iterators.arrayFoldCalled",
    "iterators.arrayRfoldCalled",
    "iterators.copiedFoldCalled",
    "iterators.copiedRfoldCalled",
    "iterators.sortByKeyLeftCalled",
    "iterators.sortByKeyRightCalled",
    "iterators.sortUnstableByKeyLeftCalled",
    "iterators.sortUnstableByKeyRightCalled",
    "iterators.selectNthUnstableByKeyLeftCalled",
    "iterators.selectNthUnstableByKeyRightCalled",
    "iterators.strPatternPredicateCalled",
    "iterators.threadSpawnCalled",
    "iterators.vecExtractIfNextCalled",
    "iterators.linkedListExtractIfNextCalled",
    "iterators.hashMapExtractIfNextCalled",
    "iterators.hashSetExtractIfNextCalled",
    "iterators.btreeMapExtractIfNextCalled",
    "iterators.btreeSetExtractIfNextCalled",
];

/// The oracle field of a site this module records.
pub(in super::super) fn field(name: &str) -> Option<&'static str> {
    FIELDS
        .iter()
        .find(|field| field.strip_prefix("iterators.") == Some(name))
        .copied()
}

/// Panics at the location the closure that calls it is handed.
#[track_caller]
fn fail<Value>() -> Value {
    panic!("location oracle probe")
}

/// Records the methods of every adapter, each through what `make` makes.
macro_rules! called {
    ($name:literal, $make:expr, $($method:ident)+) => {
        $(called!(@one $name, $make, $method);)+
    };
    (@one $name:literal, $make:expr, next) => {
        record_caught(concat!($name, "NextCalled"), || {
            let _item = $make.next();
        })?;
    };
    (@one $name:literal, $make:expr, next_back) => {
        record_caught(concat!($name, "NextBackCalled"), || {
            let _item = $make.next_back();
        })?;
    };
    (@one $name:literal, $make:expr, fold) => {
        record_caught(concat!($name, "FoldCalled"), || {
            let _folded = $make.fold(0_u32, |sum, _| sum);
        })?;
    };
    (@one $name:literal, $make:expr, rfold) => {
        record_caught(concat!($name, "RfoldCalled"), || {
            let _folded = $make.rfold(0_u32, |sum, _| sum);
        })?;
    };
    (@one $name:literal, $make:expr, try_fold) => {
        record_caught(concat!($name, "TryFoldCalled"), || {
            let _folded = $make.try_fold(0_u32, |sum, _| Some(sum));
        })?;
    };
    (@one $name:literal, $make:expr, try_rfold) => {
        record_caught(concat!($name, "TryRfoldCalled"), || {
            let _folded = $make.try_rfold(0_u32, |sum, _| Some(sum));
        })?;
    };
    (@one $name:literal, $make:expr, count) => {
        record_caught(concat!($name, "CountCalled"), || {
            let _count = $make.count();
        })?;
    };
}

fn record_adapters() -> io::Result<()> {
    let items = [1_u8, 2];
    called!(
        "filter",
        items.into_iter().filter(#[track_caller] |_: &u8| fail::<bool>()),
        next next_back fold rfold try_fold try_rfold count
    );
    called!(
        "filterMap",
        items.into_iter().filter_map(#[track_caller] |_: u8| fail::<Option<u8>>()),
        next next_back fold rfold try_fold try_rfold
    );
    called!(
        "inspect",
        items.into_iter().inspect(#[track_caller] |_: &u8| fail::<()>()),
        next next_back fold rfold try_fold try_rfold
    );
    called!(
        "takeWhile",
        items.into_iter().take_while(#[track_caller] |_: &u8| fail::<bool>()),
        next try_fold
    );
    called!(
        "skipWhile",
        items.into_iter().skip_while(
            #[track_caller]
            |_: &u8| fail::<bool>()
        ),
        next
    );
    called!(
        "mapWhile",
        items.into_iter().map_while(#[track_caller] |_: u8| fail::<Option<u8>>()),
        next try_fold
    );
    called!(
        "scan",
        items.into_iter().scan(0_u8, #[track_caller] |_: &mut u8, _: u8| fail::<Option<u8>>()),
        next try_fold
    );
    called!(
        "repeatWith",
        iter::repeat_with(#[track_caller] || fail::<u8>()),
        next try_fold
    );
    called!(
        "fromFn",
        iter::from_fn(
            #[track_caller]
            || fail::<Option<u8>>()
        ),
        next
    );
    called!(
        "successors",
        iter::successors(
            Some(1_u8),
            #[track_caller]
            |_: &u8| fail::<Option<u8>>()
        ),
        next
    );
    called!(
        "onceWith",
        iter::once_with(
            #[track_caller]
            || fail::<u8>()
        ),
        next
    );
    Ok(())
}

fn record_slices() -> io::Result<()> {
    let items = [1_u8, 2, 3];
    record_caught("sliceSplitNextCalled", || {
        let _part = items
            .split(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("sliceSplitNextBackCalled", || {
        let _part = items
            .split(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next_back();
    })?;
    record_caught("sliceSplitInclusiveNextCalled", || {
        let _part = items
            .split_inclusive(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("sliceSplitInclusiveNextBackCalled", || {
        let _part = items
            .split_inclusive(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next_back();
    })?;
    record_caught("chunkByNextCalled", || {
        let _part = items
            .chunk_by(
                #[track_caller]
                |_: &u8, _: &u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("chunkByNextBackCalled", || {
        let _part = items
            .chunk_by(
                #[track_caller]
                |_: &u8, _: &u8| fail::<bool>(),
            )
            .next_back();
    })?;
    let mut held = items;
    record_caught("sliceSplitMutNextCalled", || {
        let _part = held
            .split_mut(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("sliceSplitMutNextBackCalled", || {
        let _part = held
            .split_mut(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next_back();
    })?;
    record_caught("sliceSplitInclusiveMutNextCalled", || {
        let _part = held
            .split_inclusive_mut(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("sliceSplitInclusiveMutNextBackCalled", || {
        let _part = held
            .split_inclusive_mut(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next_back();
    })?;
    record_caught("chunkByMutNextCalled", || {
        let _part = held
            .chunk_by_mut(
                #[track_caller]
                |_: &u8, _: &u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("chunkByMutNextBackCalled", || {
        let _part = held
            .chunk_by_mut(
                #[track_caller]
                |_: &u8, _: &u8| fail::<bool>(),
            )
            .next_back();
    })?;
    record_caught("binarySearchByLoopCalled", || {
        let _found = items.binary_search_by(
            #[track_caller]
            |_: &u8| fail::<std::cmp::Ordering>(),
        );
    })?;
    // One item leaves no step of the loop: the search compares only at its end.
    record_caught("binarySearchByEndCalled", || {
        let _found = [1_u8].binary_search_by(
            #[track_caller]
            |_: &u8| fail::<std::cmp::Ordering>(),
        );
    })?;
    record_caught("dequeBinarySearchByBackCalled", || {
        let mut deque = VecDeque::from([2_u8, 3]);
        deque.push_front(1);
        let _found = deque.binary_search_by(
            #[track_caller]
            |_: &u8| fail::<std::cmp::Ordering>(),
        );
    })?;
    Ok(())
}

fn record_collections() -> io::Result<()> {
    record_caught("dedupByFirstCalled", || {
        let mut repeats = vec![1_u8, 2, 3];
        repeats.dedup_by(
            #[track_caller]
            |_: &mut u8, _: &mut u8| fail::<bool>(),
        );
    })?;
    // The first pair is a duplicate, so the second comparison is made by the loop that moves.
    let mut first = true;
    record_caught("dedupByRestCalled", || {
        let mut repeats = vec![1_u8, 1, 2];
        repeats.dedup_by(
            #[track_caller]
            |_: &mut u8, _: &mut u8| {
                if first {
                    first = false;
                    return true;
                }
                fail::<bool>()
            },
        );
    })?;
    record_caught("dequeRetainMutFrontCalled", || {
        let mut deque = VecDeque::from([1_u8, 2]);
        deque.retain_mut(
            #[track_caller]
            |_: &mut u8| fail::<bool>(),
        );
    })?;
    // The first item is removed, so the next is tested by the loop that moves what it keeps.
    let mut removed = true;
    record_caught("dequeRetainMutBackCalled", || {
        let mut deque = VecDeque::from([1_u8, 2]);
        deque.retain_mut(
            #[track_caller]
            |_: &mut u8| {
                if removed {
                    removed = false;
                    return false;
                }
                fail::<bool>()
            },
        );
    })?;
    Ok(())
}

fn record_folds() -> io::Result<()> {
    let items = [1_u8, 2];
    // A chain folds its first part by a borrow of the closure, whose own impl calls it.
    record_caught("chainFoldFirstCalled", || {
        let _sum = items.into_iter().chain([3]).fold(
            0_u32,
            #[track_caller]
            |_: u32, _: u8| fail::<u32>(),
        );
    })?;
    record_caught("chainRfoldFirstCalled", || {
        let _sum = items.into_iter().chain([3]).rfold(
            0_u32,
            #[track_caller]
            |_: u32, _: u8| fail::<u32>(),
        );
    })?;
    record_caught("arrayFoldCalled", || {
        let _sum = items.into_iter().fold(
            0_u32,
            #[track_caller]
            |_: u32, _: u8| fail::<u32>(),
        );
    })?;
    record_caught("arrayRfoldCalled", || {
        let _sum = items.into_iter().rfold(
            0_u32,
            #[track_caller]
            |_: u32, _: u8| fail::<u32>(),
        );
    })?;
    record_caught("copiedFoldCalled", || {
        let _sum = items.iter().copied().fold(
            0_u32,
            #[track_caller]
            |_: u32, _: u8| fail::<u32>(),
        );
    })?;
    record_caught("copiedRfoldCalled", || {
        let _sum = items.iter().copied().rfold(
            0_u32,
            #[track_caller]
            |_: u32, _: u8| fail::<u32>(),
        );
    })?;
    Ok(())
}

/// A key that panics at its `calls`th call, the first of a comparison being its left key.
macro_rules! keyed {
    ($name:literal, $calls:literal, |$items:ident, $key:ident| $sort:expr) => {{
        let mut made = 0_u8;
        record_caught($name, || {
            let mut $items = [2_u8, 1];
            let $key = #[track_caller]
            |_: &u8| {
                made = made.wrapping_add(1);
                if made == $calls {
                    return fail::<u8>();
                }
                0_u8
            };
            let _sorted = $sort;
        })?;
    }};
}

/// A sort and a selection by key call the key twice on one line, the left element's first.
fn record_keyed_sorts() -> io::Result<()> {
    keyed!("sortByKeyLeftCalled", 1, |items, key| items
        .sort_by_key(key));
    keyed!("sortByKeyRightCalled", 2, |items, key| items
        .sort_by_key(key));
    keyed!("sortUnstableByKeyLeftCalled", 1, |items, key| items
        .sort_unstable_by_key(key));
    keyed!("sortUnstableByKeyRightCalled", 2, |items, key| items
        .sort_unstable_by_key(key));
    keyed!("selectNthUnstableByKeyLeftCalled", 1, |items, key| {
        items.select_nth_unstable_by_key(0, key).1.clone_from(&0)
    });
    keyed!("selectNthUnstableByKeyRightCalled", 2, |items, key| {
        items.select_nth_unstable_by_key(0, key).1.clone_from(&0)
    });
    // A searcher calls its closure through `MultiCharEq::matches`, as it steps.
    record_caught("strPatternPredicateCalled", || {
        let _piece = "a-b"
            .split(
                #[track_caller]
                |_: char| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("vecExtractIfNextCalled", || {
        let mut values = vec![1_u8];
        let _taken = values
            .extract_if(
                ..,
                #[track_caller]
                |_: &mut u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("linkedListExtractIfNextCalled", || {
        let mut list = std::collections::LinkedList::from([1_u8]);
        let _taken = list
            .extract_if(
                #[track_caller]
                |_: &mut u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("hashMapExtractIfNextCalled", || {
        let mut map = std::collections::HashMap::from([(1_u8, 1_u8)]);
        let _taken = map
            .extract_if(
                #[track_caller]
                |_: &u8, _: &mut u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("hashSetExtractIfNextCalled", || {
        let mut set = std::collections::HashSet::from([1_u8]);
        let _taken = set
            .extract_if(
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("btreeMapExtractIfNextCalled", || {
        let mut map = std::collections::BTreeMap::from([(1_u8, 1_u8)]);
        let _taken = map
            .extract_if(
                ..,
                #[track_caller]
                |_: &u8, _: &mut u8| fail::<bool>(),
            )
            .next();
    })?;
    record_caught("btreeSetExtractIfNextCalled", || {
        let mut set = std::collections::BTreeSet::from([1_u8]);
        let _taken = set
            .extract_if(
                ..,
                #[track_caller]
                |_: &u8| fail::<bool>(),
            )
            .next();
    })?;
    // A thread calls what it runs after the spawn returns; its panic, which the hook saw, is
    // carried on without calling the hook again.
    record_caught("threadSpawnCalled", || {
        if let Err(payload) = std::thread::spawn(
            #[track_caller]
            || fail::<()>(),
        )
        .join()
        {
            std::panic::resume_unwind(payload);
        }
    })?;
    Ok(())
}

pub(in super::super) fn record_called_sites() -> io::Result<()> {
    record_adapters()?;
    record_slices()?;
    record_collections()?;
    record_keyed_sorts()?;
    record_folds()
}
