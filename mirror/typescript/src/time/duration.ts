import {
	type Formatter,
	OK_UNIT,
	align as alignFormatter,
	fillFormatter,
	pad,
	precision as precisionFormatter,
	signPlus as signPlusFormatter,
	widthFormatter,
	writeStrFormatter,
} from "../fmt/fmt.ts";
import {
	debugStruct,
	fieldDebugStruct,
	finishDebugStruct,
} from "../fmt/builders.ts";
import { FORMATTED, LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	DURATION_ADD,
	DURATION_FROM_SECS_F32,
	DURATION_FROM_SECS_F64,
	DURATION_MUL,
	DURATION_MUL_SCALAR,
	DURATION_NEW,
	DURATION_SUB,
} from "../lang/std-locations.ts";
import { fromBigIntF32 } from "../num/float/general.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/result.ts";
import type {
  Clone,
  Debug,
  Default,
  Display,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
} from "../lang/traits.ts";
import type { Ordering } from "../cmp/cmp.ts";
import { writeI64 as writeI64Hasher, writeU32 as writeU32Hasher, writeU64 as writeU64Hasher } from "../hash/hash.ts";

export const NANOS_PER_SECOND = 1_000_000_000n;
export const NANOS_PER_MILLI = 1_000_000n;
export const U64_MAX = (1n << 64n) - 1n;
const MAX_DURATION_NANOS = U64_MAX * NANOS_PER_SECOND + 999_999_999n;
export const I64_MIN_NANOS = -(1n << 63n) * NANOS_PER_SECOND;
export const I64_MAX_NANOS = ((1n << 63n) - 1n) * NANOS_PER_SECOND + 999_999_999n;

function compareBigint(left: bigint, right: bigint): Ordering {
  return left < right ? "Less" : left > right ? "Greater" : "Equal";
}

function roundRatioToEven(numerator: bigint, denominator: bigint): bigint {
  const quotient = numerator / denominator;
  const remainder = numerator % denominator;
  const doubled = remainder * 2n;
  return doubled > denominator || doubled === denominator && (quotient & 1n) === 1n
    ? quotient + 1n
    : quotient;
}

function floatBits(value: number, single: boolean): bigint {
  const buffer = new ArrayBuffer(single ? 4 : 8);
  const view = new DataView(buffer);
  if (single) {
    view.setFloat32(0, value, false);
    return BigInt(view.getUint32(0, false));
  }
  view.setFloat64(0, value, false);
  return view.getBigUint64(0, false);
}

function floatSecondsNanos(value: number, single: boolean): bigint | TryFromFloatSecsError {
  if (value < 0) return new TryFromFloatSecsError("Negative");
  const bits = floatBits(value, single);
  const mantissaBits = single ? 23n : 52n;
  const exponentBits = single ? 8n : 11n;
  const exponentMask = (1n << exponentBits) - 1n;
  const exponentField = (bits >> mantissaBits) & exponentMask;
  if (exponentField === exponentMask) return new TryFromFloatSecsError("OverflowOrNan");
  const mantissaMask = (1n << mantissaBits) - 1n;
  const fraction = bits & mantissaMask;
  if (exponentField === 0n && fraction === 0n) return 0n;
  const bias = (1n << (exponentBits - 1n)) - 1n;
  const mantissa = exponentField === 0n ? fraction : fraction | (1n << mantissaBits);
  const exponent = (exponentField === 0n ? 1n - bias : exponentField - bias) - mantissaBits;
  let numerator = mantissa * NANOS_PER_SECOND;
  let denominator = 1n;
  if (exponent >= 0n) numerator <<= exponent;
  else denominator <<= -exponent;
  const nanos = roundRatioToEven(numerator, denominator);
  return nanos > MAX_DURATION_NANOS
    ? new TryFromFloatSecsError("OverflowOrNan")
    : nanos;
}

type FloatSecsErrorKind = "Negative" | "OverflowOrNan";

export class TryFromFloatSecsError extends Error {

  readonly kind: FloatSecsErrorKind;

  constructor(kind: FloatSecsErrorKind) {
    super(kind === "Negative"
      ? "cannot convert float seconds to Duration: value is negative"
      : "cannot convert float seconds to Duration: value is either too big or NaN");
    this.name = "TryFromFloatSecsError";
    this.kind = kind;
    Object.freeze(this);
  }
}

export const DisplayTryFromFloatSecsError: Display<TryFromFloatSecsError> = {
  fmt: (value, formatter) => pad(formatter, value.message),
};

/** The kind's name, as its derived `Debug` writes a fieldless variant. */
const DebugFloatSecsErrorKind: Debug<FloatSecsErrorKind> = {
  fmt: (kind, formatter) => writeStrFormatter(formatter, kind),
};

/** As its derive writes it: a struct of the kind. */
export const DebugTryFromFloatSecsError: Debug<TryFromFloatSecsError> = {
  fmt: (value, formatter) =>
    finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "TryFromFloatSecsError"), "kind", value.kind, DebugFloatSecsErrorKind)),
};

export const CloneTryFromFloatSecsError: Clone<TryFromFloatSecsError> = {
  clone: (value) => new TryFromFloatSecsError(value.kind),
};

export const PartialEqTryFromFloatSecsError: PartialEq<TryFromFloatSecsError> = {
  eq: (left, right) => left.kind === right.kind,
};

export const EqTryFromFloatSecsError = Object.freeze({});

function paddedDuration(
  formatter: Formatter,
  integer: bigint,
  fraction: bigint,
  fractionDigits: number,
  unit: string,
): string {
  const precision = precisionFormatter(formatter);
  let renderedInteger = integer;
  let renderedFraction = "";
  if (precision === null) {
    renderedFraction = fraction === 0n
      ? ""
      : fraction.toString().padStart(fractionDigits, "0").replace(/0+$/, "");
  } else {
    const available = Math.min(precision, 9);
    const scale = 10n ** BigInt(fractionDigits);
    const targetScale = 10n ** BigInt(available);
    let combined = renderedInteger * targetScale +
      roundRatioToEven(fraction * targetScale, scale);
    renderedInteger = combined / targetScale;
    combined %= targetScale;
    renderedFraction = available === 0
      ? ""
      : combined.toString().padStart(available, "0");
    if (precision > 9) renderedFraction += "0".repeat(precision - 9);
  }
  const sign = signPlusFormatter(formatter) ? "+" : "";
  const decimal = renderedFraction.length === 0 ? "" : `.${renderedFraction}`;
  const value = `${sign}${renderedInteger}${decimal}${unit}`;
  const missing = Math.max(0, (widthFormatter(formatter) ?? 0) - [...value].length);
  if (missing === 0) return value;
  const fill = fillFormatter(formatter).repeat(missing);
  const alignment = alignFormatter(formatter) ?? "Left";
  if (alignment === "Right") return fill + value;
  if (alignment === "Center") {
    const left = Math.floor(missing / 2);
    return fillFormatter(formatter).repeat(left) + value + fillFormatter(formatter).repeat(missing - left);
  }
  return value + fill;
}

export class Duration {

  readonly secs: bigint;
  readonly nanos: number;

  constructor(secs: bigint, nanos: number) {
    this.secs = secs;
    this.nanos = nanos;
    Object.freeze(this);
  }
}

export const ZERO = new Duration(0n, 0);

export const MAX = new Duration(U64_MAX, 999_999_999);

export const SECOND = new Duration(1n, 0);

export const MILLISECOND = new Duration(0n, 1_000_000);

export const MICROSECOND = new Duration(0n, 1_000);

export const NANOSECOND = new Duration(0n, 1);

export const DebugDuration: Debug<Duration> = {
  fmt: (value, formatter) => {
    let integer: bigint;
    let fraction: bigint;
    let fractionDigits: number;
    let unit: string;
    if (value.secs > 0n) {
      integer = value.secs;
      fraction = BigInt(value.nanos);
      fractionDigits = 9;
      unit = "s";
    } else if (value.nanos >= 1_000_000) {
      integer = BigInt(Math.floor(value.nanos / 1_000_000));
      fraction = BigInt(value.nanos % 1_000_000);
      fractionDigits = 6;
      unit = "ms";
    } else if (value.nanos >= 1_000) {
      integer = BigInt(Math.floor(value.nanos / 1_000));
      fraction = BigInt(value.nanos % 1_000);
      fractionDigits = 3;
      unit = "µs";
    } else {
      integer = BigInt(value.nanos);
      fraction = 0n;
      fractionDigits = 0;
      unit = "ns";
    }
    writeStrFormatter(formatter, paddedDuration(
      formatter,
      integer,
      fraction,
      fractionDigits,
      unit,
    ));
    return OK_UNIT;
  },
};

export const CloneDuration: Clone<Duration> = { clone: (value) => value };

export const Copy = CloneDuration;

export const PartialEqDuration: PartialEq<Duration> = {
  eq: (left, right) => left.secs === right.secs && left.nanos === right.nanos,
};

export const Eq = Object.freeze({});

export const OrdDuration: Ord<Duration> = {
  cmp: (left, right) => left.secs === right.secs
    ? compareBigint(BigInt(left.nanos), BigInt(right.nanos))
    : compareBigint(left.secs, right.secs),
};

export const PartialOrdDuration: PartialOrd<Duration> = {
  partialCmp: OrdDuration.cmp,
};

export const HashDuration: Hash<Duration> = {
  hash: (value, state) => {
    writeU64Hasher(state, value.secs);
    writeU32Hasher(state, value.nanos);
    return undefined;
  },
};

export const DefaultDuration: Default<Duration> = { default: () => ZERO };

export const Add = { add: add };

export const Sub = { sub: sub };

export const Mul = { mul: mul };

/** `Mul<Duration> for u32`, the scalar first. */
export const ScalarMul = { mul: (scalar: number, value: Duration): Duration => mulDuration(scalar, value) };

export const Div = { div: div };

export function newDuration(secs: bigint, nanos: number): Duration {
  const carry = BigInt(Math.floor(nanos / 1_000_000_000));
  if (secs > U64_MAX - carry) return panic("adding carry-over seconds from nanoseconds should not exceed u64::MAX", LITERAL, "report", stdAt(DURATION_NEW));
  return new Duration(secs + carry, nanos % 1_000_000_000);
}

export function fromSecs(secs: bigint): Duration { return new Duration(secs, 0); }

export function fromMillis(millis: bigint): Duration {
  return new Duration(millis / 1_000n, Number(millis % 1_000n) * 1_000_000);
}

export function fromMicros(micros: bigint): Duration {
  return new Duration(micros / 1_000_000n, Number(micros % 1_000_000n) * 1_000);
}

export function fromNanos(nanos: bigint): Duration {
  return new Duration(nanos / NANOS_PER_SECOND, Number(nanos % NANOS_PER_SECOND));
}

export function tryFromSecsF64(secs: number): Result<Duration, TryFromFloatSecsError> {
  return tryFromFloat(secs, false);
}

export function tryFromSecsF32(secs: number): Result<Duration, TryFromFloatSecsError> {
  return tryFromFloat(secs, true);
}

export function tryFromFloat(secs: number, single: boolean): Result<Duration, TryFromFloatSecsError> {
  const nanos = floatSecondsNanos(secs, single);
  return nanos instanceof TryFromFloatSecsError
    ? err(nanos)
    : ok(fromTotalNanos(nanos));
}

export function fromSecsF64(secs: number): Duration {
  const result = tryFromSecsF64(secs);
  return result.ok ? result.value : panic(result.error.message, FORMATTED, "report", stdAt(DURATION_FROM_SECS_F64));
}

export function fromSecsF32(secs: number): Duration {
  const result = tryFromSecsF32(secs);
  return result.ok ? result.value : panic(result.error.message, FORMATTED, "report", stdAt(DURATION_FROM_SECS_F32));
}

export function isZero(value: Duration): boolean { return value.secs === 0n && value.nanos === 0; }

export function asSecs(value: Duration): bigint { return value.secs; }

export function subsecMillis(value: Duration): number { return Math.floor(value.nanos / 1_000_000); }

export function subsecMicros(value: Duration): number { return Math.floor(value.nanos / 1_000); }

export function subsecNanos(value: Duration): number { return value.nanos; }

export function asMillis(value: Duration): bigint {
  return value.secs * 1_000n + BigInt(subsecMillis(value));
}

export function asMicros(value: Duration): bigint {
  return value.secs * 1_000_000n + BigInt(subsecMicros(value));
}

export function asNanos(value: Duration): bigint { return totalNanos(value); }

export function asSecsF64(value: Duration): number {
  return Number(value.secs) + value.nanos / 1_000_000_000;
}

/** In `f32`, each step rounded once as Rust's is: the seconds, then the nanoseconds over a second. */
export function asSecsF32(value: Duration): number {
  return Math.fround(
    fromBigIntF32(value.secs) + Math.fround(Math.fround(value.nanos) / Math.fround(1_000_000_000)),
  );
}

export function checkedAdd(left: Duration, right: Duration): Duration | null {
  const total = totalNanos(left) + totalNanos(right);
  return total > MAX_DURATION_NANOS ? null : fromTotalNanos(total);
}

export function checkedSub(left: Duration, right: Duration): Duration | null {
  const total = totalNanos(left) - totalNanos(right);
  return total < 0n ? null : fromTotalNanos(total);
}

export function checkedMul(value: Duration, scalar: number): Duration | null {
  const total = totalNanos(value) * BigInt(scalar);
  return total > MAX_DURATION_NANOS ? null : fromTotalNanos(total);
}

export function checkedDiv(value: Duration, scalar: number): Duration | null {
  return scalar === 0
    ? null
    : fromTotalNanos(totalNanos(value) / BigInt(scalar));
}

export function saturatingAdd(left: Duration, right: Duration): Duration {
  return checkedAdd(left, right) ?? MAX;
}

export function saturatingSub(left: Duration, right: Duration): Duration {
  return checkedSub(left, right) ?? ZERO;
}

export function saturatingMul(value: Duration, scalar: number): Duration {
  return checkedMul(value, scalar) ?? MAX;
}

export function absDiff(left: Duration, right: Duration): Duration {
  return OrdDuration.cmp(left, right) === "Less"
    ? sub(right, left)
    : sub(left, right);
}

export function add(left: Duration, right: Duration): Duration {
  return checkedAdd(left, right) ?? panic("adding durations should not exceed u64::MAX", LITERAL, "report", stdAt(DURATION_ADD));
}

export function sub(left: Duration, right: Duration): Duration {
  return checkedSub(left, right) ?? panic("subtracting durations should not be negative", LITERAL, "report", stdAt(DURATION_SUB));
}

export function mul(value: Duration, scalar: number): Duration {
  return checkedMul(value, scalar) ??
    panic("multiplying duration by scalar should not exceed u64::MAX", LITERAL, "report", stdAt(DURATION_MUL));
}

/** `u32 * Duration`, which multiplies the other way round inside the library. */
export function mulDuration(scalar: number, value: Duration): Duration {
  return checkedMul(value, scalar) ??
    panic("multiplying duration by scalar should not exceed u64::MAX", LITERAL, "report", stdAt(DURATION_MUL_SCALAR));
}

export function div(value: Duration, scalar: number, at?: Location): Duration {
  return checkedDiv(value, scalar) ??
    panic("divisor should not be zero", LITERAL, "report", at);
}

export function mulF64(value: Duration, scalar: number): Duration {
  return fromSecsF64(scalar * asSecsF64(value));
}

export function divF64(value: Duration, scalar: number): Duration {
  return fromSecsF64(asSecsF64(value) / scalar);
}

export function divDurationF64(left: Duration, right: Duration): number {
  const leftNanos = Number(left.secs) * 1_000_000_000 + left.nanos;
  const rightNanos = Number(right.secs) * 1_000_000_000 + right.nanos;
  return leftNanos / rightNanos;
}

export function totalNanos(value: Duration): bigint {
  return value.secs * NANOS_PER_SECOND + BigInt(value.nanos);
}

export function fromTotalNanos(nanos: bigint): Duration {
  return new Duration(nanos / NANOS_PER_SECOND, Number(nanos % NANOS_PER_SECOND));
}

export interface TimeRecords<T> {
  Clone: Clone<T>;
  PartialEq: PartialEq<T>;
  Eq: Readonly<Record<string, never>>;
  Ord: Ord<T>;
  PartialOrd: PartialOrd<T>;
  Hash: Hash<T>;
}

export function timeRecords<T>(nanos: (value: T) => bigint): TimeRecords<T> {
  const ord: Ord<T> = { cmp: (left, right) => compareBigint(nanos(left), nanos(right)) };
  return {
    Clone: { clone: (value) => value },
    PartialEq: { eq: (left, right) => nanos(left) === nanos(right) },
    Eq: Object.freeze({}),
    Ord: ord,
    PartialOrd: { partialCmp: ord.cmp },
    Hash: {
      hash: (value, state) => {
        const instantNanos = nanos(value);
        let seconds = instantNanos / NANOS_PER_SECOND;
        let subsecond = instantNanos % NANOS_PER_SECOND;
        if (subsecond < 0n) {
          seconds -= 1n;
          subsecond += NANOS_PER_SECOND;
        }
        writeI64Hasher(state, seconds);
        writeU32Hasher(state, Number(subsecond));
        return undefined;
      },
    },
  };
}
