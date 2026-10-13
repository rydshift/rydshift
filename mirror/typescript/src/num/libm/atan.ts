import { f32Bits, fadd, fdiv, fmul, fsub, highWord, lowWord } from "./bits.ts";

const ATAN_HI = [
  4.63647609000806093515e-1,
  7.85398163397448278999e-1,
  9.82793723247329054082e-1,
  1.57079632679489655800,
];
const ATAN_LO = [
  2.26987774529616870924e-17,
  3.06161699786838301793e-17,
  1.39033110312309984516e-17,
  6.12323399573676603587e-17,
];
const AT = [
  3.33333333333329318027e-1,
  -1.99999999998764832476e-1,
  1.42857142725034663711e-1,
  -1.11111104054623557880e-1,
  9.09088713343650656196e-2,
  -7.69187620504482999495e-2,
  6.66107313738753120669e-2,
  -5.83357013379057348645e-2,
  4.97687799461593236017e-2,
  -3.65315727442169155270e-2,
  1.62858201153657823623e-2,
];

export function atan(input: number): number {
  let value = input;
  let magnitude = highWord(value);
  const negative = magnitude >>> 31 !== 0;
  magnitude &= 0x7fff_ffff;
  if (magnitude >= 0x4410_0000) {
    if (Number.isNaN(value)) return value;
    const limit = (ATAN_HI[3] ?? 0) + 2 ** -120;
    return negative ? -limit : limit;
  }
  let table = -1;
  if (magnitude < 0x3fdc_0000) {
    if (magnitude < 0x3e40_0000) return value;
  } else {
    value = Math.abs(value);
    if (magnitude < 0x3ff3_0000) {
      if (magnitude < 0x3fe6_0000) {
        value = (2 * value - 1) / (2 + value);
        table = 0;
      } else {
        value = (value - 1) / (value + 1);
        table = 1;
      }
    } else if (magnitude < 0x4003_8000) {
      value = (value - 1.5) / (1 + 1.5 * value);
      table = 2;
    } else {
      value = -1 / value;
      table = 3;
    }
  }
  const square = value * value;
  const fourth = square * square;
  const odd = square *
    ((AT[0] ?? 0) +
      fourth *
        ((AT[2] ?? 0) +
          fourth *
            ((AT[4] ?? 0) +
              fourth *
                ((AT[6] ?? 0) +
                  fourth * ((AT[8] ?? 0) + fourth * (AT[10] ?? 0))))));
  const even = fourth *
    ((AT[1] ?? 0) +
      fourth *
        ((AT[3] ?? 0) +
          fourth *
            ((AT[5] ?? 0) + fourth * ((AT[7] ?? 0) + fourth * (AT[9] ?? 0)))));
  if (table < 0) return value - value * (odd + even);
  const result = (ATAN_HI[table] ?? 0) -
    (value * (odd + even) - (ATAN_LO[table] ?? 0) - value);
  return negative ? -result : result;
}

const ATANF_HI = [
  4.6364760399e-1,
  7.8539812565e-1,
  9.8279368877e-1,
  1.5707962513,
];
const ATANF_LO = [
  5.0121582440e-9,
  3.7748947079e-8,
  3.4473217170e-8,
  7.5497894159e-8,
].map(Math.fround);
const ATF = [
  3.3333328366e-1,
  -1.9999158382e-1,
  1.4253635705e-1,
  -1.0648017377e-1,
  6.1687607318e-2,
].map(Math.fround);

export function atanf(input: number): number {
  let value = Math.fround(input);
  let magnitude = f32Bits(value);
  const negative = magnitude >>> 31 !== 0;
  magnitude &= 0x7fff_ffff;
  if (magnitude >= 0x4c80_0000) {
    if (Number.isNaN(value)) return value;
    const limit = fadd(ATANF_HI[3] ?? 0, 2 ** -120);
    return negative ? -limit : limit;
  }
  let table = -1;
  if (magnitude < 0x3ee0_0000) {
    if (magnitude < 0x3980_0000) return value;
  } else {
    value = Math.abs(value);
    if (magnitude < 0x3f98_0000) {
      if (magnitude < 0x3f30_0000) {
        value = fdiv(fsub(fmul(2, value), 1), fadd(2, value));
        table = 0;
      } else {
        value = fdiv(fsub(value, 1), fadd(value, 1));
        table = 1;
      }
    } else if (magnitude < 0x401c_0000) {
      value = fdiv(fsub(value, 1.5), fadd(1, fmul(1.5, value)));
      table = 2;
    } else {
      value = fdiv(-1, value);
      table = 3;
    }
  }
  const square = fmul(value, value);
  const fourth = fmul(square, square);
  const odd = fmul(
    square,
    fadd(
      ATF[0] ?? 0,
      fmul(fourth, fadd(ATF[2] ?? 0, fmul(fourth, ATF[4] ?? 0))),
    ),
  );
  const even = fmul(fourth, fadd(ATF[1] ?? 0, fmul(fourth, ATF[3] ?? 0)));
  const sum = fadd(odd, even);
  if (table < 0) return fsub(value, fmul(value, sum));
  const result = fsub(
    ATANF_HI[table] ?? 0,
    fsub(fsub(fmul(value, sum), ATANF_LO[table] ?? 0), value),
  );
  return negative ? -result : result;
}

const PI = 3.1415926535897931160;
const PI_LO = 1.2246467991473531772e-16;

export function atan2(y: number, x: number): number {
  if (Number.isNaN(x) || Number.isNaN(y)) return x + y;
  let xHigh = highWord(x);
  const xLow = lowWord(x);
  let yHigh = highWord(y);
  const yLow = lowWord(y);
  if ((((xHigh - 0x3ff0_0000) >>> 0) | xLow) === 0) return atan(y);
  const quadrant = ((yHigh >>> 31) & 1) | ((xHigh >>> 30) & 2);
  xHigh &= 0x7fff_ffff;
  yHigh &= 0x7fff_ffff;
  if ((yHigh | yLow) === 0) {
    if (quadrant < 2) return y;
    return quadrant === 2 ? PI : -PI;
  }
  if ((xHigh | xLow) === 0) return quadrant & 1 ? -PI / 2 : PI / 2;
  if (xHigh === 0x7ff0_0000) {
    if (yHigh === 0x7ff0_0000) {
      if (quadrant === 0) return PI / 4;
      if (quadrant === 1) return -PI / 4;
      if (quadrant === 2) return 3 * PI / 4;
      return -3 * PI / 4;
    }
    if (quadrant === 0) return 0;
    if (quadrant === 1) return -0;
    return quadrant === 2 ? PI : -PI;
  }
  if ((xHigh + (64 << 20)) >>> 0 < yHigh || yHigh === 0x7ff0_0000) {
    return quadrant & 1 ? -PI / 2 : PI / 2;
  }
  const angle = quadrant & 2 && (yHigh + (64 << 20)) >>> 0 < xHigh
    ? 0
    : atan(Math.abs(y / x));
  if (quadrant === 0) return angle;
  if (quadrant === 1) return -angle;
  if (quadrant === 2) return PI - (angle - PI_LO);
  return (angle - PI_LO) - PI;
}

const FPI = Math.fround(3.1415927410);
const FPI_LO = Math.fround(-8.7422776573e-8);

export function atan2f(yInput: number, xInput: number): number {
  const y = Math.fround(yInput);
  const x = Math.fround(xInput);
  if (Number.isNaN(x) || Number.isNaN(y)) return fadd(x, y);
  let xBits = f32Bits(x);
  let yBits = f32Bits(y);
  if (xBits === 0x3f80_0000) return atanf(y);
  const quadrant = ((yBits >>> 31) & 1) | ((xBits >>> 30) & 2);
  xBits &= 0x7fff_ffff;
  yBits &= 0x7fff_ffff;
  if (yBits === 0) {
    if (quadrant < 2) return y;
    return quadrant === 2 ? FPI : -FPI;
  }
  if (xBits === 0) return quadrant & 1 ? fdiv(-FPI, 2) : fdiv(FPI, 2);
  if (xBits === 0x7f80_0000) {
    if (yBits === 0x7f80_0000) {
      if (quadrant === 0) return fdiv(FPI, 4);
      if (quadrant === 1) return fdiv(-FPI, 4);
      if (quadrant === 2) return fdiv(fmul(3, FPI), 4);
      return fdiv(fmul(-3, FPI), 4);
    }
    if (quadrant === 0) return 0;
    if (quadrant === 1) return -0;
    return quadrant === 2 ? FPI : -FPI;
  }
  if ((xBits + (26 << 23)) >>> 0 < yBits || yBits === 0x7f80_0000) {
    return quadrant & 1 ? fdiv(-FPI, 2) : fdiv(FPI, 2);
  }
  const angle = quadrant & 2 && (yBits + (26 << 23)) >>> 0 < xBits
    ? 0
    : atanf(Math.abs(fdiv(y, x)));
  if (quadrant === 0) return angle;
  if (quadrant === 1) return -angle;
  if (quadrant === 2) return fsub(FPI, fsub(angle, FPI_LO));
  return fsub(fsub(angle, FPI_LO), FPI);
}
