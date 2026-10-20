import { invalidArgument } from "../../lang/boundary.ts";
import type { Hasher } from "../../hash/hash.ts";
import { panic } from "../../lang/panic.ts";
import type { Clone, Debug, Default, Display, FromStr, LowerExp, LowerHex, PartialEq, PartialOrd, UpperHex, Binary } from "../../lang/traits.ts";
import type { Ordering } from "../../cmp/index.ts";
import type { Result } from "../../result/index.ts";
import { bitsOf, displayFloat, floatFromBits, scientificExact, scientificFromShortest, shortest, special } from "./format.ts";
import { bigintSide, roundToF32 } from "./narrow.ts";
import { type ParseFloatError, parseFloatValue } from "./parse.ts";
import { pad as padFormatter, padNumeric as padNumericFormatter, precision as precisionFormatter } from "../../fmt/fmt.ts";
import { writeU32 as writeU32Hasher, writeU64 as writeU64Hasher } from "../../hash/hash.ts";

export function rounded(single: boolean, value: number): number {
  return single ? Math.fround(value) : value;
}

export function roundTiesEven(single: boolean, value: number): number {
  if (!Number.isFinite(value) || value === 0) return value;
  const lower = Math.floor(value);
  const fraction = value - lower;
  if (fraction < 0.5) return rounded(single, lower);
  if (fraction > 0.5) return rounded(single, lower + 1);
  return rounded(single, lower % 2 === 0 ? lower : lower + 1);
}

export function partialOrdRecord(): PartialOrd<number> {
  return {
    partialCmp: (left, right) =>
      Number.isNaN(left) || Number.isNaN(right)
        ? null
        : left < right
        ? "Less"
        : left > right
        ? "Greater"
        : "Equal",
  };
}

export function displayRecord(single: boolean): Display<number> {
  return {
    fmt: (value, formatter) => displayFloat(value, single, formatter, false),
  };
}

export function debugRecord(single: boolean): Debug<number> {
  return {
    fmt: (value, formatter) => displayFloat(value, single, formatter, true),
  };
}

export function expRecord(single: boolean, upper: boolean): LowerExp<number> {
  return {
    fmt: (value, formatter) => {
      const precision = precisionFormatter(formatter);
      const rendered = Number.isFinite(value)
        ? precision === null
          ? scientificFromShortest(shortest(value, single), upper)
          : scientificExact(value, precision, upper)
        : special(value) ?? "NaN";
      padNumericFormatter(formatter, rendered);
    },
  };
}

export function hashRecord(single: boolean) {
  return {
    hash: (value: number, state: Hasher) =>
      single
        ? writeU32Hasher(state, Number(bitsOf(value, true)))
        : writeU64Hasher(state, bitsOf(value)),
    primitiveKey: true,
  };
}

export function expect(single: boolean, value: unknown): undefined {
  // An `f32` is a number that survives rounding to single precision.
  const valid = typeof value === "number" &&
    (!single || Number.isNaN(value) || Math.fround(value) === value);
  if (!valid) invalidArgument(single ? "f32" : "f64", value);
}

export function add(single: boolean, left: number, right: number): number {
  return rounded(single, left + right);
}

export function sub(single: boolean, left: number, right: number): number {
  return rounded(single, left - right);
}

export function mul(single: boolean, left: number, right: number): number {
  return rounded(single, left * right);
}

export function div(single: boolean, left: number, right: number): number {
  return rounded(single, left / right);
}

export function rem(single: boolean, left: number, right: number): number {
  return rounded(single, left % right);
}

export function neg(single: boolean, value: number): number {
  return rounded(single, -value);
}

export function abs(single: boolean, value: number): number {
  return rounded(single, Math.abs(value));
}

export function floor(single: boolean, value: number): number {
  return rounded(single, Math.floor(value));
}

export function ceil(single: boolean, value: number): number {
  return rounded(single, Math.ceil(value));
}

export function round(single: boolean, value: number): number {
  return rounded(single, value < 0 ? -Math.floor(-value + 0.5) : Math.floor(value + 0.5));
}

export function trunc(single: boolean, value: number): number {
  return rounded(single, Math.trunc(value));
}

export function fract(single: boolean, value: number): number {
  return rounded(single, value - Math.trunc(value));
}

export function recip(single: boolean, value: number): number {
  return rounded(single, 1 / value);
}

export function sqrt(single: boolean, value: number): number {
  return rounded(single, Math.sqrt(value));
}

export function min(single: boolean, left: number, right: number): number {
  return rounded(single,
    Number.isNaN(left)
      ? right
      : Number.isNaN(right)
      ? left
      : Math.min(left, right),
  );
}

export function max(single: boolean, left: number, right: number): number {
  return rounded(single,
    Number.isNaN(left)
      ? right
      : Number.isNaN(right)
      ? left
      : Math.max(left, right),
  );
}

export function minimum(single: boolean, left: number, right: number): number {
  return rounded(single, Math.min(left, right));
}

export function maximum(single: boolean, left: number, right: number): number {
  return rounded(single, Math.max(left, right));
}

export function clamp(single: boolean, value: number, minimum: number, maximum: number): number {
  if (Number.isNaN(minimum) || Number.isNaN(maximum) || minimum > maximum) {
    panic(
      `min > max, or either was NaN. min = ${minimum}, max = ${maximum}`,
    );
  }
  return rounded(single, Math.min(Math.max(value, minimum), maximum));
}

export function toDegrees(single: boolean, value: number): number {
  return rounded(single, value * 180 / Math.PI);
}

export function toRadians(single: boolean, value: number): number {
  return rounded(single, value * Math.PI / 180);
}

export function isInfinite(value: number): boolean {
  return value === Infinity || value === -Infinity;
}

export function isNormal(single: boolean, value: number): boolean {
  return Number.isFinite(value) &&
    Math.abs(value) >=
      (single ? 1.1754943508222875e-38 : 2.2250738585072014e-308);
}

export function isSubnormal(single: boolean, value: number): boolean {
  return value !== 0 && Number.isFinite(value) &&
    Math.abs(value) <
      (single ? 1.1754943508222875e-38 : 2.2250738585072014e-308);
}

export function isSignPositive(single: boolean, value: number): boolean {
  return !Object.is(value, -0) &&
    (value >= 0 ||
      Number.isNaN(value) &&
        (bitsOf(value, single) >> (single ? 31n : 63n)) === 0n);
}

export function isSignNegative(single: boolean, value: number): boolean {
  return Object.is(value, -0) || value < 0 ||
    Number.isNaN(value) &&
      (bitsOf(value, single) >> (single ? 31n : 63n)) === 1n;
}

export function signum(value: number): number {
  return Number.isNaN(value)
    ? Number.NaN
    : value < 0 || Object.is(value, -0)
    ? -1
    : 1;
}

export function copysign(single: boolean, value: number, sign: number): number {
  return rounded(single, (sign < 0 || Object.is(sign, -0) ? -1 : 1) * Math.abs(value));
}

/**
 * The least float greater than `value`, as Rust's `next_up` is: from either zero the least
 * positive subnormal, from the largest finite value infinity, and a NaN or positive infinity
 * as it is. `next_down` is the same toward negative infinity.
 */
export function nextUp(single: boolean, value: number): number {
  if (Number.isNaN(value) || value === Infinity) return value;
  if (value === 0) return floatFromBits(1n, single);
  const bits = bitsOf(value, single);
  return floatFromBits(value > 0 ? bits + 1n : bits - 1n, single);
}

export function nextDown(single: boolean, value: number): number {
  // A NaN is itself, its sign included.
  return Number.isNaN(value) ? value : -nextUp(single, -value);
}

export function totalCmp(single: boolean, left: number, right: number): Ordering {
  const width = single ? 32n : 64n;
  let leftBits = bitsOf(left, single);
  let rightBits = bitsOf(right, single);
  leftBits ^= (leftBits >> (width - 1n)) === 1n
    ? (1n << width) - 1n
    : 1n << (width - 1n);
  rightBits ^= (rightBits >> (width - 1n)) === 1n
    ? (1n << width) - 1n
    : 1n << (width - 1n);
  return leftBits < rightBits
    ? "Less"
    : leftBits > rightBits
    ? "Greater"
    : "Equal";
}

export function toBitsF32(value: number): number {
  return Number(bitsOf(value, true));
}

export function toBitsF64(value: number): bigint {
  return bitsOf(value);
}

export function fromBitsF32(bits: number): number {
  return floatFromBits(bits, true);
}

export function fromBitsF64(bits: bigint): number {
  return floatFromBits(bits, false);
}

export function fromStr(single: boolean, value: string): Result<number, ParseFloatError> {
  return parseFloatValue(value, single);
}

export function fromStrRecord(single: boolean): FromStr<number, ParseFloatError> {
  return { fromStr: (value) => fromStr(single, value) };
}

/** An integer of 64 bits or more cast to `f32`: rounded once, to the nearest `f32`. */
export function fromBigIntF32(value: bigint): number {
  const nearest = Number(value);
  return roundToF32(nearest, () => bigintSide(value, nearest));
}

/** An integer of 64 bits or more cast to `f64`, which `Number` rounds to the nearest. */
export function fromBigIntF64(value: bigint): number {
  return Number(value);
}

export function partialEqRecord(): PartialEq<number> {
  return { eq: (left, right) => left === right };
}

export function cloneRecord(): Clone<number> {
  return { clone: (value) => value };
}

export function defaultRecord(): Default<number> {
  return { default: () => 0 };
}

export function lowerHexRecord(single: boolean): LowerHex<number> {
  return {
    fmt: (value, formatter) =>
      padFormatter(formatter, bitsOf(value, single).toString(16)),
  };
}

export function upperHexRecord(single: boolean): UpperHex<number> {
  return {
    fmt: (value, formatter) =>
      padFormatter(formatter, bitsOf(value, single).toString(16).toUpperCase()),
  };
}

export function binaryRecord(single: boolean): Binary<number> {
  return {
    fmt: (value, formatter) =>
      padFormatter(formatter, bitsOf(value, single).toString(2)),
  };
}
