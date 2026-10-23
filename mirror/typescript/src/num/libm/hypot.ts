import {
  f32Bits,
  f32FromBits,
  fadd,
  fmul,
  fromWords,
  highWord,
  lowWord,
  productError,
} from "./bits.ts";
import { fma } from "./fma.ts";

export function hypotf(firstInput: number, secondInput: number): number {
  let firstBits = f32Bits(firstInput) & 0x7fff_ffff;
  let secondBits = f32Bits(secondInput) & 0x7fff_ffff;
  if (firstBits < secondBits) {
    const temporary = firstBits;
    firstBits = secondBits;
    secondBits = temporary;
  }
  let first = f32FromBits(firstBits);
  let second = f32FromBits(secondBits);
  if (secondBits === 0x7f80_0000) return second;
  if (
    firstBits >= 0x7f80_0000 || secondBits === 0 ||
    firstBits - secondBits >= 25 << 23
  ) return fadd(first, second);
  let scale = 1;
  if (firstBits >= (0x7f + 60) << 23) {
    scale = 2 ** 90;
    first = fmul(first, 2 ** -90);
    second = fmul(second, 2 ** -90);
  } else if (secondBits < (0x7f - 60) << 23) {
    scale = 2 ** -90;
    first = fmul(first, 2 ** 90);
    second = fmul(second, 2 ** 90);
  }
  const squareSum = Math.fround(first * first + second * second);
  return fmul(scale, Math.fround(Math.sqrt(squareSum)));
}

export function hypot(firstInput: number, secondInput: number): number {
  let x = Math.abs(firstInput), y = Math.abs(secondInput);
  if (x < y) {
    const temporary = x;
    x = y;
    y = temporary;
  }
  if (x === Infinity || y === Infinity) return Infinity;
  if (Number.isNaN(x) || Number.isNaN(y)) return x + y;
  if (y === 0) return x;
  let xh = highWord(x) & 0x7fffffff, xl = lowWord(x);
  let yh = highWord(y) & 0x7fffffff, yl = lowWord(y);
  const borrow = xl < yl ? 1 : 0;
  const differenceHigh = (xh - yh - borrow) >>> 0;
  const differenceLow = (xl - yl) >>> 0;
  if (
    differenceHigh > (27 << 20) ||
    (differenceHigh === (27 << 20) && differenceLow > 0)
  ) {
    return fma(2 ** -27, y, x);
  }
  if ((yh >>> 20) === 0) return hypot(x * 2 ** 600, y * 2 ** 600) * 2 ** -600;
  const offsetHigh = 0x3ff00000 - (xh & 0x7ff00000);
  xh = (xh + offsetHigh) >>> 0;
  yh = (yh + offsetHigh) >>> 0;
  x = fromWords(xh, xl);
  y = fromWords(yh, yl);
  // Both are scaled to within 2^28 of 1, where a product's error is exact.
  const x2 = x * x, dx2 = productError(x, x, x2);
  const y2 = y * y, dy2 = productError(y, y, y2);
  const r2 = x2 + y2, ir2 = 0.5 / r2;
  const dr2 = ((x2 - r2) + y2) + (dx2 + dy2);
  let high = Math.sqrt(r2);
  const reciprocalSqrt = high * ir2;
  // `high * high - r2` rounded once: the product's exact error plus a difference Sterbenz makes
  // exact, since `high` is the square root of `r2`.
  const square = high * high;
  const dz = dr2 - (productError(high, high, square) + (square - r2));
  let low = reciprocalSqrt * dz;
  const sum = high + low;
  low -= sum - high;
  high = sum;
  return fromWords((highWord(high) - offsetHigh) >>> 0, lowWord(high));
}
