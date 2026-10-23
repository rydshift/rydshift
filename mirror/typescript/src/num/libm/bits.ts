const f64Values = new Float64Array(1);
const f64Words = new Uint32Array(f64Values.buffer);
const f32Values = new Float32Array(1);
const f32Words = new Uint32Array(f32Values.buffer);

export function highWord(value: number): number {
  f64Values[0] = value;
  return f64Words[1] ?? 0;
}

export function lowWord(value: number): number {
  f64Values[0] = value;
  return f64Words[0] ?? 0;
}

export function fromWords(high: number, low: number): number {
  f64Words[0] = low >>> 0;
  f64Words[1] = high >>> 0;
  return f64Values[0] ?? 0;
}

export function withHighWord(value: number, high: number): number {
  f64Values[0] = value;
  f64Words[1] = high >>> 0;
  return f64Values[0] ?? 0;
}

export function f32Bits(value: number): number {
  f32Values[0] = value;
  return f32Words[0] ?? 0;
}

export function f32FromBits(bits: number): number {
  f32Words[0] = bits >>> 0;
  return f32Values[0] ?? 0;
}

export const fadd = (left: number, right: number): number =>
  Math.fround(Math.fround(left) + Math.fround(right));
export const fsub = (left: number, right: number): number =>
  Math.fround(Math.fround(left) - Math.fround(right));
export const fmul = (left: number, right: number): number =>
  Math.fround(Math.fround(left) * Math.fround(right));
export const fdiv = (left: number, right: number): number =>
  Math.fround(Math.fround(left) / Math.fround(right));

export function scalbn(input: number, exponentInput: number): number {
  let value = input;
  let exponent = exponentInput | 0;
  if (exponent > 1023) {
    value *= 2 ** 1023;
    exponent -= 1023;
    if (exponent > 1023) {
      value *= 2 ** 1023;
      exponent -= 1023;
      if (exponent > 1023) exponent = 1023;
    }
  } else if (exponent < -1022) {
    value *= 2 ** -969;
    exponent += 969;
    if (exponent < -1022) {
      value *= 2 ** -969;
      exponent += 969;
      if (exponent < -1022) exponent = -1022;
    }
  }
  return value * fromWords(0x3ff0_0000 + (exponent << 20), 0);
}

export function scalbnf(input: number, exponentInput: number): number {
  let value = Math.fround(input);
  let exponent = exponentInput | 0;
  if (exponent > 127) {
    value = fmul(value, 2 ** 127);
    exponent -= 127;
    if (exponent > 127) {
      value = fmul(value, 2 ** 127);
      exponent -= 127;
      if (exponent > 127) exponent = 127;
    }
  } else if (exponent < -126) {
    value = fmul(value, 2 ** -102);
    exponent += 102;
    if (exponent < -126) {
      value = fmul(value, 2 ** -102);
      exponent += 102;
      if (exponent < -126) exponent = -126;
    }
  }
  return fmul(value, f32FromBits((0x7f + exponent) << 23));
}

/** Splits a double into halves of 26 bits whose products are exact (Veltkamp). */
const SPLITTER = 2 ** 27 + 1;

/**
 * The exact rounding error of `product`, the double nearest `first * second`: what
 * `fma(first, second, -product)` gives. Exact where neither operand is above 2^995 in magnitude
 * and the product is normal, so callers keep their operands near 1.
 */
export function productError(first: number, second: number, product: number): number {
  const firstSplit = SPLITTER * first;
  const firstHigh = firstSplit - (firstSplit - first);
  const firstLow = first - firstHigh;
  const secondSplit = SPLITTER * second;
  const secondHigh = secondSplit - (secondSplit - second);
  const secondLow = second - secondHigh;
  return ((firstHigh * secondHigh - product) + firstHigh * secondLow + firstLow * secondHigh) +
    firstLow * secondLow;
}
