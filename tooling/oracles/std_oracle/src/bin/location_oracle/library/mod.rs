//! The sites of the rest of the library: comparisons and clones of wrappers, `Ord`'s defaults,
//! `NonZero`, `Wrapping` and `Saturating`, clamps, radixes, the `Fn` traits and what a pin's
//! `map_unchecked` calls.
mod env;
mod lazily;
mod probes;
mod proc_macro_sites;
mod wrappers;

use std::future::Future;
use std::hint::black_box;
use std::io;
use std::num::{NonZero, Saturating, Wrapping};
use std::pin::Pin;
use std::process::Command;
use std::task::{Context, Waker};

use probes::{Converted, DefaultProbe, NonEqProbe, Probe, site, tracked_body, tracked_value};

use super::record_caught;

pub(super) fn record_sites() -> io::Result<()> {
    env::record_sites()?;
    lazily::record_sites()?;
    proc_macro_sites::record_sites()?;
    site("tupleCloneField", 1, 1, || {
        let _value = (Probe(0),).clone();
    })?;
    site("closureCloneCapture", 1, 1, || {
        let probe = Probe(0);
        let closure = move || {
            let _held = &probe;
        };
        let _copy = closure.clone();
    })?;
    site("tupleEqField", 2, 1, || {
        let _value = (Probe(0),) == (Probe(0),);
    })?;
    site("tuplePartialCmpField", 3, 1, || {
        let _value = (Probe(0),).partial_cmp(&(Probe(0),));
    })?;
    site("tupleLtLastField", 4, 1, || {
        let _value = (Probe(0),) < (Probe(1),);
    })?;
    site("tupleLeLastField", 5, 1, || {
        let _value = (Probe(0),) <= (Probe(1),);
    })?;
    site("tupleGtLastField", 6, 1, || {
        let _value = (Probe(1),) > (Probe(0),);
    })?;
    site("tupleGeLastField", 7, 1, || {
        let _value = (Probe(1),) >= (Probe(0),);
    })?;
    site("partialEqNeEq", 2, 1, || {
        let _value = NonEqProbe(0) != NonEqProbe(1);
    })?;
    site("partialOrdLtPartialCmp", 3, 1, || {
        let _value = DefaultProbe(0) < DefaultProbe(1);
    })?;
    site("partialOrdLePartialCmp", 3, 1, || {
        let _value = DefaultProbe(0) <= DefaultProbe(1);
    })?;
    site("partialOrdGtPartialCmp", 3, 1, || {
        let _value = DefaultProbe(1) > DefaultProbe(0);
    })?;
    site("partialOrdGePartialCmp", 3, 1, || {
        let _value = DefaultProbe(1) >= DefaultProbe(0);
    })?;
    site("partialOrdChainingLessPartialCmp", 3, 1, || {
        let _value = (DefaultProbe(0), DefaultProbe(0)) < (DefaultProbe(1), DefaultProbe(0));
    })?;
    site("partialOrdChainingGreaterPartialCmp", 3, 1, || {
        let _value = (DefaultProbe(1), DefaultProbe(0)) > (DefaultProbe(0), DefaultProbe(0));
    })?;
    site("ordClampBounds", 5, 1, || {
        let _value = Probe(1).clamp(Probe(0), Probe(2));
    })?;
    site("ordClampBelow", 4, 1, || {
        let _value = Probe(1).clamp(Probe(0), Probe(2));
    })?;
    site("ordClampAbove", 6, 1, || {
        let _value = Probe(1).clamp(Probe(0), Probe(2));
    })?;
    site("ordMaxCompare", 4, 1, || {
        let _value = Probe(0).max(Probe(1));
    })?;
    site("ordMinCompare", 4, 1, || {
        let _value = Probe(0).min(Probe(1));
    })?;
    wrappers::reference_sites()?;
    wrappers::wrapper_sites()?;
    wrappers::range_sites()?;
    non_zero_sites()?;
    Ok(())
}

/// `NonZero`'s negation, which overflows in the integer's `Neg` that it calls.
fn non_zero_sites() -> io::Result<()> {
    record_caught("nonZeroNegI8Overflow", || {
        let _value = -black_box(NonZero::<i8>::MIN);
    })?;
    record_caught("nonZeroNegI16Overflow", || {
        let _value = -black_box(NonZero::<i16>::MIN);
    })?;
    record_caught("nonZeroNegI32Overflow", || {
        let _value = -black_box(NonZero::<i32>::MIN);
    })?;
    record_caught("nonZeroNegI64Overflow", || {
        let _value = -black_box(NonZero::<i64>::MIN);
    })?;
    record_caught("nonZeroNegI128Overflow", || {
        let _value = -black_box(NonZero::<i128>::MIN);
    })?;
    record_caught("nonZeroNegIsizeOverflow", || {
        let _value = -black_box(NonZero::<isize>::MIN);
    })?;
    // A `#[track_caller]` function as a value reports the method of the `Fn` trait it is called
    // through.
    // An async body that tracks its caller, polled through a pin, reports `Pin`'s `poll`.
    site("futurePinPoll", 9, 1, || {
        let mut boxed = Box::pin(tracked_body());
        let mut context = Context::from_waker(Waker::noop());
        let _polled = Future::poll(Pin::new(&mut boxed), &mut context);
    })?;
    // `try_into` tracks no caller, so the `try_from` it calls reports the library's line; the
    // infallible `try_from` calls `into`, which tracks, and hands its line to `from`.
    site("tryIntoTryFrom", 11, 1, || {
        let _converted: Result<Converted, ()> = NonEqProbe(0).try_into();
    })?;
    site("tryFromInto", 10, 1, || {
        #[expect(
            clippy::unnecessary_fallible_conversions,
            reason = "the infallible `try_from` is the site whose location is recorded"
        )]
        let _converted = <Converted as TryFrom<Probe>>::try_from(Probe(0));
    })?;
    // A command makes its streams by the `into` of what it takes.
    site("commandStdinInto", 13, 1, || {
        Command::new("true").stdin(Probe(0));
    })?;
    site("commandStdoutInto", 13, 1, || {
        Command::new("true").stdout(Probe(0));
    })?;
    site("commandStderrInto", 13, 1, || {
        Command::new("true").stderr(Probe(0));
    })?;
    site("fnCall", 8, 1, || called_by_fn(tracked_value))?;
    site("fnMutCallMut", 8, 1, || called_by_fn_mut(tracked_value))?;
    site("fnOnceCallOnce", 8, 1, || called_by_fn_once(tracked_value))?;
    // A borrow of a tracked closure reports the line of the borrow's impl that forwards the call.
    site("fnRefCall", 8, 1, || called_by_fn::<&_>(&tracked_closure()))?;
    site("fnRefCallMut", 8, 1, || {
        called_by_fn_mut::<&_>(&tracked_closure())
    })?;
    site("fnRefCallOnce", 8, 1, || {
        called_by_fn_once::<&_>(&tracked_closure())
    })?;
    site("fnMutRefCallMut", 8, 1, || {
        called_by_fn_mut(&mut tracked_closure())
    })?;
    site("fnMutRefCallOnce", 8, 1, || {
        called_by_fn_once::<&mut _>(&mut tracked_closure())
    })?;
    // `AssertUnwindSafe`'s `FnOnce` calls what it holds on a line of its own.
    site("assertUnwindSafeCallOnce", 8, 1, || {
        called_by_fn_once(std::panic::AssertUnwindSafe(tracked_closure()));
    })?;
    // A tracked closure a pin's `map_unchecked` calls reports the line it is called on there.
    site("pinMapUnchecked", 8, 1, || {
        let value = 0_u8;
        // SAFETY: the closure gives back the reference it is handed, whose value never moves.
        let _mapped = unsafe {
            Pin::new(&value).map_unchecked(
                #[track_caller]
                |pinned: &u8| {
                    tracked_value();
                    pinned
                },
            )
        };
    })?;
    site("pinMapUncheckedMut", 8, 1, || {
        let mut value = 0_u8;
        // SAFETY: the closure gives back the reference it is handed, whose value never moves.
        let _mapped = unsafe {
            Pin::new(&mut value).map_unchecked_mut(
                #[track_caller]
                |pinned: &mut u8| {
                    tracked_value();
                    pinned
                },
            )
        };
    })?;
    record_caught("boolClamp", || {
        let _value = false.clamp(black_box(true), false);
    })?;
    record_caught("floatClampF32", || {
        let _value = 1.0_f32.clamp(black_box(2.0), 1.0);
    })?;
    record_caught("floatClampF64", || {
        let _value = 1.0_f64.clamp(black_box(2.0), 1.0);
    })?;
    record_caught("integerFromStrRadixI8", || {
        let _value = i8::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixI16", || {
        let _value = i16::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixI32", || {
        let _value = i32::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixI64", || {
        let _value = i64::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixI128", || {
        let _value = i128::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixIsize", || {
        let _value = isize::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixU8", || {
        let _value = u8::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixU16", || {
        let _value = u16::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixU32", || {
        let _value = u32::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixU64", || {
        let _value = u64::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixU128", || {
        let _value = u128::from_str_radix("1", black_box(37));
    })?;
    record_caught("integerFromStrRadixUsize", || {
        let _value = usize::from_str_radix("1", black_box(37));
    })?;
    record_caught("wrappingDiv", || {
        let _value = Wrapping(1_u8) / Wrapping(black_box(0));
    })?;
    record_caught("wrappingRem", || {
        let _value = Wrapping(1_u8) % Wrapping(black_box(0));
    })?;
    record_caught("saturatingDiv", || {
        let _value = Saturating(1_u8) / Saturating(black_box(0));
    })?;
    record_caught("saturatingRem", || {
        let _value = Saturating(1_u8) % Saturating(black_box(0));
    })?;
    Ok(())
}

/// The oracle field of a library site.
pub(super) fn field(name: &str) -> Option<&'static str> {
    same_named_fields!("library", name;
        "integerPowI8Overflow", "integerPowI16Overflow", "integerPowI32Overflow",
        "integerPowI64Overflow", "integerPowI128Overflow", "integerPowIsizeOverflow",
        "integerPowU8Overflow", "integerPowU16Overflow", "integerPowU32Overflow",
        "integerPowU64Overflow", "integerPowU128Overflow", "integerPowUsizeOverflow",
        "integerAbsI8Overflow", "integerAbsI16Overflow", "integerAbsI32Overflow",
        "integerAbsI64Overflow", "integerAbsI128Overflow", "integerAbsIsizeOverflow",
        "integerNextPowerOfTwoU8Overflow", "integerNextPowerOfTwoU16Overflow",
        "integerNextPowerOfTwoU32Overflow", "integerNextPowerOfTwoU64Overflow",
        "integerNextPowerOfTwoU128Overflow", "integerNextPowerOfTwoUsizeOverflow",
        "panicInCleanup", "threadSpawnFailure", "scopeSpawnFailure", "durationNew",
        "durationFromSecsF64", "durationFromSecsF32", "durationAdd", "durationSub", "durationMul",
        "panicSetHook", "panicTakeHook", "refCellTake", "refCellSwapSelf", "refCellSwapOther",
        "sliceRotateRight", "refCellThreadLocal", "ordClampDefault",
        "futurePollAfterEnd", "atomicReleaseLoad", "atomicAcqRelLoad", "atomicAcquireStore",
        "atomicAcqRelStore", "atomicAcqRelFailure", "atomicReleaseFailure",
        "atomicAcqRelWeakFailure", "atomicReleaseWeakFailure",
        "atomicFenceOrdering", "threadNameNul", "threadLocalAccess", "condvarMixedMutexes",
        "tupleCloneField", "tupleEqField", "tuplePartialCmpField", "tupleLtLastField",
        "tupleLeLastField", "tupleGtLastField", "tupleGeLastField", "partialEqNeEq",
        "partialOrdLtPartialCmp", "partialOrdLePartialCmp", "partialOrdGtPartialCmp",
        "partialOrdGePartialCmp", "partialOrdChainingLessPartialCmp",
        "partialOrdChainingGreaterPartialCmp", "ordClampBounds", "ordClampBelow", "ordClampAbove",
        "ordMaxCompare", "ordMinCompare", "mutRefEqValue", "mutRefPartialCmpValue",
        "mutRefLtValue", "mutRefLeValue", "mutRefGtValue", "mutRefGeValue", "refEqValue",
        "refPartialCmpValue", "refLtValue", "refLeValue", "refGtValue", "refGeValue",
        "reverseCloneValue",
        "reverseEqValue", "reversePartialCmpValue", "reverseLtValue", "reverseLeValue",
        "reverseGtValue", "reverseGeValue", "maxByKeyCompare", "minByKeyCompare",
        "sendErrorCloneValue", "sendErrorEqValue", "trySendErrorCloneValue", "trySendErrorEqValue",
        "boxCloneValue", "boxFromSliceElement", "boxEqValue", "boxPartialCmpValue", "boxLtValue", "boxLeValue",
        "boxGtValue", "boxGeValue", "pollCloneReady", "pollEqReady", "pollPartialCmpReady",
        "resultCloneOk", "resultCloneErr", "resultEqOk", "resultEqErr", "resultPartialCmpOk",
        "resultPartialCmpErr", "durationMulScalar",
        "cellEqValue", "cellPartialCmpValue", "cellLtValue", "cellLeValue", "cellGtValue",
        "cellGeValue", "resultClonedValue", "rcMakeMutCloneValue", "rcEqValue",
        "rcEqIdentityValue", "rcPartialCmpValue", "rcLtValue", "rcLeValue", "rcGtValue",
        "rcGeValue", "toOwnedCloneValue", "optionClonedValue", "optionCloneValue", "optionEqValue",
        "optionPartialCmpValue", "rangeToCloneEnd", "rangeToEqEnd", "rangeToInclusiveCloneEnd",
        "rangeToInclusiveEqEnd", "rangeBoundsContainsIncludedStart",
        "rangeBoundsContainsExcludedStart", "rangeBoundsContainsIncludedEnd",
        "rangeBoundsContainsExcludedEnd", "cowEqValue", "cowPartialCmpValue",
        "rangeIsEmptyCompare", "rangeInclusiveIsEmptyCompare", "rangeCloneStart", "rangeCloneEnd",
        "rangeEqStart", "rangeEqEnd", "rangeInclusiveCloneStart", "rangeInclusiveCloneEnd",
        "rangeInclusiveEqStart", "rangeInclusiveEqEnd", "rangeFromCloneStart", "rangeFromEqStart",
        "boundClonedValue", "boundCloneValue", "boundEqValue", "nonZeroNegI8Overflow",
        "nonZeroNegI16Overflow", "nonZeroNegI32Overflow", "nonZeroNegI64Overflow",
        "nonZeroNegI128Overflow", "nonZeroNegIsizeOverflow", "floatClampF32", "floatClampF64",
        "closureCloneCapture", "boolClamp", "futurePinPoll", "tryIntoTryFrom", "tryFromInto", "fnCall", "fnMutCallMut", "fnOnceCallOnce",
        "fnRefCall", "fnRefCallMut", "fnRefCallOnce", "fnMutRefCallMut", "fnMutRefCallOnce",
        "assertUnwindSafeCallOnce",
        "pinMapUnchecked", "pinMapUncheckedMut",
        "iteratorMaxByKeyCompare", "iteratorMinByKeyCompare", "integerFromStrRadixI8",
        "integerFromStrRadixI16", "integerFromStrRadixI32", "integerFromStrRadixI64",
        "integerFromStrRadixI128", "integerFromStrRadixIsize", "integerFromStrRadixU8",
        "integerFromStrRadixU16", "integerFromStrRadixU32", "integerFromStrRadixU64",
        "integerFromStrRadixU128", "integerFromStrRadixUsize", "wrappingDiv", "wrappingRem",
        "saturatingDiv", "saturatingRem", "onceCellReentrantInit", "lazyCellPoisoned",
        "lazyLockPoisoned", "lazyCellForceCalled", "lazyCellForceMutCalled", "lazyLockForceCalled",
        "lazyLockForceMutCalled", "onceWaitPoisoned", "onceCellCloneValue", "onceLockCloneValue", "cursorCloneInner",
        "cursorCloneFromInner",
        "cursorEqInner", "toOwnedCloneIntoValue", "cloneFromClone",
        "optionCloneFromValue", "resultCloneFromOk", "resultCloneFromErr", "reverseCloneFromValue",
        "boxCloneFromValue", "boxSliceCloneFromElement", "arrayCloneFromElement", "envArgsNext", "envArgsNextBack", "envVarsKey", "envVarsValue", "envSetVar",
        "envRemoveVar", "commandStdinInto", "commandStdoutInto", "commandStderrInto", "fileFromRawFd", "descriptorFromRawFd",
        "procMacroBridge", "procMacroPunctNew", "procMacroLiteralF32Unsuffixed",
        "procMacroLiteralF32Suffixed", "procMacroLiteralF64Unsuffixed",
        "procMacroLiteralF64Suffixed", "procMacroFromTreesSizeHint", "procMacroFromTreesForEach",
        "procMacroFromStreamsSizeHint", "procMacroFromStreamsForEach",
        "procMacroExtendTreesSizeHint", "procMacroExtendTreesForEach",
        "procMacroExtendStreamsSizeHint", "procMacroExtendStreamsForEach",
    )
}

fn called_by_fn<Called: Fn()>(called: Called) {
    called();
}

fn called_by_fn_mut<Called: FnMut()>(mut called: Called) {
    called();
}

fn called_by_fn_once<Called: FnOnce()>(called: Called) {
    called();
}

/// A closure that tracks its caller, which reports where it is called.
fn tracked_closure() -> impl Fn() {
    #[track_caller]
    || tracked_value()
}
