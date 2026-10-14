import { Formatter, padNumeric as padNumericFormatter, precision as precisionFormatter } from "../../fmt/fmt.ts";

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

function expandExponent(value: string): string {
  const match =
    /^(?<sign>-?)(?<whole>\d)(?:\.(?<fraction>\d+))?[eE](?<exponent>[+-]?\d+)$/
      .exec(value);
  if (match?.groups === undefined) return value;
  const sign = match.groups.sign ?? "";
  const fraction = match.groups.fraction ?? "";
  const digits = (match.groups.whole ?? "0") + fraction;
  const point = 1 + Number(match.groups.exponent);
  if (point <= 0) return `${sign}0.${"0".repeat(-point)}${digits}`;
  if (point >= digits.length) {
    return `${sign}${digits}${"0".repeat(point - digits.length)}`;
  }
  return `${sign}${digits.slice(0, point)}.${digits.slice(point)}`;
}

function normalizeExponent(value: string, upper: boolean): string {
  return value.replace(/[eE]\+?(-?)0*(\d+)/, `${upper ? "E" : "e"}$1$2`);
}

export function scientificFromShortest(value: string, upper: boolean): string {
  if (/[eE]/.test(value)) return normalizeExponent(value, upper);
  const negative = value.startsWith("-");
  const unsigned = negative ? value.slice(1) : value;
  const point = unsigned.indexOf(".");
  const decimalPosition = point < 0 ? unsigned.length : point;
  const digits = unsigned.replace(".", "");
  let first = 0;
  while (first < digits.length && digits[first] === "0") first += 1;
  if (first === digits.length) {
    return `${negative ? "-" : ""}0${upper ? "E" : "e"}0`;
  }
  const significant = digits.slice(first).replace(/0+$/, "");
  const exponent = decimalPosition - first - 1;
  const mantissa = significant.length === 1
    ? significant
    : `${significant[0]}.${significant.slice(1)}`;
  return `${negative ? "-" : ""}${mantissa}${upper ? "E" : "e"}${exponent}`;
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

export function special(value: number): string | null {
  if (Number.isNaN(value)) return "NaN";
  if (value === Infinity) return "inf";
  if (value === -Infinity) return "-inf";
  if (Object.is(value, -0)) return "-0";
  return null;
}

function fixedExact(value: number, precision: number): string {
  const specialValue = special(value);
  if (specialValue !== null && !Object.is(value, -0)) return specialValue;
  const negative = value < 0 || Object.is(value, -0);
  const bits = bitsOf(Math.abs(value));
  const exponentBits = Number((bits >> 52n) & 0x7ffn);
  const fraction = bits & ((1n << 52n) - 1n);
  let numerator = exponentBits === 0 ? fraction : (1n << 52n) | fraction;
  const exponent = exponentBits === 0 ? -1074 : exponentBits - 1023 - 52;
  numerator *= 10n ** BigInt(precision);
  let denominator = 1n;
  if (exponent >= 0) numerator <<= BigInt(exponent);
  else denominator <<= BigInt(-exponent);
  let rounded = numerator / denominator;
  const remainder = numerator % denominator;
  const doubled = remainder * 2n;
  if (
    doubled > denominator || doubled === denominator && (rounded & 1n) === 1n
  ) rounded += 1n;
  let digits = rounded.toString();
  if (precision > 0) {
    digits = digits.padStart(precision + 1, "0");
    digits = `${digits.slice(0, -precision)}.${digits.slice(-precision)}`;
  }
  return `${negative ? "-" : ""}${digits}`;
}

export function scientificExact(
  value: number,
  precision: number,
  upper: boolean,
): string {
  const specialValue = special(value);
  if (specialValue !== null && !Object.is(value, -0)) return specialValue;
  if (value === 0 || Object.is(value, -0)) {
    return `${Object.is(value, -0) ? "-" : ""}0${
      precision > 0 ? `.${"0".repeat(precision)}` : ""
    }${upper ? "E" : "e"}0`;
  }
  const negative = value < 0;
  const absolute = Math.abs(value);
  const raw = expandExponent(absolute.toString());
  const point = raw.indexOf(".");
  const decimalPosition = point < 0 ? raw.length : point;
  const rawDigits = raw.replace(".", "");
  let first = 0;
  while (rawDigits[first] === "0") first += 1;
  let exponent10 = decimalPosition - first - 1;
  const bits = bitsOf(absolute);
  const exponentBits = Number((bits >> 52n) & 0x7ffn);
  const fraction = bits & ((1n << 52n) - 1n);
  let exact = exponentBits === 0 ? fraction : (1n << 52n) | fraction;
  let unit = 1n;
  const exponent2 = exponentBits === 0 ? -1074 : exponentBits - 1023 - 52;
  if (exponent2 >= 0) exact <<= BigInt(exponent2);
  else unit <<= BigInt(-exponent2);
  // The shortest form can round up to the next power of ten, which the value is below: the
  // exponent is the one at which the value has as many digits as are asked for.
  const scaled = (exponent: number): [bigint, bigint] => {
    const decimalScale = precision - exponent;
    return decimalScale >= 0
      ? [exact * 10n ** BigInt(decimalScale), unit]
      : [exact, unit * 10n ** BigInt(-decimalScale)];
  };
  let [numerator, denominator] = scaled(exponent10);
  if (numerator / denominator < 10n ** BigInt(precision)) {
    exponent10 -= 1;
    [numerator, denominator] = scaled(exponent10);
  }
  let rounded = numerator / denominator;
  const remainder = numerator % denominator;
  if (
    remainder * 2n > denominator ||
    remainder * 2n === denominator && (rounded & 1n) === 1n
  ) rounded += 1n;
  let digits = rounded.toString();
  if (digits.length > precision + 1) {
    exponent10 += 1;
    digits = digits.slice(0, precision + 1);
  }
  digits = digits.padStart(precision + 1, "0");
  const mantissa = precision === 0 ? digits : `${digits[0]}.${digits.slice(1)}`;
  return `${negative ? "-" : ""}${mantissa}${upper ? "E" : "e"}${exponent10}`;
}

export function displayFloat(
  value: number,
  single: boolean,
  formatter: Formatter,
  debug: boolean,
): undefined {
  const precision = precisionFormatter(formatter);
  if (precision !== null && Number.isFinite(value)) {
    padNumericFormatter(formatter, fixedExact(value, precision));
    return;
  }
  const specialValue = special(value);
  if (specialValue !== null) {
    const rendered = debug && (specialValue === "0" || specialValue === "-0")
      ? `${specialValue}.0`
      : specialValue;
    padNumericFormatter(formatter, rendered);
    return;
  }
  const raw = shortest(value, single);
  if (!debug) {
    padNumericFormatter(formatter, expandExponent(raw));
    return;
  }
  const absolute = Math.abs(value);
  let rendered = raw;
  if (absolute !== 0 && (absolute >= 1e16 || absolute < 1e-4)) {
    rendered = scientificFromShortest(raw, false);
  } else rendered = expandExponent(raw);
  if (!rendered.includes(".") && !/[eE]/.test(rendered)) rendered += ".0";
  padNumericFormatter(formatter, rendered);
}
