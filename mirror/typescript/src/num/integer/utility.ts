import { LITERAL, panic } from "../../lang/panic.ts";
import type { Location } from "../../lang/location.ts";
import { stdAt } from "../../lang/std-site.ts";
import { ORD_CLAMP_DEFAULT } from "../../lang/std-locations.ts";
import { nextPowerOfTwoAt } from "./sites.ts";
import { TryFromIntError } from "./errors.ts";
import type { Integer } from "./spec.ts";
import { bigintValue, bounded, bytesOf, checked, fromBytes, inRange, panicking, represented, unsignedRepresented, wrapped } from "./representation.ts";
import { exponential, ord } from "./representation-traits.ts";
import { parse } from "./parse.ts";
import type { IntegerState } from "./state.ts";
import type { Result } from "../../result/result.ts";
import type { ParseIntError } from "./errors.ts";
import type { CastSourceKind, IntKindName } from "./types.ts";
import type { Clone, Default, FromStr, LowerExp, PartialOrd, UpperExp } from "../../lang/traits.ts";
import { type FmtResult, Formatter, padFormatted, padIntegral, precision as precisionFormatter, signPlus } from "../../fmt/fmt.ts";

export function min<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return bigintValue(spec, left) <= bigintValue(spec, right) ? left : right;
}

export function max<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return bigintValue(spec, left) >= bigintValue(spec, right) ? left : right;
}

/** `Ord::clamp`'s default, which an integer keeps: its bounds are asserted in the library. */
export function clamp<T extends Integer>(spec: IntegerState<T>, value: T, minimum: T, maximum: T): T {
  if (bigintValue(spec, minimum) > bigintValue(spec, maximum)) {
    panic("assertion failed: min <= max", LITERAL, "report", stdAt(ORD_CLAMP_DEFAULT));
  }
  return bigintValue(spec, value) < bigintValue(spec, minimum)
    ? minimum
    : bigintValue(spec, value) > bigintValue(spec, maximum)
    ? maximum
    : value;
}

export function absDiff<T extends Integer>(spec: IntegerState<T>, left: T, right: T): T {
  return unsignedRepresented(spec,
    bigintValue(spec, left) >= bigintValue(spec, right)
      ? bigintValue(spec, left) - bigintValue(spec, right)
      : bigintValue(spec, right) - bigintValue(spec, left),
  );
}

export function isPowerOfTwo<T extends Integer>(spec: IntegerState<T>, value: T): boolean {
  const raw = bigintValue(spec, value);
  return raw > 0n && (raw & (raw - 1n)) === 0n;
}

/** Whether `divisor` divides `value`: zero divides only zero, where `%` would panic. */
export function isMultipleOf<T extends Integer>(spec: IntegerState<T>, value: T, divisor: T): boolean {
  const raw = bigintValue(spec, value);
  const by = bigintValue(spec, divisor);
  return by === 0n ? raw === 0n : raw % by === 0n;
}

export function nextPowerOfTwo<T extends Integer>(spec: IntegerState<T>, value: T): T {
  const raw = bigintValue(spec, value);
  if (raw <= 1n) return represented(spec, 1n);
  return panicking(spec, 1n << BigInt((raw - 1n).toString(2).length), "add", nextPowerOfTwoAt(spec.kind));
}

export function checkedNextPowerOfTwo<T extends Integer>(spec: IntegerState<T>, value: T): T | null {
  const raw = bigintValue(spec, value);
  if (raw <= 1n) return represented(spec, 1n);
  return checked(spec, 1n << BigInt((raw - 1n).toString(2).length));
}

export function wrappingNextPowerOfTwo<T extends Integer>(spec: IntegerState<T>, value: T): T {
  const raw = bigintValue(spec, value);
  if (raw <= 1n) return represented(spec, 1n);
  return wrapped(spec, 1n << BigInt((raw - 1n).toString(2).length));
}

export function isqrt<T extends Integer>(spec: IntegerState<T>, value: T, at?: Location): T {
  const raw = bigintValue(spec, value);
  if (raw < 0n) panic("argument of integer square root cannot be negative", LITERAL, "report", at);
  if (raw < 2n) return represented(spec, raw);
  let result = 1n << BigInt(Math.ceil(raw.toString(2).length / 2));
  let next = (result + raw / result) >> 1n;
  while (next < result) {
    result = next;
    next = (result + raw / result) >> 1n;
  }
  return represented(spec, result);
}

export function checkedIsqrt<T extends Integer>(spec: IntegerState<T>, value: T): T | null {
  const raw = bigintValue(spec, value);
  if (raw < 0n) return null;
  if (raw < 2n) return represented(spec, raw);
  let result = 1n << BigInt(Math.ceil(raw.toString(2).length / 2));
  let next = (result + raw / result) >> 1n;
  while (next < result) {
    result = next;
    next = (result + raw / result) >> 1n;
  }
  return represented(spec, result);
}

export function ilog<T extends Integer>(spec: IntegerState<T>, value: T, base: T, at?: Location): number {
  let raw = bigintValue(spec, value);
  const radix = bigintValue(spec, base);
  if (raw <= 0n) panic("argument of integer logarithm must be positive", LITERAL, "report", at);
  if (radix <= 1n) panic("base of integer logarithm must be at least 2", LITERAL, "report", at);
  let result = 0;
  while (raw >= radix) {
    raw /= radix;
    result += 1;
  }
  return result;
}

export function ilog2<T extends Integer>(spec: IntegerState<T>, value: T, at?: Location): number {
  const raw = bigintValue(spec, value);
  if (raw <= 0n) panic("argument of integer logarithm must be positive", LITERAL, "report", at);
  return raw.toString(2).length - 1;
}

export function ilog10<T extends Integer>(spec: IntegerState<T>, value: T, at?: Location): number {
  const raw = bigintValue(spec, value);
  if (raw <= 0n) panic("argument of integer logarithm must be positive", LITERAL, "report", at);
  return raw.toString().length - 1;
}

export function checkedIlog<T extends Integer>(spec: IntegerState<T>, value: T, base: T, at?: Location): number | null {
  let raw = bigintValue(spec, value);
  const radix = bigintValue(spec, base);
  if (radix <= 1n) panic("base of integer logarithm must be at least 2", LITERAL, "report", at);
  if (raw <= 0n) return null;
  let result = 0;
  while (raw >= radix) {
    raw /= radix;
    result += 1;
  }
  return result;
}

export function checkedIlog2<T extends Integer>(spec: IntegerState<T>, value: T): number | null {
  const raw = bigintValue(spec, value);
  return raw <= 0n ? null : raw.toString(2).length - 1;
}

export function checkedIlog10<T extends Integer>(spec: IntegerState<T>, value: T): number | null {
  const raw = bigintValue(spec, value);
  return raw <= 0n ? null : raw.toString().length - 1;
}

export function unsignedAbs<T extends Integer>(spec: IntegerState<T>, value: T): T {
  const raw = bigintValue(spec, value);
  return unsignedRepresented(spec, raw < 0n ? -raw : raw);
}

export function toString<T extends Integer>(spec: IntegerState<T>, value: T): string {
  return bigintValue(spec, value).toString();
}

export function fromStr<T extends Integer>(spec: IntegerState<T>, value: string): Result<T, ParseIntError> {
  return parse(spec, value, 10);
}

export function fromStrRecord<T extends Integer>(spec: IntegerState<T>): FromStr<T, ParseIntError> {
  return { fromStr: (value) => fromStr(spec, value) };
}

export function toLeBytes<T extends Integer>(spec: IntegerState<T>, value: T): number[] {
  return bytesOf(spec, value, true);
}

export function toBeBytes<T extends Integer>(spec: IntegerState<T>, value: T): number[] {
  return bytesOf(spec, value, false);
}

export function toNeBytes<T extends Integer>(spec: IntegerState<T>, value: T): number[] {
  return bytesOf(spec, value, true);
}

export function fromLeBytes<T extends Integer>(spec: IntegerState<T>, bytes: number[]): T {
  return fromBytes(spec, bytes, true);
}

export function fromBeBytes<T extends Integer>(spec: IntegerState<T>, bytes: number[]): T {
  return fromBytes(spec, bytes, false);
}

export function fromNeBytes<T extends Integer>(spec: IntegerState<T>, bytes: number[]): T {
  return fromBytes(spec, bytes, true);
}

/** The bits of a type of 64 or more, whose maximum a number may stand in for; 0 for another. */
function standInBits(kind: IntKindName): number {
  switch (kind) {
    case "i64":
    case "u64":
    case "isize":
    case "usize":
      return 64;
    case "i128":
    case "u128":
      return 128;
    case "i8":
    case "i16":
    case "i32":
    case "u8":
    case "u16":
    case "u32":
      return 0;
  }
}

/**
 * `value`, of the integer type `kind`, as a bigint: a number held for a type of 64 bits or more
 * at the power of two that stands in for its maximum is that maximum.
 */
function sourceValue(value: Integer | string | boolean, kind: IntKindName): bigint {
  const bits = standInBits(kind);
  if (bits !== 0 && typeof value === "number") {
    const width = kind.startsWith("i") ? bits - 1 : bits;
    if (value === 2 ** width) return (1n << BigInt(width)) - 1n;
  }
  return BigInt(value);
}

export function cast<T extends Integer>(spec: IntegerState<T>, value: Integer | string | boolean, fromKind: CastSourceKind): T {
  let raw: bigint;
  if (fromKind === "bool") raw = value ? 1n : 0n;
  else if (fromKind === "char") {
    raw = BigInt(typeof value === "string" ? value.codePointAt(0) ?? 0 : 0);
  } else if (fromKind === "f32" || fromKind === "f64") {
    const numeric = typeof value === "number" ? value : Number(value);
    raw = Number.isNaN(numeric)
      ? 0n
      : numeric === Infinity
      ? spec.maximum
      : numeric === -Infinity
      ? spec.minimum
      : BigInt(Math.trunc(numeric));
    return bounded(spec, raw);
  } else raw = sourceValue(value, fromKind);
  return wrapped(spec, raw);
}

export function tryCast<T extends Integer>(spec: IntegerState<T>, value: Integer | string | boolean, fromKind: CastSourceKind): Result<T, TryFromIntError> {
  let raw: bigint;
  if (fromKind === "bool") raw = value ? 1n : 0n;
  else if (fromKind === "char") {
    raw = BigInt(typeof value === "string" ? value.codePointAt(0) ?? 0 : 0);
  } else if (fromKind === "f32" || fromKind === "f64") {
    return { ok: false, error: new TryFromIntError(Number(value) < 0 ? "NegOverflow" : "PosOverflow") };
  } else raw = sourceValue(value, fromKind);
  if (inRange(spec, raw)) return { ok: true, value: represented(spec, raw) };
  return { ok: false, error: new TryFromIntError(raw < spec.minimum ? "NegOverflow" : "PosOverflow") };
}

export function partialOrdRecord<T extends Integer>(spec: IntegerState<T>): PartialOrd<T> {
  return { partialCmp: ord(spec).cmp };
}

export function cloneRecord<T extends Integer>(): Clone<T> {
  return { clone: (value) => value };
}

export function defaultRecord<T extends Integer>(spec: IntegerState<T>): Default<T> {
  return { default: () => represented(spec, 0n) };
}

/**
 * An integer in exponent notation, as Rust's `exp_u64` writes it: through `pad_integral` where
 * the precision asks for no zeros past its digits, and in parts, the zeros a run of their own,
 * where it does.
 */
function writtenExponential<T extends Integer>(spec: IntegerState<T>, value: T, formatter: Formatter, upper: boolean): FmtResult {
  const { nonNegative, coefficient, zeros, exponent } = exponential(spec, value, upper, precisionFormatter(formatter));
  if (zeros === 0) return padIntegral(formatter, nonNegative, "", coefficient + exponent);
  const sign = nonNegative ? (signPlus(formatter) ? "+" : "") : "-";
  return padFormatted(formatter, { sign, parts: [coefficient, { zeros }, exponent] });
}

export function lowerExpRecord<T extends Integer>(spec: IntegerState<T>): LowerExp<T> {
  return { fmt: (value, formatter) => writtenExponential(spec, value, formatter, false) };
}

export function upperExpRecord<T extends Integer>(spec: IntegerState<T>): UpperExp<T> {
  return { fmt: (value, formatter) => writtenExponential(spec, value, formatter, true) };
}
