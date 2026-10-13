import { f32Bits, highWord } from "./bits.ts";
import { remPio2, remPio2f } from "./rem-pio2.ts";
import {
  kernelCos,
  kernelCosf,
  kernelSin,
  kernelSinf,
  kernelTan,
  kernelTanf,
} from "./trig-kernel.ts";

const Y = new Float64Array(2);

export function sin(x: number): number {
  const ix = highWord(x) & 0x7fffffff;
  if (ix <= 0x3fe921fb) return ix < 0x3e500000 ? x : kernelSin(x, 0, 0);
  if (ix >= 0x7ff00000) return x - x;
  const n = remPio2(x, Y);
  switch (n & 3) {
    case 0:
      return kernelSin(Y[0] ?? 0, Y[1] ?? 0, 1);
    case 1:
      return kernelCos(Y[0] ?? 0, Y[1] ?? 0);
    case 2:
      return -kernelSin(Y[0] ?? 0, Y[1] ?? 0, 1);
    default:
      return -kernelCos(Y[0] ?? 0, Y[1] ?? 0);
  }
}

export function cos(x: number): number {
  const ix = highWord(x) & 0x7fffffff;
  if (ix <= 0x3fe921fb) return ix < 0x3e46a09e ? 1 : kernelCos(x, 0);
  if (ix >= 0x7ff00000) return x - x;
  const n = remPio2(x, Y);
  switch (n & 3) {
    case 0:
      return kernelCos(Y[0] ?? 0, Y[1] ?? 0);
    case 1:
      return -kernelSin(Y[0] ?? 0, Y[1] ?? 0, 1);
    case 2:
      return -kernelCos(Y[0] ?? 0, Y[1] ?? 0);
    default:
      return kernelSin(Y[0] ?? 0, Y[1] ?? 0, 1);
  }
}

export function tan(x: number): number {
  const ix = highWord(x) & 0x7fffffff;
  if (ix <= 0x3fe921fb) return ix < 0x3e400000 ? x : kernelTan(x, 0, 0);
  if (ix >= 0x7ff00000) return x - x;
  const n = remPio2(x, Y);
  return kernelTan(Y[0] ?? 0, Y[1] ?? 0, n & 1);
}

export function sincos(x: number): [number, number] {
  const ix = highWord(x) & 0x7fffffff;
  if (ix <= 0x3fe921fb) {
    return ix < 0x3e46a09e ? [x, 1] : [kernelSin(x, 0, 0), kernelCos(x, 0)];
  }
  if (ix >= 0x7ff00000) {
    const rv = x - x;
    return [rv, rv];
  }
  const n = remPio2(x, Y),
    s = kernelSin(Y[0] ?? 0, Y[1] ?? 0, 1),
    c = kernelCos(Y[0] ?? 0, Y[1] ?? 0);
  switch (n & 3) {
    case 0:
      return [s, c];
    case 1:
      return [c, -s];
    case 2:
      return [-s, -c];
    default:
      return [-c, s];
  }
}

const P1 = Math.PI / 2, P2 = Math.PI, P3 = 3 * Math.PI / 2, P4 = 2 * Math.PI;

export function sinf(xInput: number): number {
  const x = Math.fround(xInput),
    bits = f32Bits(x),
    sign = bits >>> 31,
    ix = bits & 0x7fffffff;
  if (ix <= 0x3f490fda) return ix < 0x39800000 ? x : kernelSinf(x);
  if (ix <= 0x407b53d1) {
    if (ix <= 0x4016cbe3) {
      return sign ? -kernelCosf(x + P1) : kernelCosf(x - P1);
    }
    return kernelSinf(sign ? -(x + P2) : -(x - P2));
  }
  if (ix <= 0x40e231d5) {
    if (ix <= 0x40afeddf) {
      return sign ? kernelCosf(x + P3) : -kernelCosf(x - P3);
    }
    return kernelSinf(sign ? x + P4 : x - P4);
  }
  if (ix >= 0x7f800000) return x - x;
  const n = remPio2f(x, Y), y = Y[0] ?? 0;
  switch (n & 3) {
    case 0:
      return kernelSinf(y);
    case 1:
      return kernelCosf(y);
    case 2:
      return kernelSinf(-y);
    default:
      return -kernelCosf(y);
  }
}

export function cosf(xInput: number): number {
  const x = Math.fround(xInput),
    bits = f32Bits(x),
    sign = bits >>> 31,
    ix = bits & 0x7fffffff;
  if (ix <= 0x3f490fda) return ix < 0x39800000 ? 1 : kernelCosf(x);
  if (ix <= 0x407b53d1) {
    if (ix > 0x4016cbe3) return -kernelCosf(sign ? x + P2 : x - P2);
    return sign ? kernelSinf(x + P1) : kernelSinf(P1 - x);
  }
  if (ix <= 0x40e231d5) {
    if (ix > 0x40afeddf) return kernelCosf(sign ? x + P4 : x - P4);
    return sign ? kernelSinf(-x - P3) : kernelSinf(x - P3);
  }
  if (ix >= 0x7f800000) return x - x;
  const n = remPio2f(x, Y), y = Y[0] ?? 0;
  switch (n & 3) {
    case 0:
      return kernelCosf(y);
    case 1:
      return kernelSinf(-y);
    case 2:
      return -kernelCosf(y);
    default:
      return kernelSinf(y);
  }
}

export function tanf(xInput: number): number {
  const x = Math.fround(xInput),
    bits = f32Bits(x),
    sign = bits >>> 31,
    ix = bits & 0x7fffffff;
  if (ix <= 0x3f490fda) return ix < 0x39800000 ? x : kernelTanf(x, false);
  if (ix <= 0x407b53d1) {
    return ix <= 0x4016cbe3
      ? kernelTanf(sign ? x + P1 : x - P1, true)
      : kernelTanf(sign ? x + P2 : x - P2, false);
  }
  if (ix <= 0x40e231d5) {
    return ix <= 0x40afeddf
      ? kernelTanf(sign ? x + P3 : x - P3, true)
      : kernelTanf(sign ? x + P4 : x - P4, false);
  }
  if (ix >= 0x7f800000) return x - x;
  const n = remPio2f(x, Y);
  return kernelTanf(Y[0] ?? 0, (n & 1) !== 0);
}

export function sincosf(xInput: number): [number, number] {
  const x = Math.fround(xInput),
    bits = f32Bits(x),
    sign = bits >>> 31,
    ix = bits & 0x7fffffff;
  if (ix <= 0x3f490fda) {
    return ix < 0x39800000 ? [x, 1] : [kernelSinf(x), kernelCosf(x)];
  }
  if (ix >= 0x7f800000) {
    const rv = x - x;
    return [rv, rv];
  }
  if (ix <= 0x407b53d1) {
    if (ix <= 0x4016cbe3) {
      const a = sign ? x + P1 : P1 - x;
      return sign
        ? [-kernelCosf(a), kernelSinf(a)]
        : [kernelCosf(a), kernelSinf(a)];
    }
    const a = sign ? x + P2 : x - P2;
    return [-kernelSinf(a), -kernelCosf(a)];
  }
  if (ix <= 0x40e231d5) {
    if (ix <= 0x40afeddf) {
      const a = x + (sign ? P3 : -P3);
      return sign
        ? [kernelCosf(a), -kernelSinf(a)]
        : [-kernelCosf(a), kernelSinf(a)];
    }
    const a = x + (sign ? P4 : -P4);
    return [kernelSinf(a), kernelCosf(a)];
  }
  const n = remPio2f(x, Y),
    s = kernelSinf(Y[0] ?? 0),
    c = kernelCosf(Y[0] ?? 0);
  switch (n & 3) {
    case 0:
      return [s, c];
    case 1:
      return [c, -s];
    case 2:
      return [-s, -c];
    default:
      return [-c, s];
  }
}
