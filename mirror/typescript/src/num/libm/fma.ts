import { fromWords, highWord, lowWord, scalbn } from "./bits.ts";

export function fmaf(first: number, second: number, third: number): number {
  const x = Math.fround(first), y = Math.fround(second), z = Math.fround(third);
  const xy = x * y;
  let result = xy + z;
  const low = lowWord(result);
  if (
    (low & 0x1fffffff) === 0x10000000 && Number.isFinite(result) &&
    !((result - xy === z) && (result - z === xy))
  ) {
    const negative = result < 0 || Object.is(result, -0);
    const error = negative === (z > xy) ? xy - result + z : z - result + xy;
    const direction = negative === (error < 0) ? 1 : -1;
    let hi = highWord(result), lo = low;
    if (direction > 0) {
      lo = (lo + 1) >>> 0;
      if (lo === 0) hi = (hi + 1) >>> 0;
    } else {
      if (lo === 0) hi = (hi - 1) >>> 0;
      lo = (lo - 1) >>> 0;
    }
    result = fromWords(hi, lo);
  }
  return Math.fround(result);
}

/** Exact-product/error-free-sum implementation of binary64 fused multiply-add. */
export function fma(x: number, y: number, z: number): number {
  if (
    !Number.isFinite(x) || !Number.isFinite(y) || !Number.isFinite(z) ||
    x === 0 || y === 0
  ) return x * y + z;
  const ax = Math.abs(x), ay = Math.abs(y), az = Math.abs(z);
  const xForExponent = ax < 2 ** -1022 ? ax * 2 ** 54 : ax;
  const yForExponent = ay < 2 ** -1022 ? ay * 2 ** 54 : ay;
  const zForExponent = az !== 0 && az < 2 ** -1022 ? az * 2 ** 54 : az;
  const ex = ((highWord(xForExponent) >>> 20) & 0x7ff) - 1023 -
    (xForExponent === ax ? 0 : 54);
  const ey = ((highWord(yForExponent) >>> 20) & 0x7ff) - 1023 -
    (yForExponent === ay ? 0 : 54);
  const ez = az === 0
    ? -1074
    : ((highWord(zForExponent) >>> 20) & 0x7ff) - 1023 -
      (zForExponent === az ? 0 : 54);
  const pe = ex + ey;
  const e = Math.max(pe, ez);
  const xn = scalbn(x, -ex), yn = scalbn(y, -ey);
  const xh = fromWords(highWord(xn), lowWord(xn) & 0xf8000000), xl = xn - xh;
  const yh = fromWords(highWord(yn), lowWord(yn) & 0xf8000000), yl = yn - yh;
  let product = xn * yn;
  let productError = ((xh * yh - product) + xh * yl + xl * yh) + xl * yl;
  product = scalbn(product, pe - e);
  productError = scalbn(productError, pe - e);
  const zn = scalbn(z, -e);
  const sum = product + zn;
  const sumError = Math.abs(product) >= Math.abs(zn)
    ? (product - sum) + zn
    : (zn - sum) + product;
  const correction = sumError + productError;
  if (e <= -1022) {
    const units = scalbn(Math.abs(sum), e + 1074);
    const correctionUnits = scalbn(Math.sign(sum) * correction, e + 1074);
    if (units < 2 ** 52) {
      const integer = Math.floor(units);
      const fraction = (units - integer) + correctionUnits;
      const rounded =
        fraction > 0.5 || (fraction === 0.5 && (integer & 1) !== 0)
          ? integer + 1
          : integer;
      return Math.sign(sum) * rounded * Number.MIN_VALUE;
    }
  }
  return scalbn(sum + correction, e);
}
