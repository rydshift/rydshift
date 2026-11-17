//! The locations of panics raised inside Rust's standard library rather than at a tracked caller.
#![feature(
    async_fn_track_caller,
    btree_set_entry,
    bufreader_peek,
    closure_track_caller,
    core_io_borrowed_buf,
    fmt_helpers_for_derive,
    fn_traits,
    iter_advance_by,
    linked_list_remove,
    os_str_slice,
    os_str_split_at,
    os_string_truncate,
    stmt_expr_attributes,
    unboxed_closures
)]
/// The field of `family` a site records, for a family whose sites each record the field of their
/// own name.
macro_rules! same_named_fields {
    ($family:literal, $name:expr; $($field:literal),* $(,)?) => {
        match $name {
            $($field => Some(concat!($family, ".", $field)),)*
            _ => None,
        }
    };
}

mod children;
mod collections;
mod forwarded;
mod integers;
mod iterators;
mod library;
mod slices;
mod subjects;
mod text;
use std::cell::{LazyCell, OnceCell, RefCell};
use std::cmp::Ordering;
use std::collections::{BTreeMap, HashMap, VecDeque};
use std::io;
use std::ops::{Add, Mul, Sub};
use std::panic::{AssertUnwindSafe, Location};
use std::pin::Pin;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering as AtomicOrdering, fence};
use std::sync::{Arc, LazyLock, Mutex};
use std::task::{Context, Waker};
use std::time::Duration;

use subjects::{
    BadDisplay, BadExact, BadMapDebug, LyingExact, MismatchedFields, OverCounting, Ranked,
    TAKE_CELL,
};
thread_local! {
    static BORROW_CELL: RefCell<u8> = const { RefCell::new(0) };
}

fn caught_location(operation: impl FnOnce()) -> io::Result<String> {
    caught(operation)?.ok_or_else(|| {
        io::Error::other("the location oracle's operation did not panic")
    })
}

/// Where `operation` panicked, or `None` where it ran to its end.
fn caught(operation: impl FnOnce()) -> io::Result<Option<String>> {
    let found = Arc::new(Mutex::new(None));
    let recorded = Arc::clone(&found);
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        if let Some(location) = info.location()
            && let Ok(mut held) = recorded.lock()
        {
            *held = Some(written(location));
        }
    }));
    let outcome = std::panic::catch_unwind(AssertUnwindSafe(operation));
    std::panic::set_hook(previous);
    if outcome.is_ok() {
        return Ok(None);
    }
    let location = found.lock().ok().and_then(|held| held.clone());
    location
        .map(Some)
        .ok_or_else(|| io::Error::other("the panic hook reported no location"))
}

fn written(location: &Location<'_>) -> String {
    format!(
        "{}\t{}\t{}",
        location.file(),
        location.line(),
        location.column()
    )
}

/// Whether a site could not be located, which fails the run once every site was tried.
static FAILED: AtomicBool = AtomicBool::new(false);

fn family_field(name: &str) -> Option<String> {
    collections::field(name)
        .or_else(|| slices::field(name))
        .or_else(|| iterators::field(name))
        .or_else(|| forwarded::field(name))
        .or_else(|| text::field(name))
        .or_else(|| library::field(name))
        .map(str::to_owned)
}

fn record(name: &str, location: io::Result<String>) -> io::Result<()> {
    let Some(field) = family_field(name) else {
        FAILED.store(true, AtomicOrdering::Relaxed);
        return Err(io::Error::other(format!(
            "the location oracle has no family for {name}"
        )));
    };
    match location {
        Ok(location) => println!("{field}\t{location}"),
        Err(error) => {
            eprintln!("`{name}`: {error}");
            FAILED.store(true, AtomicOrdering::Relaxed);
        }
    }
    Ok(())
}

fn record_caught(name: &str, operation: impl FnOnce()) -> io::Result<()> {
    record(name, caught_location(operation))
}

fn main() -> io::Result<()> {
    // A child's argument past its mode may be no UTF-8, which `args` would panic at.
    if let Some(mode) = std::env::args_os().nth(1) {
        return children::run(&mode.to_string_lossy());
    }

    integers::record_sites()?;
    record(
        "capacityOverflow",
        caught_location(|| {
            let _vector = Vec::<u8>::with_capacity(usize::MAX);
        }),
    )?;
    record(
        "sliceRepeatCapacityOverflow",
        caught_location(|| {
            let _repeated = b"0123456789abcdef".repeat(usize::MAX);
        }),
    )?;
    record(
        "hashTableCapacityOverflow",
        caught_location(|| {
            let _map = HashMap::<u8, u8>::with_capacity(usize::MAX);
        }),
    )?;
    record(
        "sortOrderViolation",
        caught_location(|| {
            // Answers that no order gives, which the merge of Rust's small sort detects.
            let mut values: Vec<u64> = (0..32_u64)
                .map(|index| index.wrapping_mul(2_654_435_761) % 97)
                .collect();
            let mut state = 0_u64;
            values.sort_by(|_, _| {
                state = state
                    .wrapping_mul(6_364_136_223_846_793_005)
                    .wrapping_add(1_442_695_040_888_963_407);
                if state >> 63 == 0 {
                    Ordering::Less
                } else {
                    Ordering::Greater
                }
            });
        }),
    )?;
    children::record()?;
    record_caught("exactSizeIteratorLen", || {
        let _length = BadExact.len();
    })?;
    record_caught("exactSizeAdvanceBackBy", || {
        let mut skipped = LyingExact.skip(std::hint::black_box(0));
        let _advanced = skipped.advance_back_by(1);
    })?;
    record_caught("zipNextBackMismatch", || {
        let mut zipped = LyingExact.zip([1_u8]);
        let _item = zipped.next_back();
    })?;
    record_caught("charToDigitRadix", || {
        let _digit = 'a'.to_digit(37);
    })?;
    record_caught("charFromDigitRadix", || {
        let _digit = char::from_digit(1, 37);
    })?;
    record_caught("btreeRangeEqualExcluded", || {
        let map = BTreeMap::from([(0_u8, 0_u8)]);
        let _value = map
            .range((std::ops::Bound::Excluded(1), std::ops::Bound::Excluded(1)))
            .next();
    })?;
    record_caught("btreeRangeReversed", || {
        let map = BTreeMap::from([(0_u8, 0_u8)]);
        let _value = map.range(std::hint::black_box(2)..1).next();
    })?;
    // A set's range panics on lines of its own, naming the set.
    record_caught("btreeSetRangeEqualExcluded", || {
        let set = std::collections::BTreeSet::from([0_u8]);
        let _value = set
            .range((std::ops::Bound::Excluded(1), std::ops::Bound::Excluded(1)))
            .next();
    })?;
    record_caught("btreeSetRangeReversed", || {
        let set = std::collections::BTreeSet::from([0_u8]);
        let _value = set.range(std::hint::black_box(2)..1).next();
    })?;
    record_caught("vecDequeDrainRange", || {
        let mut deque = VecDeque::from([1_u8]);
        let _drain = deque.drain(std::hint::black_box(5)..);
    })?;
    record_caught("printFormatterError", || {
        print!("{BadDisplay}");
    })?;
    record_caught("ioWriteAllSlice", || {
        let _written = std::io::Write::write_all(&mut OverCounting, b"x");
    })?;
    text::record_io_sites()?;
    record_caught("ioWriteFmtFormatterError", || {
        let _written = std::io::Write::write_fmt(&mut OverCounting, format_args!("{BadDisplay}"));
    })?;
    record_caught("vecCloneElement", || {
        let values = vec![RefCell::new(0_u8)];
        let _borrow = values.first().map(RefCell::borrow_mut);
        let _cloned = values.clone();
    })?;
    record_caught("vecSwapRemove", || {
        let _value = vec![1_u8].swap_remove(std::hint::black_box(1));
    })?;
    record_caught("vecDequeSplitOff", || {
        let mut deque = VecDeque::<u8>::new();
        let _other = deque.split_off(std::hint::black_box(1));
    })?;
    record_caught("vecDequeReserve", || {
        let mut deque = VecDeque::from([1_u8]);
        deque.reserve(std::hint::black_box(usize::MAX));
    })?;
    record_caught("vecDequeReserveExact", || {
        let mut deque = VecDeque::from([1_u8]);
        deque.reserve_exact(std::hint::black_box(usize::MAX));
    })?;
    record_caught("vecDequeSwapFirst", || {
        VecDeque::from([1_u8]).swap(std::hint::black_box(1), 0);
    })?;
    record_caught("vecDequeSwapSecond", || {
        VecDeque::from([1_u8]).swap(0, std::hint::black_box(1));
    })?;
    record_caught("vecDequeInsert", || {
        VecDeque::<u8>::new().insert(std::hint::black_box(1), 0);
    })?;
    record_caught("vecDequeSliceRanges", || {
        let _range = VecDeque::<u8>::new().range(std::hint::black_box(1)..);
    })?;
    record_caught("vecDequeRotateLeft", || {
        VecDeque::<u8>::new().rotate_left(std::hint::black_box(1));
    })?;
    record_caught("vecDequeRotateRight", || {
        VecDeque::<u8>::new().rotate_right(std::hint::black_box(1));
    })?;
    record_caught("sliceRotateLeft", || {
        [1_u8].rotate_left(std::hint::black_box(2))
    })?;
    record_caught("strSplitAt", || {
        let _parts = "é".split_at(std::hint::black_box(1));
    })?;
    record_caught("vecDrainRange", || {
        let mut values = vec![1_u8];
        let _drain = values.drain(std::hint::black_box(2)..);
    })?;
    record_caught("durationNew", || {
        let _duration = Duration::new(u64::MAX, 1_000_000_000);
    })?;
    record_caught("durationFromSecsF64", || {
        let _duration = Duration::from_secs_f64(-1.0);
    })?;
    record_caught("durationFromSecsF32", || {
        let _duration = Duration::from_secs_f32(-1.0);
    })?;
    record_caught("durationAdd", || {
        let _duration = Add::add(Duration::MAX, Duration::from_nanos(1));
    })?;
    record_caught("durationSub", || {
        let _duration = Sub::sub(Duration::ZERO, Duration::from_nanos(1));
    })?;
    record_caught("durationMul", || {
        let _duration = Mul::mul(Duration::MAX, 2);
    })?;
    record_caught("refCellTake", || {
        TAKE_CELL.with(|cell| {
            let _borrow = cell.take();
        });
    })?;
    record_caught("refCellSwapSelf", || {
        let held = RefCell::new(1u8);
        let other = RefCell::new(2u8);
        let _borrow = held.borrow();
        held.swap(&other);
    })?;
    record_caught("refCellSwapOther", || {
        let held = RefCell::new(1u8);
        let other = RefCell::new(2u8);
        let _borrow = other.borrow();
        held.swap(&other);
    })?;
    record_caught("sliceRotateRight", || {
        let mut values = [1u8, 2, 3];
        values.rotate_right(4);
    })?;
    record_caught("refCellThreadLocal", || {
        BORROW_CELL.with_borrow(|_| BORROW_CELL.with_borrow_mut(|_| {}));
    })?;
    record_caught("ordClampDefault", || {
        // A type that keeps `Ord`'s default `clamp`, which `bool` and the integers do not.
        let _value = Ord::clamp(Ranked(0), Ranked(1), Ranked(0));
    })?;
    record_caught("futurePollAfterEnd", || {
        let mut future = std::future::ready(1_u8);
        let mut context = Context::from_waker(Waker::noop());
        let _first = std::future::Future::poll(Pin::new(&mut future), &mut context);
        let _second = std::future::Future::poll(Pin::new(&mut future), &mut context);
    })?;
    record_caught("onceCellReentrantInit", || {
        let cell: OnceCell<u8> = OnceCell::new();
        let _value = cell.get_or_init(|| {
            let _inner = cell.get_or_init(|| 1);
            2
        });
    })?;
    record_caught("lazyCellPoisoned", || {
        let lazy: LazyCell<u8> =
            LazyCell::new(|| std::panic::resume_unwind(Box::new("location oracle probe")));
        let _first = std::panic::catch_unwind(AssertUnwindSafe(|| *lazy));
        let _value = *lazy;
    })?;
    record_caught("lazyLockPoisoned", || {
        let lazy: LazyLock<u8> =
            LazyLock::new(|| std::panic::resume_unwind(Box::new("location oracle probe")));
        let _first = std::panic::catch_unwind(AssertUnwindSafe(|| *lazy));
        let _value = *lazy;
    })?;
    record_caught("atomicReleaseLoad", || {
        let _value = AtomicU8::new(0).load(std::hint::black_box(AtomicOrdering::Release));
    })?;
    record_caught("atomicAcqRelLoad", || {
        let _value = AtomicU8::new(0).load(std::hint::black_box(AtomicOrdering::AcqRel));
    })?;
    record_caught("atomicAcquireStore", || {
        AtomicU8::new(0).store(1, std::hint::black_box(AtomicOrdering::Acquire));
    })?;
    record_caught("atomicAcqRelStore", || {
        AtomicU8::new(0).store(1, std::hint::black_box(AtomicOrdering::AcqRel));
    })?;
    record_caught("atomicAcqRelFailure", || {
        let _value = AtomicU8::new(0).compare_exchange(
            0,
            1,
            AtomicOrdering::Relaxed,
            std::hint::black_box(AtomicOrdering::AcqRel),
        );
    })?;
    record_caught("atomicReleaseFailure", || {
        let _value = AtomicU8::new(0).compare_exchange(
            0,
            1,
            AtomicOrdering::Relaxed,
            std::hint::black_box(AtomicOrdering::Release),
        );
    })?;
    record_caught("atomicAcqRelWeakFailure", || {
        let _value = AtomicU8::new(0).compare_exchange_weak(
            0,
            1,
            AtomicOrdering::Relaxed,
            std::hint::black_box(AtomicOrdering::AcqRel),
        );
    })?;
    record_caught("atomicReleaseWeakFailure", || {
        let _value = AtomicU8::new(0).compare_exchange_weak(
            0,
            1,
            AtomicOrdering::Relaxed,
            std::hint::black_box(AtomicOrdering::Release),
        );
    })?;
    record_caught("atomicFenceOrdering", || {
        fence(std::hint::black_box(AtomicOrdering::Relaxed))
    })?;
    record_caught("debugMap", || {
        let _text = format!("{BadMapDebug:?}");
    })?;
    record_caught("debugStructFieldsFinish", || {
        let _text = format!("{MismatchedFields:?}");
    })?;
    record_caught("stringDisplay", || {
        let _text = BadDisplay.to_string();
    })?;
    record_caught("stringFormat", || {
        let _text = std::fmt::format(format_args!("{BadDisplay}"));
    })?;
    record_caught("durationSum", || {
        let _duration = [Duration::MAX, Duration::from_nanos(1)]
            .into_iter()
            .sum::<Duration>();
    })?;
    record_caught("threadNameNul", || {
        let _thread = std::thread::Builder::new()
            .name("bad\0name".to_owned())
            .spawn(|| {});
    })?;
    record_caught("stepByZero", || {
        let _iterator = (0..1).step_by(std::hint::black_box(0));
    })?;
    record_caught("stepForward", || {
        let _item = (i8::MAX..).nth(std::hint::black_box(1));
    })?;
    record_caught("rangeCountOverflow", || {
        let _count = (0_u64..=u64::MAX).count();
    })?;
    // A condition variable checks the mutex it waits with only where the standard library builds
    // it on pthread's; on a host whose does not, the site is located in that source instead.
    let mixed = caught(|| {
        let condition = std::sync::Condvar::new();
        let first = Mutex::new(());
        let second = Mutex::new(());
        if let Ok(guard) = first.lock() {
            let _waited = condition.wait_timeout(guard, Duration::ZERO);
        }
        if let Ok(guard) = second.lock() {
            let _waited = condition.wait_timeout(guard, Duration::ZERO);
        }
    })?;
    match mixed {
        Some(location) => record("condvarMixedMutexes", Ok(location))?,
        None => match family_field("condvarMixedMutexes") {
            Some(field) => println!("{field}\tunreachable"),
            None => {
                return Err(io::Error::other(
                    "the location oracle has no family for condvarMixedMutexes",
                ));
            }
        },
    }
    collections::record()?;
    iterators::record_cases()?;
    forwarded::record()?;
    for name in iterators::UNREACHABLE {
        let Some(field) = family_field(name) else {
            return Err(io::Error::other(format!(
                "the location oracle has no family for {name}"
            )));
        };
        println!("{field}\tunreachable");
    }
    library::record_sites()?;
    for (name, operation) in [
        ("arrayCloneElement", slices::array_clone_element as fn()),
        (
            "arrayIntoIterCloneElement",
            slices::array_into_iter_clone_element,
        ),
        ("sliceNeElement", slices::slice_ne_element),
        ("sliceContainsCompare", slices::slice_contains_compare),
        (
            "slicePartialCompareElement",
            slices::slice_partial_compare_element,
        ),
        ("sliceIsSortedCompare", slices::slice_is_sorted_compare),
        (
            "sliceExtendFromSliceClone",
            slices::slice_extend_from_slice_clone,
        ),
        ("sliceFillCloneFrom", slices::slice_fill_clone_from),
        (
            "sliceJoinSeparatorClone",
            slices::slice_join_separator_clone,
        ),
        ("sliceSortCompare", slices::slice_sort_compare),
        ("sliceSortByKeyCompare", slices::slice_sort_by_key_compare),
        (
            "sliceSortByCachedKeyCompare",
            slices::slice_sort_by_cached_key_compare,
        ),
        (
            "sliceSortUnstableCompare",
            slices::slice_sort_unstable_compare,
        ),
        (
            "sliceSortUnstableByKeyCompare",
            slices::slice_sort_unstable_by_key_compare,
        ),
        (
            "sliceSelectNthUnstableCompare",
            slices::slice_select_nth_unstable_compare,
        ),
        (
            "sliceSelectNthUnstableByKeyCompare",
            slices::slice_select_nth_unstable_by_key_compare,
        ),
        ("selectNthUnstableIndex", slices::select_nth_unstable_index),
    ] {
        record_caught(name, operation)?;
    }
    if FAILED.load(AtomicOrdering::Relaxed) {
        return Err(io::Error::other("some sites could not be located"));
    }
    Ok(())
}
