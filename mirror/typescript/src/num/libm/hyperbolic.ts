import {
  f32Bits,
  f32FromBits,
  fadd,
  fdiv,
  fmul,
  fromWords,
  fsub,
  highWord,
} from "./bits.ts";
import { exp, expf } from "./exp.ts";
import { expm1, expm1f } from "./exp-m1.ts";

function expo2(value: number): number {
  const scale = fromWords((0x3ff + Math.trunc(2043 / 2)) << 20, 0);
  return exp(value - fromWords(0x4096_2066, 0x151a_dd8b)) * scale * scale;
}

function expo2f(value: number): number {
  const scale = f32FromBits((0x7f + Math.trunc(235 / 2)) << 23);
  return fmul(fmul(expf(fsub(value, f32FromBits(0x4322_e3bc))), scale), scale);
}

export function sinh(value: number): number {
  const word = highWord(value);
  const magnitude = word & 0x7fff_ffff;
  const absolute = Math.abs(value);
  const half = word >>> 31 ? -0.5 : 0.5;
  if (magnitude < 0x4086_2e42) {
    const changed = expm1(absolute);
    if (magnitude < 0x3ff0_0000) {
      if (magnitude < 0x3e50_0000) return value;
      return half * (2 * changed - changed * changed / (changed + 1));
    }
    return half * (changed + changed / (changed + 1));
  }
  return 2 * half * expo2(absolute);
}

export function sinhf(input: number): number {
  const value = Math.fround(input);
  const bits = f32Bits(value);
  const magnitude = bits & 0x7fff_ffff;
  const absolute = f32FromBits(magnitude);
  const half = bits >>> 31 ? -0.5 : 0.5;
  if (magnitude < 0x42b1_7217) {
    const changed = expm1f(absolute);
    if (magnitude < 0x3f80_0000) {
      if (magnitude < 0x3980_0000) return value;
      return fmul(
        half,
        fsub(fmul(2, changed), fdiv(fmul(changed, changed), fadd(changed, 1))),
      );
    }
    return fmul(half, fadd(changed, fdiv(changed, fadd(changed, 1))));
  }
  return fmul(fmul(2, half), expo2f(absolute));
}

export function cosh(input: number): number {
  const value = Math.abs(input);
  const magnitude = highWord(value);
  if (magnitude < 0x3fe6_2e42) {
    if (magnitude < 0x3e50_0000) return 1;
    const changed = expm1(value);
    return 1 + changed * changed / (2 * (1 + changed));
  }
  if (magnitude < 0x4086_2e42) {
    const exponential = exp(value);
    return 0.5 * (exponential + 1 / exponential);
  }
  return expo2(value);
}

export function coshf(input: number): number {
  const value = Math.abs(Math.fround(input));
  const magnitude = f32Bits(value);
  if (magnitude < 0x3f31_7217) {
    if (magnitude < 0x3980_0000) return 1;
    const changed = expm1f(value);
    return fadd(1, fdiv(fmul(changed, changed), fmul(2, fadd(1, changed))));
  }
  if (magnitude < 0x42b1_7217) {
    const exponential = expf(value);
    return fmul(0.5, fadd(exponential, fdiv(1, exponential)));
  }
  return expo2f(value);
}

export function tanh(input: number): number {
  const negative = highWord(input) >>> 31 !== 0;
  const value = Math.abs(input);
  const magnitude = highWord(value);
  let result: number;
  if (magnitude > 0x3fe1_93ea) {
    if (magnitude > 0x4034_0000) result = 1 - 0 / value;
    else {
      const changed = expm1(2 * value);
      result = 1 - 2 / (changed + 2);
    }
  } else if (magnitude > 0x3fd0_58ae) {
    const changed = expm1(2 * value);
    result = changed / (changed + 2);
  } else if (magnitude >= 0x0010_0000) {
    const changed = expm1(-2 * value);
    result = -changed / (changed + 2);
  } else result = value;
  return negative ? -result : result;
}

export function tanhf(input: number): number {
  const rounded = Math.fround(input);
  const bits = f32Bits(rounded);
  const negative = bits >>> 31 !== 0;
  const value = f32FromBits(bits & 0x7fff_ffff);
  const magnitude = bits & 0x7fff_ffff;
  let result: number;
  if (magnitude > 0x3f0c_9f54) {
    if (magnitude > 0x4120_0000) result = fadd(1, fdiv(0, value));
    else {
      const changed = expm1f(fmul(2, value));
      result = fsub(1, fdiv(2, fadd(changed, 2)));
    }
  } else if (magnitude > 0x3e82_c578) {
    const changed = expm1f(fmul(2, value));
    result = fdiv(changed, fadd(changed, 2));
  } else if (magnitude >= 0x0080_0000) {
    const changed = expm1f(fmul(-2, value));
    result = fdiv(-changed, fadd(changed, 2));
  } else result = value;
  return negative ? -result : result;
}
