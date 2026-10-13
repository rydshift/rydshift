import { f32Bits, f32FromBits, fromWords, highWord, lowWord } from "./bits.ts";
import { remPio2Large } from "./rem-pio2-large.ts";

const LARGE_Y = new Float64Array(3);
const INV_PIO2 = 6.36619772367581382433e-1;
const TO_INT = 1.5 / Number.EPSILON;
const P1 = 1.57079632673412561417;
const P1T = 6.07710050650619224932e-11;
const P2 = 6.07710050630396597660e-11;
const P2T = 2.02226624879595063154e-21;
const P3 = 2.02226624871116645580e-21;
const P3T = 8.47842766036889956997e-32;

function medium(x: number, ix: number, y: Float64Array): number {
  const fn = x * INV_PIO2 + TO_INT - TO_INT;
  const n = Math.trunc(fn);
  let r = x - fn * P1;
  let w = fn * P1T;
  let y0 = r - w;
  const ex = ix >>> 20;
  let ey = (highWord(y0) >>> 20) & 0x7ff;
  if (ex - ey > 16) {
    const t = r;
    w = fn * P2;
    r = t - w;
    w = fn * P2T - ((t - r) - w);
    y0 = r - w;
    ey = (highWord(y0) >>> 20) & 0x7ff;
    if (ex - ey > 49) {
      const t2 = r;
      w = fn * P3;
      r = t2 - w;
      w = fn * P3T - ((t2 - r) - w);
      y0 = r - w;
    }
  }
  y[0] = y0;
  y[1] = (r - y0) - w;
  return n;
}

export function remPio2(x: number, y: Float64Array): number {
  const hx = highWord(x), sign = hx >>> 31, ix = hx & 0x7fffffff;
  if (ix <= 0x400f6a7a) {
    if ((ix & 0xfffff) === 0x921fb) return medium(x, ix, y);
    const multiple = ix <= 0x4002d97c ? 1 : 2;
    const z = sign === 0 ? x - multiple * P1 : x + multiple * P1;
    y[0] = sign === 0 ? z - multiple * P1T : z + multiple * P1T;
    y[1] = sign === 0
      ? (z - (y[0] ?? 0)) - multiple * P1T
      : (z - (y[0] ?? 0)) + multiple * P1T;
    return sign === 0 ? multiple : -multiple;
  }
  if (ix <= 0x401c463b) {
    const multiple = ix <= 0x4015fdbc ? 3 : 4;
    if (ix === (multiple === 3 ? 0x4012d97c : 0x401921fb)) {
      return medium(x, ix, y);
    }
    const z = sign === 0 ? x - multiple * P1 : x + multiple * P1;
    y[0] = sign === 0 ? z - multiple * P1T : z + multiple * P1T;
    y[1] = sign === 0
      ? (z - (y[0] ?? 0)) - multiple * P1T
      : (z - (y[0] ?? 0)) + multiple * P1T;
    return sign === 0 ? multiple : -multiple;
  }
  if (ix < 0x413921fb) return medium(x, ix, y);
  if (ix >= 0x7ff00000) {
    y[0] = x - x;
    y[1] = y[0];
    return 0;
  }
  let z = fromWords((ix & 0xfffff) | ((0x3ff + 23) << 20), lowWord(x));
  const x0 = Math.trunc(z);
  z = (z - x0) * 2 ** 24;
  const x1 = Math.trunc(z);
  const x2 = (z - x1) * 2 ** 24;
  const nx = x2 !== 0 ? 3 : x1 !== 0 ? 2 : 1;
  const n = remPio2Large(x0, x1, x2, nx, (ix >> 20) - (0x3ff + 23), 1, LARGE_Y);
  y[0] = sign ? -(LARGE_Y[0] ?? 0) : (LARGE_Y[0] ?? 0);
  y[1] = sign ? -(LARGE_Y[1] ?? 0) : (LARGE_Y[1] ?? 0);
  return sign ? -n : n;
}

export function remPio2f(x: number, y: Float64Array): number {
  const bits = f32Bits(x), ix = bits & 0x7fffffff, x64 = x;
  if (ix < 0x4dc90fdb) {
    const fn = x64 * INV_PIO2 + TO_INT - TO_INT;
    y[0] = x64 - fn * 1.57079631090164184570 - fn * 1.58932547735281966916e-8;
    return Math.trunc(fn);
  }
  if (ix >= 0x7f800000) {
    y[0] = x64 - x64;
    return 0;
  }
  const e0 = (ix >>> 23) - (0x7f + 23);
  const tx = f32FromBits((ix - (e0 << 23)) >>> 0);
  const n = remPio2Large(tx, 0, 0, 1, e0, 0, LARGE_Y);
  y[0] = bits >>> 31 ? -(LARGE_Y[0] ?? 0) : (LARGE_Y[0] ?? 0);
  return bits >>> 31 ? -n : n;
}
