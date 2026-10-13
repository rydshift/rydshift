import { f32Bits, fadd, fdiv, fmul, fsub, highWord } from "./bits.ts";
import { log, log1p, log1pf, logf } from "./log.ts";

const LN2 = 0.693147180559945309417232121458176568;
const FLN2 = Math.fround(LN2);

export function asinh(input: number): number {
  const high = highWord(input);
  const exponent = (high >>> 20) & 0x7ff;
  const negative = high >>> 31 !== 0;
  let value = Math.abs(input);
  if (exponent >= 0x3ff + 26) value = log(value) + LN2;
  else if (exponent >= 0x3ff + 1) {
    value = log(2 * value + 1 / (Math.sqrt(value * value + 1) + value));
  } else if (exponent >= 0x3ff - 26) {
    value = log1p(value + value * value / (Math.sqrt(value * value + 1) + 1));
  }
  return negative ? -value : value;
}

export function asinhf(input: number): number {
  const rounded = Math.fround(input);
  const bits = f32Bits(rounded);
  const magnitude = bits & 0x7fff_ffff;
  const negative = bits >>> 31 !== 0;
  let value = Math.abs(rounded);
  if (magnitude >= 0x3f80_0000 + (12 << 23)) value = fadd(logf(value), FLN2);
  else if (magnitude >= 0x3f80_0000 + (1 << 23)) {
    const squareRoot = Math.fround(Math.sqrt(fadd(fmul(value, value), 1)));
    value = logf(fadd(fmul(2, value), fdiv(1, fadd(squareRoot, value))));
  } else if (magnitude >= 0x3f80_0000 - (12 << 23)) {
    const squareRoot = Math.fround(Math.sqrt(fadd(fmul(value, value), 1)));
    value = log1pf(fadd(value, fdiv(fmul(value, value), fadd(squareRoot, 1))));
  }
  return negative ? -value : value;
}

export function acosh(value: number): number {
  const high = highWord(value);
  if ((high & 0x7fff_ffff) < 0x4000_0000) {
    const reduced = value - 1;
    return log1p(reduced + Math.sqrt(reduced * reduced + 2 * reduced));
  }
  if (high < 0x4190_0000) {
    return log(2 * value - 1 / (value + Math.sqrt(value * value - 1)));
  }
  return log(value) + LN2;
}

export function acoshf(input: number): number {
  const value = Math.fround(input);
  const bits = f32Bits(value);
  if ((bits & 0x7fff_ffff) < 0x4000_0000) {
    const reduced = fsub(value, 1);
    const root = Math.fround(
      Math.sqrt(fadd(fmul(reduced, reduced), fmul(2, reduced))),
    );
    return log1pf(fadd(reduced, root));
  }
  if (bits < 0x4580_0000) {
    const root = Math.fround(Math.sqrt(fsub(fmul(value, value), 1)));
    return logf(fsub(fmul(2, value), fdiv(1, fadd(value, root))));
  }
  return fadd(logf(value), FLN2);
}

export function atanh(value: number): number {
  return 0.5 * log1p((2 * value) / (1 - value));
}

export function atanhf(input: number): number {
  const value = Math.fround(input);
  return fmul(0.5, log1pf(fdiv(fmul(2, value), fsub(1, value))));
}
