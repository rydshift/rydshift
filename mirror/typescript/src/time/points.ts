import type { Clone, Debug, Display } from "../lang/traits.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/result.ts";
import {
	Duration,
	I64_MAX_NANOS,
	I64_MIN_NANOS,
	NANOS_PER_MILLI,
	NANOS_PER_SECOND,
	type TimeRecords,
	timeRecords,
	DebugDuration,
	ZERO as ZERODuration,
	asNanos as asNanosDuration,
	fromNanos as fromNanosDuration,
} from "./duration.ts";
import {
	type FmtResult,
	type Formatter,
	writeStrFormatter,
} from "../fmt/fmt.ts";
import {
	debugStruct,
	fieldDebugStruct,
	finishDebugStruct,
} from "../fmt/builders.ts";
import { Debug as DebugI64 } from "../num/integer/namespaces/i64.ts";
import { Debug as DebugU32 } from "../num/integer/namespaces/u32.ts";

/** A monotonic instant with the resolution supplied by `performance.now()`. */
export class Instant {

  readonly ticks: bigint;

  constructor(ticks: bigint) {
    this.ticks = ticks;
    Object.freeze(this);
  }
}

export const recordsInstant: TimeRecords<Instant> = timeRecords((value: Instant) => value.ticks);

export const CloneInstant = recordsInstant.Clone;

export const CopyInstant = CloneInstant;

export const PartialEqInstant = recordsInstant.PartialEq;

export const EqInstant = recordsInstant.Eq;

export const OrdInstant = recordsInstant.Ord;

export const PartialOrdInstant = recordsInstant.PartialOrd;

export const HashInstant = recordsInstant.Hash;

export const DebugInstant: Debug<Instant> = {
  fmt: (value, formatter) => debugTimespec(formatter, "Instant", value.ticks),
};

export const AddInstant = { add: addInstant };

export const SubInstant = { sub: subInstant };

export function nowInstant(): Instant {
  return new Instant(BigInt(Math.round(performance.now() * 1_000_000)));
}

export function elapsedInstant(value: Instant): Duration { return durationSinceInstant(nowInstant(), value); }

export function checkedDurationSince(value: Instant, earlier: Instant): Duration | null {
  return value.ticks < earlier.ticks
    ? null
    : fromNanosDuration(value.ticks - earlier.ticks);
}

export function durationSinceInstant(value: Instant, earlier: Instant): Duration {
  return checkedDurationSince(value, earlier) ?? ZERODuration;
}

export function saturatingDurationSince(value: Instant, earlier: Instant): Duration {
  return durationSinceInstant(value, earlier);
}

export function checkedAddInstant(value: Instant, duration: Duration): Instant | null {
  const ticks = value.ticks + asNanosDuration(duration);
  return ticks > I64_MAX_NANOS ? null : new Instant(ticks);
}

export function checkedSubInstant(value: Instant, duration: Duration): Instant | null {
  const ticks = value.ticks - asNanosDuration(duration);
  return ticks < I64_MIN_NANOS ? null : new Instant(ticks);
}

export function addInstant(value: Instant, duration: Duration, at?: Location): Instant {
  return checkedAddInstant(value, duration) ??
    panic("overflow when adding duration to instant", LITERAL, "report", at);
}

export function subDuration(value: Instant, duration: Duration, at?: Location): Instant {
  return checkedSubInstant(value, duration) ??
    panic("overflow when subtracting duration from instant", LITERAL, "report", at);
}

export function subInstant(value: Instant, other: Duration, at?: Location): Instant;

export function subInstant(value: Instant, other: Instant, at?: Location): Duration;

export function subInstant(value: Instant, other: Duration | Instant, at?: Location): Instant | Duration {
  return other instanceof Duration
    ? subDuration(value, other, at)
    : durationSinceInstant(value, other);
}

export class SystemTimeError extends Error {

  readonly difference: Duration;

  constructor(difference: Duration) {
    super("second time provided was later than self");
    this.name = "SystemTimeError";
    this.difference = difference;
    Object.freeze(this);
  }
}

export const DisplaySystemTimeError: Display<SystemTimeError> = {
  fmt: (_value, formatter) => writeStrFormatter(formatter, "second time provided was later than self"),
};

export const DebugSystemTimeError: Debug<SystemTimeError> = {
  fmt: (value, formatter) => {
    writeStrFormatter(formatter, "SystemTimeError(");
    DebugDuration.fmt(value.difference, formatter);
    return writeStrFormatter(formatter, ")");
  },
};

export const CloneSystemTimeError: Clone<SystemTimeError> = {
  clone: (value) => new SystemTimeError(value.difference),
};

export function durationSystemTimeError(value: SystemTimeError): Duration { return value.difference; }

export class SystemTime {

  readonly unixNanos: bigint;

  constructor(unixNanos: bigint) {
    this.unixNanos = unixNanos;
    Object.freeze(this);
  }
}

export const recordsSystemTime: TimeRecords<SystemTime> = timeRecords((value: SystemTime) => value.unixNanos);

export const UNIX_EPOCH = new SystemTime(0n);

export const CloneSystemTime = recordsSystemTime.Clone;

export const CopySystemTime = CloneSystemTime;

export const PartialEqSystemTime = recordsSystemTime.PartialEq;

export const EqSystemTime = recordsSystemTime.Eq;

export const OrdSystemTime = recordsSystemTime.Ord;

export const PartialOrdSystemTime = recordsSystemTime.PartialOrd;

export const HashSystemTime = recordsSystemTime.Hash;

export const DebugSystemTime: Debug<SystemTime> = {
  fmt: (value, formatter) => debugTimespec(formatter, "SystemTime", value.unixNanos),
};

export const AddSystemTime = { add: addSystemTime };

export const SubSystemTime = { sub: subSystemTime };

export function nowSystemTime(): SystemTime { return new SystemTime(BigInt(Date.now()) * NANOS_PER_MILLI); }

export function durationSinceSystemTime(value: SystemTime, earlier: SystemTime): Result<Duration, SystemTimeError> {
  const difference = value.unixNanos - earlier.unixNanos;
  return difference >= 0n
    ? ok(fromNanosDuration(difference))
    : err(new SystemTimeError(fromNanosDuration(-difference)));
}

export function elapsedSystemTime(value: SystemTime): Result<Duration, SystemTimeError> {
  return durationSinceSystemTime(nowSystemTime(), value);
}

export function checkedAddSystemTime(value: SystemTime, duration: Duration): SystemTime | null {
  const nanos = value.unixNanos + asNanosDuration(duration);
  return nanos > I64_MAX_NANOS ? null : new SystemTime(nanos);
}

export function checkedSubSystemTime(value: SystemTime, duration: Duration): SystemTime | null {
  const nanos = value.unixNanos - asNanosDuration(duration);
  return nanos < I64_MIN_NANOS ? null : new SystemTime(nanos);
}

export function addSystemTime(value: SystemTime, duration: Duration, at?: Location): SystemTime {
  return checkedAddSystemTime(value, duration) ??
    panic("overflow when adding duration to `SystemTime`", LITERAL, "report", at);
}

export function subSystemTime(value: SystemTime, duration: Duration, at?: Location): SystemTime {
  return checkedSubSystemTime(value, duration) ??
    panic("overflow when subtracting duration from `SystemTime`", LITERAL, "report", at);
}

/** A struct of the seconds of `total` nanoseconds and the nanoseconds of the second, as the platform's `Instant` and `SystemTime` write theirs. */
function debugTimespec(formatter: Formatter, name: string, total: bigint): FmtResult {
  const [seconds, nanos] = parts(total);
  const fields = fieldDebugStruct(debugStruct(formatter, name), "tv_sec", seconds, DebugI64);
  return finishDebugStruct(fieldDebugStruct(fields, "tv_nsec", nanos, DebugU32));
}

export function parts(nanos: bigint): [bigint, number] {
  let seconds = nanos / NANOS_PER_SECOND;
  let subsecond = nanos % NANOS_PER_SECOND;
  if (subsecond < 0n) {
    seconds -= 1n;
    subsecond += NANOS_PER_SECOND;
  }
  return [seconds, Number(subsecond)];
}
