import { describe, expect, it } from "vitest";
import { Formatter, type FormatSpec, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { finish as finishHasher, writeU32 as writeU32Hasher, writeU64 as writeU64Hasher } from "../src/hash/hash.ts";
import { DefaultHasher } from "../src/hash/sip.ts";
import { fromFn, of } from "../src/iter/sources.ts";
import {
	Duration,
	TryFromFloatSecsError,
	Add as AddDuration,
	CloneDuration,
	Copy as CopyDuration,
	DebugDuration,
	DefaultDuration,
	Div as DivDuration,
	HashDuration,
	MAX as MAXDuration,
	MICROSECOND as MICROSECONDDuration,
	MILLISECOND as MILLISECONDDuration,
	Mul as MulDuration,
	NANOSECOND as NANOSECONDDuration,
	OrdDuration,
	PartialEqDuration,
	PartialOrdDuration,
	SECOND as SECONDDuration,
	Sub as SubDuration,
	ZERO as ZERODuration,
	absDiff as absDiffDuration,
	add as addDuration,
	asMicros as asMicrosDuration,
	asMillis as asMillisDuration,
	asNanos as asNanosDuration,
	asSecs as asSecsDuration,
	asSecsF32 as asSecsF32Duration,
	asSecsF64 as asSecsF64Duration,
	checkedAdd as checkedAddDuration,
	checkedDiv as checkedDivDuration,
	checkedMul as checkedMulDuration,
	checkedSub as checkedSubDuration,
	div as divDuration,
	divDurationF64 as divDurationF64Duration,
	divF64 as divF64Duration,
	fromMicros as fromMicrosDuration,
	fromMillis as fromMillisDuration,
	fromNanos as fromNanosDuration,
	fromSecs as fromSecsDuration,
	fromSecsF32 as fromSecsF32Duration,
	fromSecsF64 as fromSecsF64Duration,
	isZero as isZeroDuration,
	mul as mulDuration,
	mulDuration as mulDurationDuration,
	mulF64 as mulF64Duration,
	newDuration,
	saturatingAdd as saturatingAddDuration,
	saturatingMul as saturatingMulDuration,
	saturatingSub as saturatingSubDuration,
	sub as subDuration,
	subsecMicros as subsecMicrosDuration,
	subsecMillis as subsecMillisDuration,
	subsecNanos as subsecNanosDuration,
	tryFromSecsF32 as tryFromSecsF32Duration,
	tryFromSecsF64 as tryFromSecsF64Duration,
	CloneTryFromFloatSecsError,
	DebugTryFromFloatSecsError,
	DisplayTryFromFloatSecsError,
	PartialEqTryFromFloatSecsError,
} from "../src/time/duration.ts";
import { Sum as SumDuration, sum as sumDuration, sumOk as sumOkDuration, sumSome as sumSomeDuration } from "../src/time/sum.ts";
import {
	Instant,
	SystemTime,
	SystemTimeError,
	AddInstant,
	AddSystemTime,
	CloneInstant,
	CloneSystemTime,
	CopyInstant,
	CopySystemTime,
	DebugInstant,
	DebugSystemTime,
	HashInstant,
	HashSystemTime,
	OrdInstant,
	OrdSystemTime,
	PartialEqInstant,
	PartialEqSystemTime,
	PartialOrdInstant,
	PartialOrdSystemTime,
	SubInstant,
	SubSystemTime,
	UNIX_EPOCH as UNIX_EPOCHSystemTime,
	addInstant,
	addSystemTime,
	checkedAddInstant,
	checkedAddSystemTime,
	checkedDurationSince as checkedDurationSinceInstant,
	checkedSubInstant,
	checkedSubSystemTime,
	durationSinceInstant,
	durationSinceSystemTime,
	elapsedInstant,
	elapsedSystemTime,
	nowInstant,
	nowSystemTime,
	saturatingDurationSince as saturatingDurationSinceInstant,
	subDuration as subDurationInstant,
	subInstant,
	subSystemTime,
	CloneSystemTimeError,
	DebugSystemTimeError,
	DisplaySystemTimeError,
	durationSystemTimeError,
} from "../src/time/points.ts";

const defaultSpec: FormatSpec = {
  fill: " ",
  align: null,
  sign: null,
  alternate: false,
  zeroPad: false,
  width: null,
  precision: null,
  debugHex: null,
};

function render<T>(
  value: T,
  record: { fmt(value: T, formatter: Formatter): unknown },
  changes: Partial<FormatSpec> = {},
): string {
  const formatter = new Formatter({ ...defaultSpec, ...changes });
  record.fmt(value, formatter);
  return toStringFormatter(formatter);
}

describe("Duration", () => {
  it("constructs and exposes every unit exactly", () => {
    expect(newDuration(2n, 1_500_000_001)).toEqual(new Duration(3n, 500_000_001));
    expect(fromSecsDuration(4n)).toEqual(new Duration(4n, 0));
    expect(fromMillisDuration(2_569n)).toEqual(new Duration(2n, 569_000_000));
    expect(fromMicrosDuration(1_000_002n)).toEqual(new Duration(1n, 2_000));
    expect(fromNanosDuration(1_000_000_123n)).toEqual(new Duration(1n, 123));
    expect(ZERODuration).toEqual(new Duration(0n, 0));
    expect(MAXDuration).toEqual(new Duration(18_446_744_073_709_551_615n, 999_999_999));
    expect(SECONDDuration).toEqual(new Duration(1n, 0));
    expect(MILLISECONDDuration).toEqual(new Duration(0n, 1_000_000));
    expect(MICROSECONDDuration).toEqual(new Duration(0n, 1_000));
    expect(NANOSECONDDuration).toEqual(new Duration(0n, 1));
    expect(Object.isFrozen(SECONDDuration)).toBe(true);
    expect(() => newDuration(18_446_744_073_709_551_615n, 1_000_000_000))
      .toThrow("adding carry-over seconds from nanoseconds should not exceed u64::MAX");
  });

  it("implements all integer and float accessors", () => {
    const value = newDuration(5n, 730_023_852);
    expect(isZeroDuration(ZERODuration)).toBe(true);
    expect(isZeroDuration(value)).toBe(false);
    expect(asSecsDuration(value)).toBe(5n);
    expect(subsecMillisDuration(value)).toBe(730);
    expect(subsecMicrosDuration(value)).toBe(730_023);
    expect(subsecNanosDuration(value)).toBe(730_023_852);
    expect(asMillisDuration(value)).toBe(5_730n);
    expect(asMicrosDuration(value)).toBe(5_730_023n);
    expect(asNanosDuration(value)).toBe(5_730_023_852n);
    expect(asSecsF64Duration(value)).toBe(5.730023852);
    expect(asSecsF32Duration(value)).toBe(Math.fround(5.730023852));
    // The seconds are rounded to `f32` once, not to `f64` first.
    expect(asSecsF32Duration(newDuration((1n << 53n) + (1n << 29n) + 1n, 0))).toBe(2 ** 53 + 2 ** 30);
  });

  it("converts IEEE floats with Rust's ties-to-even rounding", () => {
    expect(fromSecsF64Duration(0.999e-9)).toEqual(NANOSECONDDuration);
    expect(fromSecsF64Duration(2.7)).toEqual(new Duration(2n, 700_000_000));
    expect(fromSecsF32Duration(Math.fround(2.7))).toEqual(
      new Duration(2n, 700_000_048),
    );
    const tieDown = new DataView(new ArrayBuffer(4));
    tieDown.setUint32(0, 0x3a80_0000, false);
    expect(fromSecsF32Duration(tieDown.getFloat32(0, false))).toEqual(
      new Duration(0n, 976_562),
    );
    const tieUp = new DataView(new ArrayBuffer(4));
    tieUp.setUint32(0, 0x3b40_0000, false);
    expect(fromSecsF32Duration(tieUp.getFloat32(0, false))).toEqual(
      new Duration(0n, 2_929_688),
    );
    const negative = tryFromSecsF64Duration(-1);
    expect(negative.ok).toBe(false);
    if (!negative.ok) {
      expect(render(negative.error, DisplayTryFromFloatSecsError)).toBe(
        "cannot convert float seconds to Duration: value is negative",
      );
      expect(render(negative.error, DebugTryFromFloatSecsError)).toBe(
        "TryFromFloatSecsError { kind: Negative }",
      );
      expect(PartialEqTryFromFloatSecsError.eq(
        negative.error,
        CloneTryFromFloatSecsError.clone(negative.error),
      )).toBe(true);
    }
    const overflow = tryFromSecsF32Duration(Infinity);
    expect(overflow.ok).toBe(false);
    if (!overflow.ok) expect(overflow.error.kind).toBe("OverflowOrNan");
    expect(() => fromSecsF64Duration(Number.NaN)).toThrow(
      "cannot convert float seconds to Duration: value is either too big or NaN",
    );
    expect(() => fromSecsF32Duration(-1)).toThrow(
      "cannot convert float seconds to Duration: value is negative",
    );
  });

  it("implements checked, saturating, scalar, and ratio arithmetic", () => {
    const two = fromSecsDuration(2n);
    const half = fromMillisDuration(500n);
    expect(checkedAddDuration(two, half)).toEqual(new Duration(2n, 500_000_000));
    expect(checkedAddDuration(MAXDuration, NANOSECONDDuration)).toBeNull();
    expect(checkedSubDuration(two, half)).toEqual(new Duration(1n, 500_000_000));
    expect(checkedSubDuration(half, two)).toBeNull();
    expect(checkedMulDuration(half, 3)).toEqual(new Duration(1n, 500_000_000));
    expect(checkedMulDuration(MAXDuration, 2)).toBeNull();
    expect(checkedDivDuration(two, 4)).toEqual(half);
    expect(checkedDivDuration(two, 0)).toBeNull();
    expect(saturatingAddDuration(MAXDuration, NANOSECONDDuration)).toBe(MAXDuration);
    expect(saturatingSubDuration(half, two)).toBe(ZERODuration);
    expect(saturatingMulDuration(MAXDuration, 2)).toBe(MAXDuration);
    expect(absDiffDuration(two, half)).toEqual(new Duration(1n, 500_000_000));
    expect(addDuration(two, half)).toEqual(new Duration(2n, 500_000_000));
    expect(subDuration(two, half)).toEqual(new Duration(1n, 500_000_000));
    expect(mulDuration(half, 3)).toEqual(new Duration(1n, 500_000_000));
    expect(mulDurationDuration(3, half)).toEqual(new Duration(1n, 500_000_000));
    expect(divDuration(two, 4)).toEqual(half);
    expect(mulF64Duration(new Duration(2n, 700_000_000), 3.14)).toEqual(
      new Duration(8n, 478_000_000),
    );
    expect(divF64Duration(new Duration(2n, 700_000_000), 3.14)).toEqual(
      new Duration(0n, 859_872_611),
    );
    expect(divDurationF64Duration(new Duration(2n, 700_000_000), new Duration(5n, 400_000_000)))
      .toBe(0.5);
    expect(sumDuration(of([two, half]))).toEqual(new Duration(2n, 500_000_000));
    expect(sumDuration(of([]))).toEqual(ZERODuration);
    expect(sumSomeDuration(of([two, null, half]))).toBeNull();
    expect(sumSomeDuration(of([two, half]))).toEqual(new Duration(2n, 500_000_000));
    expect(sumOkDuration(of([{ ok: true, value: two }, { ok: false, error: "no" }]))).toEqual({ ok: false, error: "no" });
  });

  it("uses std's exact arithmetic panic messages", () => {
    expect(() => addDuration(MAXDuration, NANOSECONDDuration)).toThrow(
      "adding durations should not exceed u64::MAX",
    );
    expect(() => subDuration(ZERODuration, NANOSECONDDuration)).toThrow(
      "subtracting durations should not be negative",
    );
    expect(() => mulDuration(MAXDuration, 2)).toThrow(
      "multiplying duration by scalar should not exceed u64::MAX",
    );
    expect(() => divDuration(SECONDDuration, 0)).toThrow(
      "divisor should not be zero",
    );
    // The nanoseconds carry into the seconds once every duration is taken.
    const parts = [MAXDuration, NANOSECONDDuration];
    let taken = 0;
    expect(() => sumDuration(fromFn(() => parts[taken++] ?? null))).toThrow(
      "sum over duration iterator should not overflow u64::MAX",
    );
    expect(taken).toBe(3);
  });

  it("matches std Debug output, including precision, width, alignment, and sign", () => {
    const cases: readonly [Duration, string][] = [
      [new Duration(1n, 500_000_000), "1.5s"],
      [fromMillisDuration(2n), "2ms"],
      [new Duration(1n, 1), "1.000000001s"],
      [ZERODuration, "0ns"],
      [fromNanosDuration(1_500n), "1.5µs"],
    ];
    for (const [value, expected] of cases) {
      expect(render(value, DebugDuration)).toBe(expected);
    }
    expect(render(new Duration(1n, 555_000_000), DebugDuration, { precision: 2 }))
      .toBe("1.56s");
    expect(render(new Duration(2n, 500_000_000), DebugDuration, { precision: 0 }))
      .toBe("2s");
    expect(render(SECONDDuration, DebugDuration, { width: 6 })).toBe("1s    ");
    expect(render(SECONDDuration, DebugDuration, { width: 6, align: "right" }))
      .toBe("    1s");
    expect(render(SECONDDuration, DebugDuration, { width: 7, align: "center", fill: "-" }))
      .toBe("--1s---");
    expect(render(SECONDDuration, DebugDuration, { sign: "+" })).toBe("+1s");
  });

  it("provides all derived and operator records", () => {
    const one = SECONDDuration;
    const two = fromSecsDuration(2n);
    expect(CloneDuration.clone(one)).toBe(one);
    expect(CopyDuration.clone(one)).toBe(one);
    expect(PartialEqDuration.eq(one, SECONDDuration)).toBe(true);
    expect(PartialOrdDuration.partialCmp(one, two)).toBe("Less");
    expect(OrdDuration.cmp(two, one)).toBe("Greater");
    expect(DefaultDuration.default()).toBe(ZERODuration);
    expect(AddDuration.add(one, one)).toEqual(two);
    expect(SubDuration.sub(two, one)).toEqual(one);
    expect(MulDuration.mul(one, 2)).toEqual(two);
    expect(DivDuration.div(two, 2)).toEqual(one);
    expect(SumDuration.sum(of([one, two]))).toEqual(fromSecsDuration(3n));
    const actual = new DefaultHasher();
    HashDuration.hash(new Duration(3n, 4), actual);
    const expected = new DefaultHasher();
    writeU64Hasher(expected, 3n);
    writeU32Hasher(expected, 4);
    expect(finishHasher(actual)).toBe(finishHasher(expected));
  });
});

describe("Instant", () => {
  it("implements monotonic duration and checked point arithmetic", () => {
    const early = new Instant(1_000_000_000n);
    const late = new Instant(3_500_000_000n);
    expect(durationSinceInstant(late, early)).toEqual(new Duration(2n, 500_000_000));
    expect(durationSinceInstant(early, late)).toBe(ZERODuration);
    expect(saturatingDurationSinceInstant(early, late)).toBe(ZERODuration);
    expect(checkedDurationSinceInstant(early, late)).toBeNull();
    expect(checkedAddInstant(early, SECONDDuration)).toEqual(new Instant(2_000_000_000n));
    expect(checkedSubInstant(early, SECONDDuration)).toEqual(new Instant(0n));
    // An instant before the clock's zero is one, as Rust's `Timespec` holds it.
    expect(checkedSubInstant(early, fromSecsDuration(2n))).toEqual(new Instant(early.ticks - 2_000_000_000n));
    expect(render(new Instant(-1n), DebugInstant)).toBe("Instant { tv_sec: -1, tv_nsec: 999999999 }");
    expect(addInstant(early, SECONDDuration)).toEqual(new Instant(2_000_000_000n));
    expect(subDurationInstant(late, SECONDDuration)).toEqual(new Instant(2_500_000_000n));
    expect(subInstant(late, early)).toEqual(new Duration(2n, 500_000_000));
    expect(() => subDurationInstant(new Instant(-(1n << 63n) * 1_000_000_000n), NANOSECONDDuration)).toThrow(
      "overflow when subtracting duration from instant",
    );
    const maximum = new Instant(
      ((1n << 63n) - 1n) * 1_000_000_000n + 999_999_999n,
    );
    expect(checkedAddInstant(maximum, NANOSECONDDuration)).toBeNull();
    expect(() => addInstant(maximum, NANOSECONDDuration)).toThrow(
      "overflow when adding duration to instant",
    );
    expect(nowInstant().ticks >= 0n).toBe(true);
    expect(elapsedInstant(new Instant(0n)).secs >= 0n).toBe(true);
  });

  it("provides Debug, comparison, copying, hashing, and operator records", () => {
    const early = new Instant(1_000_000_002n);
    const late = new Instant(2_000_000_003n);
    expect(render(early, DebugInstant)).toBe(
      "Instant { tv_sec: 1, tv_nsec: 2 }",
    );
    expect(CloneInstant.clone(early)).toBe(early);
    expect(CopyInstant.clone(early)).toBe(early);
    expect(PartialEqInstant.eq(early, new Instant(1_000_000_002n))).toBe(true);
    expect(PartialOrdInstant.partialCmp(early, late)).toBe("Less");
    expect(OrdInstant.cmp(late, early)).toBe("Greater");
    expect(AddInstant.add(early, SECONDDuration)).toEqual(new Instant(2_000_000_002n));
    expect(SubInstant.sub(late, early)).toEqual(new Duration(1n, 1));
    const hasher = new DefaultHasher();
    expect(HashInstant.hash(early, hasher)).toBeUndefined();
  });
});

describe("SystemTime", () => {
  it("implements epoch-relative results, elapsed, and point arithmetic", () => {
    const epoch = UNIX_EPOCHSystemTime;
    const later = addSystemTime(epoch, new Duration(2n, 3));
    expect(durationSinceSystemTime(later, epoch)).toEqual({
      ok: true,
      value: new Duration(2n, 3),
    });
    const backwards = durationSinceSystemTime(epoch, later);
    expect(backwards.ok).toBe(false);
    if (!backwards.ok) {
      expect(durationSystemTimeError(backwards.error)).toEqual(new Duration(2n, 3));
      expect(render(backwards.error, DisplaySystemTimeError)).toBe(
        "second time provided was later than self",
      );
      expect(render(backwards.error, DebugSystemTimeError)).toBe("SystemTimeError(2.000000003s)");
      expect(CloneSystemTimeError.clone(backwards.error)).toEqual(backwards.error);
    }
    expect(checkedAddSystemTime(epoch, SECONDDuration)).toEqual(new SystemTime(1_000_000_000n));
    expect(checkedSubSystemTime(epoch, SECONDDuration)).toEqual(new SystemTime(-1_000_000_000n));
    expect(subSystemTime(later, SECONDDuration)).toEqual(new SystemTime(1_000_000_003n));
    const maximum = new SystemTime(
      ((1n << 63n) - 1n) * 1_000_000_000n + 999_999_999n,
    );
    const minimum = new SystemTime(-(1n << 63n) * 1_000_000_000n);
    expect(checkedAddSystemTime(maximum, NANOSECONDDuration)).toBeNull();
    expect(checkedSubSystemTime(minimum, NANOSECONDDuration)).toBeNull();
    expect(() => addSystemTime(maximum, NANOSECONDDuration)).toThrow(
      "overflow when adding duration to `SystemTime`",
    );
    expect(() => subSystemTime(minimum, NANOSECONDDuration)).toThrow(
      "overflow when subtracting duration from `SystemTime`",
    );
    expect(nowSystemTime().unixNanos > 0n).toBe(true);
    expect(elapsedSystemTime(UNIX_EPOCHSystemTime).ok).toBe(true);
  });

  it("provides platform-shaped Debug and all derived records", () => {
    const beforeEpoch = new SystemTime(-1n);
    const epoch = UNIX_EPOCHSystemTime;
    expect(render(beforeEpoch, DebugSystemTime)).toBe(
      "SystemTime { tv_sec: -1, tv_nsec: 999999999 }",
    );
    expect(CloneSystemTime.clone(epoch)).toBe(epoch);
    expect(CopySystemTime.clone(epoch)).toBe(epoch);
    expect(PartialEqSystemTime.eq(epoch, new SystemTime(0n))).toBe(true);
    expect(PartialOrdSystemTime.partialCmp(beforeEpoch, epoch)).toBe("Less");
    expect(OrdSystemTime.cmp(epoch, beforeEpoch)).toBe("Greater");
    expect(AddSystemTime.add(epoch, SECONDDuration)).toEqual(new SystemTime(1_000_000_000n));
    expect(SubSystemTime.sub(epoch, SECONDDuration)).toEqual(new SystemTime(-1_000_000_000n));
    const hasher = new DefaultHasher();
    expect(HashSystemTime.hash(epoch, hasher)).toBeUndefined();
  });
});
