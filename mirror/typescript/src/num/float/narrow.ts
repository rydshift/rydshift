import { bitsOf, floatFromBits } from "./format.ts";

/** The largest `f32`, and the point halfway from it to the next power of two, at and past which an `f32` is infinite. */
const MAX_F32 = 3.4028234663852886e38;
const OVERFLOW_F32 = 3.4028235677973366e38;

/** The `f32` next to the finite, nonzero `f32` `value`, away from zero when `outward`. */
function adjacentF32(value: number, outward: boolean): number {
  const bits = bitsOf(value, true);
  return floatFromBits(outward ? bits + 1n : bits - 1n, true);
}

/**
 * The `f32` nearest a value whose nearest `f64` is `nearest`. `side` says which side of
 * `nearest` the value is on: above (1), below (-1) or exactly at it (0). Rounding through the
 * `f64` is exact except where the `f64` lands halfway between two `f32`s and the value is not
 * there: then the value's own side decides, which a second rounding would leave to the tie.
 */
export function roundToF32(nearest: number, side: () => number): number {
  const rounded = Math.fround(nearest);
  if (rounded === nearest || Number.isNaN(nearest)) return rounded;
  const magnitude = Math.abs(nearest);
  const absolute = Math.abs(rounded);
  let low = MAX_F32;
  let high = Infinity;
  // Halfway between the largest `f32` and infinity is where an `f32` overflows.
  let halfway = OVERFLOW_F32;
  if (Number.isFinite(rounded)) {
    const other = adjacentF32(absolute, absolute < magnitude);
    low = Math.min(absolute, other);
    high = Math.max(absolute, other);
    halfway = (low + high) / 2;
  }
  if (magnitude !== halfway) return rounded;
  const direction = side() * Math.sign(nearest);
  if (direction === 0) return rounded;
  return Math.sign(nearest) * (direction > 0 ? high : low);
}

/** Which side of `nearest`, an integer-valued `f64`, the integer `value` is on. */
export function bigintSide(value: bigint, nearest: number): number {
  const exact = BigInt(nearest);
  return value > exact ? 1 : value < exact ? -1 : 0;
}

/**
 * Which side of the finite `nearest` the decimal `text` is on, compared exactly: the decimal is
 * its digits times a power of ten, and the float its mantissa times a power of two.
 */
export function decimalSide(text: string, nearest: number): number {
  const match = /^([+-]?)(\d*)(?:\.(\d*))?(?:[eE]([+-]?\d+))?$/.exec(text);
  if (match === null) throw new Error(`\`${text}\` is not a decimal`);
  const negative = match[1] === "-";
  const fraction = match[3] ?? "";
  const digits = BigInt(`${match[2] ?? ""}${fraction}` || "0");
  const decimalExponent = Number(match[4] ?? "0") - fraction.length;
  const bits = bitsOf(Math.abs(nearest));
  const biased = Number((bits >> 52n) & 0x7FFn);
  const mantissa = biased === 0 ? bits & 0xF_FFFF_FFFF_FFFFn : (bits & 0xF_FFFF_FFFF_FFFFn) | (1n << 52n);
  const binaryExponent = (biased === 0 ? 1 : biased) - 1075;
  let left = digits;
  let right = mantissa;
  if (decimalExponent >= 0) left *= 10n ** BigInt(decimalExponent);
  else right *= 10n ** BigInt(-decimalExponent);
  if (binaryExponent >= 0) right <<= BigInt(binaryExponent);
  else left <<= BigInt(-binaryExponent);
  // A negative value larger in magnitude is below.
  const magnitude = left > right ? 1 : left < right ? -1 : 0;
  return negative ? -magnitude : magnitude;
}
