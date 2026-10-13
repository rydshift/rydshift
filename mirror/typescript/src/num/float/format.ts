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

function shortestF32(value: number): string {
  if (!Number.isFinite(value) || value === 0) return value.toString();
  for (let precision = 1; precision <= 9; precision += 1) {
    const candidate = value.toPrecision(precision);
    if (Math.fround(Number(candidate)) === value) {
      return candidate.replace(/(\.\d*?[1-9])0+(e|$)/, "$1$2").replace(
        /\.0+(e|$)/,
        "$1",
      );
    }
  }
  return value.toString();
}

export function shortest(value: number, single: boolean): string {
  // `(-0).toString()` drops the sign Rust prints.
  if (Object.is(value, -0)) return "-0";
  return single ? shortestF32(value) : value.toString();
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
  let numerator = exponentBits === 0 ? fraction : (1n << 52n) | fraction;
  let denominator = 1n;
  const exponent2 = exponentBits === 0 ? -1074 : exponentBits - 1023 - 52;
  if (exponent2 >= 0) numerator <<= BigInt(exponent2);
  else denominator <<= BigInt(-exponent2);
  const decimalScale = precision - exponent10;
  if (decimalScale >= 0) numerator *= 10n ** BigInt(decimalScale);
  else denominator *= 10n ** BigInt(-decimalScale);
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
