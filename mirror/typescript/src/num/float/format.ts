import { Formatter, padFormatted, precision as precisionFormatter, signPlus } from "../../fmt/fmt.ts";
import type { Part } from "../../fmt/numfmt.ts";
import {
  decimalParts,
  decodedExponent,
  exponentParts,
  maxDigits,
  shortestDigits,
  zeroDecimalParts,
  zeroExponentParts,
} from "./parts.ts";

const bitBuffer = new ArrayBuffer(8);
const bitView = new DataView(bitBuffer);

export function bitsOf(value: number, single = false): bigint {
  if (single) {
    bitView.setFloat32(0, value, false);
    return BigInt(bitView.getUint32(0, false));
  }
  bitView.setFloat64(0, value, false);
  return bitView.getBigUint64(0, false);
}

export function floatFromBits(bits: number | bigint, single: boolean): number {
  if (single) {
    bitView.setUint32(0, Number(bits), false);
    return bitView.getFloat32(0, false);
  }
  bitView.setBigUint64(0, BigInt(bits), false);
  return bitView.getFloat64(0, false);
}

/** Digits as `toPrecision` writes them, with no zero ending the fraction. */
function tidied(digits: string): string {
  return digits.replace(/(\.\d*?[1-9])0+(e|$)/, "$1$2").replace(/\.0+(e|$)/, "$1");
}

/**
 * The fewest digits that read back as `value`, as an `f32`. Of the decimals with that many
 * digits, the nearest to `value` is tried first; where it reads back as another `f32`, its
 * neighbour on the other side of `value` still may not, and no other can.
 */
function shortestF32(value: number): string {
  if (!Number.isFinite(value) || value === 0) return value.toString();
  for (let precision = 1; precision <= 9; precision += 1) {
    const nearest = value.toPrecision(precision);
    if (Math.fround(Number(nearest)) === value) return tidied(nearest);
    const [mantissa = "", exponent = "0"] = value.toExponential(precision - 1).split("e");
    const magnitude = BigInt(mantissa.replace("-", "").replace(".", ""));
    const step = Math.abs(Number(nearest)) < Math.abs(value) ? 1n : -1n;
    const neighbour = Number(`${value < 0 ? "-" : ""}${magnitude + step}e${Number(exponent) - (precision - 1)}`);
    if (Math.fround(neighbour) === value) return tidied(neighbour.toPrecision(precision));
  }
  return value.toString();
}

/** `digits` × 10^`exponent` in the notation `Number.prototype.toString` writes. */
function javascriptNotation(negative: boolean, digits: string, exponent: number): string {
  const trimmed = digits.replace(/0+$/, "");
  const point = exponent + digits.length;
  const length = trimmed.length;
  let body: string;
  if (length <= point && point <= 21) body = trimmed + "0".repeat(point - length);
  else if (0 < point && point <= 21) body = `${trimmed.slice(0, point)}.${trimmed.slice(point)}`;
  else if (-6 < point && point <= 0) body = `0.${"0".repeat(-point)}${trimmed}`;
  else {
    const power = point - 1;
    const mantissa = length === 1 ? trimmed : `${trimmed[0]}.${trimmed.slice(1)}`;
    body = `${mantissa}e${power < 0 ? "-" : "+"}${Math.abs(power)}`;
  }
  return `${negative ? "-" : ""}${body}`;
}

/** Whether `value` is exactly halfway between `digits` and `digits + 1`, times 10^`exponent`. */
function halfway(value: number, digits: bigint, exponent: number): boolean {
  const bits = bitsOf(Math.abs(value));
  const exponentBits = Number((bits >> 52n) & 0x7ffn);
  const fraction = bits & ((1n << 52n) - 1n);
  const significand = exponentBits === 0 ? fraction : (1n << 52n) | fraction;
  const power = exponentBits === 0 ? -1074 : exponentBits - 1023 - 52;
  // 2 × value = (2 × digits + 1) × 10^exponent, with every power moved to the side it is whole on.
  let left = 2n * significand;
  let right = 2n * digits + 1n;
  if (power >= 0) left <<= BigInt(power);
  else right <<= BigInt(-power);
  if (exponent >= 0) right *= 10n ** BigInt(exponent);
  else left *= 10n ** BigInt(-exponent);
  return left === right;
}

/**
 * The fewest digits that read back as `value`, as an `f64`. Where two decimals of that many
 * digits read back as it and lie as near it, JavaScript keeps the even one and Rust the one
 * further from zero.
 */
function shortestF64(value: number): string {
  const nearest = value.toString();
  if (!Number.isFinite(value)) return nearest;
  const [mantissa = "", exponentText = "0"] = value.toExponential().split("e");
  const digits = mantissa.replace("-", "").replace(".", "");
  const exponent = Number(exponentText) - (digits.length - 1);
  const up = BigInt(digits) + 1n;
  const negative = value < 0;
  if (Number(`${negative ? "-" : ""}${up}e${exponent}`) !== value) return nearest;
  if (!halfway(value, BigInt(digits), exponent)) return nearest;
  return javascriptNotation(negative, up.toString(), exponent);
}

export function shortest(value: number, single: boolean): string {
  // `(-0).toString()` drops the sign Rust prints.
  if (Object.is(value, -0)) return "-0";
  return single ? shortestF32(value) : shortestF64(value);
}

/** The sign `flt2dec::determine_sign` gives: none for a NaN, `-` for a negative value, `+` where the formatter asks for one. */
function signOf(value: number, formatter: Formatter): string {
  if (Number.isNaN(value)) return "";
  if (value < 0 || Object.is(value, -0)) return "-";
  return signPlus(formatter) ? "+" : "";
}

/** The exact value of a finite, nonnegative `magnitude`: `numerator` / `denominator`. */
function exactRatio(magnitude: number): [bigint, bigint] {
  const bits = bitsOf(magnitude);
  const exponentBits = Number((bits >> 52n) & 0x7ffn);
  const fraction = bits & ((1n << 52n) - 1n);
  const significand = exponentBits === 0 ? fraction : (1n << 52n) | fraction;
  const exponent = exponentBits === 0 ? -1074 : exponentBits - 1023 - 52;
  return exponent >= 0 ? [significand << BigInt(exponent), 1n] : [significand, 1n << BigInt(-exponent)];
}

/** `numerator` / `denominator` rounded to an integer, half to even. */
function roundedHalfEven(numerator: bigint, denominator: bigint): bigint {
  const floor = numerator / denominator;
  const doubled = (numerator % denominator) * 2n;
  return doubled > denominator || (doubled === denominator && (floor & 1n) === 1n) ? floor + 1n : floor;
}

/**
 * `to_exact_fixed_str`: the parts of `magnitude` with `precision` digits after the point. Its
 * digits run to the precision, as many as an exact rendering of the float has; a run of zeros
 * follows them.
 */
function exactDecimalParts(magnitude: number, single: boolean, precision: number): Part[] {
  if (magnitude === 0) return zeroDecimalParts(precision);
  const [numerator, denominator] = exactRatio(magnitude);
  const rounded = roundedHalfEven(numerator * 10n ** BigInt(precision), denominator);
  if (rounded === 0n) return zeroDecimalParts(precision);
  const digits = rounded.toString();
  const kept = Math.min(maxDigits(decodedExponent(bitsOf(magnitude, single), single)), digits.length);
  return decimalParts(digits.slice(0, kept), digits.length - precision, precision);
}

/** `to_exact_exp_str`: the parts of `magnitude` with `precision` digits after the first. */
function exactExponentParts(magnitude: number, precision: number, upper: boolean): Part[] {
  if (magnitude === 0) return zeroExponentParts(precision + 1, upper);
  const [numerator, denominator] = exactRatio(magnitude);
  // The value scaled to `precision` digits after the one at 10^`power`.
  const scaled = (power: number): [bigint, bigint] => {
    const shift = precision - power;
    return shift >= 0 ? [numerator * 10n ** BigInt(shift), denominator] : [numerator, denominator * 10n ** BigInt(-shift)];
  };
  // The power of the first digit: the shortest rendering's, or one below where that rounded up
  // to the next power of ten.
  let power = shortestDigits(magnitude.toString()).exp - 1;
  let [top, bottom] = scaled(power);
  if (top / bottom < 10n ** BigInt(precision)) {
    power -= 1;
    [top, bottom] = scaled(power);
  }
  let digits = roundedHalfEven(top, bottom).toString();
  if (digits.length > precision + 1) {
    power += 1;
    digits = digits.slice(0, precision + 1);
  }
  return exponentParts(digits, power + 1, precision + 1, upper);
}

/** The shortest digits of a finite, nonzero `magnitude` and the exponent of 0.digits × 10^exp. */
function shortestOf(magnitude: number, single: boolean): { readonly digits: string; readonly exp: number } {
  return shortestDigits(shortest(magnitude, single));
}

/** `Display` and `Debug` of a float, in the parts Rust's `flt2dec` renders it in. */
export function displayFloat(value: number, single: boolean, formatter: Formatter, debug: boolean): undefined {
  padFormatted(formatter, { sign: signOf(value, formatter), parts: displayParts(value, single, formatter, debug) });
  return undefined;
}

function displayParts(value: number, single: boolean, formatter: Formatter, debug: boolean): Part[] {
  if (Number.isNaN(value)) return ["NaN"];
  if (!Number.isFinite(value)) return ["inf"];
  const magnitude = Math.abs(value);
  const precision = precisionFormatter(formatter);
  if (precision !== null) return exactDecimalParts(magnitude, single, precision);
  const least = debug ? 1 : 0;
  if (magnitude === 0) return zeroDecimalParts(least);
  const { digits, exp } = shortestOf(magnitude, single);
  // Rust compares in the float's own type.
  const large = single ? Math.fround(1e16) : 1e16;
  const small = single ? Math.fround(1e-4) : 1e-4;
  if (debug && (magnitude >= large || magnitude < small)) return exponentParts(digits, exp, 0, false);
  return decimalParts(digits, exp, least);
}

/** `LowerExp` and `UpperExp` of a float, in the parts Rust's `flt2dec` renders it in. */
export function exponentFloat(value: number, single: boolean, formatter: Formatter, upper: boolean): undefined {
  padFormatted(formatter, { sign: signOf(value, formatter), parts: exponentialParts(value, single, formatter, upper) });
  return undefined;
}

function exponentialParts(value: number, single: boolean, formatter: Formatter, upper: boolean): Part[] {
  if (Number.isNaN(value)) return ["NaN"];
  if (!Number.isFinite(value)) return ["inf"];
  const magnitude = Math.abs(value);
  const precision = precisionFormatter(formatter);
  if (precision !== null) return exactExponentParts(magnitude, precision, upper);
  if (magnitude === 0) return [upper ? "0E0" : "0e0"];
  const { digits, exp } = shortestOf(magnitude, single);
  return exponentParts(digits, exp, 0, upper);
}
