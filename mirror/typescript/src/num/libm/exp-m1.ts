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

const LIMIT = 7.09782712893383973096e2;
const LN2_HI = 6.93147180369123816490e-1;
const LN2_LO = 1.90821492927058770002e-10;
const INV_LN2 = 1.44269504088896338700;
const Q1 = -3.33333333333331316428e-2;
const Q2 = 1.58730158725481460165e-3;
const Q3 = -7.93650757867487942473e-5;
const Q4 = 4.00821782732936239552e-6;
const Q5 = -2.01099218183624371326e-7;

export function expm1(input: number): number {
  let value = input;
  const word = highWord(value);
  const magnitude = word & 0x7fff_ffff;
  const negative = word >>> 31 !== 0;
  if (magnitude >= 0x4043_687a) {
    if (Number.isNaN(value)) return value;
    if (negative) return -1;
    if (value > LIMIT) return value * 2 ** 1023;
  }
  let exponent: number;
  let correction = 0;
  if (magnitude > 0x3fd6_2e42) {
    let highPart: number;
    let lowPart: number;
    if (magnitude < 0x3ff0_a2b2) {
      if (!negative) {
        highPart = value - LN2_HI;
        lowPart = LN2_LO;
        exponent = 1;
      } else {
        highPart = value + LN2_HI;
        lowPart = -LN2_LO;
        exponent = -1;
      }
    } else {
      exponent = Math.trunc(INV_LN2 * value + (negative ? -0.5 : 0.5));
      highPart = value - exponent * LN2_HI;
      lowPart = exponent * LN2_LO;
    }
    value = highPart - lowPart;
    correction = (highPart - value) - lowPart;
  } else if (magnitude < 0x3c90_0000) return value;
  else exponent = 0;
  const half = 0.5 * value;
  const halfSquare = value * half;
  const ratio = 1 +
    halfSquare *
      (Q1 +
        halfSquare *
          (Q2 + halfSquare * (Q3 + halfSquare * (Q4 + halfSquare * Q5))));
  const temporary = 3 - ratio * half;
  let error = halfSquare * ((ratio - temporary) / (6 - value * temporary));
  if (exponent === 0) return value - (value * error - halfSquare);
  error = value * (error - correction) - correction;
  error -= halfSquare;
  if (exponent === -1) return 0.5 * (value - error) - 0.5;
  if (exponent === 1) {
    return value < -0.25
      ? -2 * (error - (value + 0.5))
      : 1 + 2 * (value - error);
  }
  const power = fromWords((0x3ff + exponent) << 20, 0);
  if (exponent < 0 || exponent > 56) {
    let result = value - error + 1;
    result = exponent === 1024 ? result * 2 * 2 ** 1023 : result * power;
    return result - 1;
  }
  const inverse = fromWords((0x3ff - exponent) << 20, 0);
  return exponent < 20
    ? (value - error + (1 - inverse)) * power
    : (value - (error + inverse) + 1) * power;
}

const FLN2_HI = Math.fround(6.9313812256e-1);
const FLN2_LO = Math.fround(9.0580006145e-6);
const FINV_LN2 = Math.fround(1.4426950216);
const FQ1 = Math.fround(-3.3333212137e-2);
const FQ2 = Math.fround(1.5807170421e-3);

export function expm1f(input: number): number {
  let value = Math.fround(input);
  let magnitude = f32Bits(value);
  const negative = magnitude >>> 31 !== 0;
  magnitude &= 0x7fff_ffff;
  if (magnitude >= 0x4195_b844) {
    if (magnitude > 0x7f80_0000) return value;
    if (negative) return -1;
    if (magnitude > 0x42b1_7217) return fmul(value, 2 ** 127);
  }
  let exponent: number;
  let correction = 0;
  if (magnitude > 0x3eb1_7218) {
    let highPart: number;
    let lowPart: number;
    if (magnitude < 0x3f85_1592) {
      if (!negative) {
        highPart = fsub(value, FLN2_HI);
        lowPart = FLN2_LO;
        exponent = 1;
      } else {
        highPart = fadd(value, FLN2_HI);
        lowPart = -FLN2_LO;
        exponent = -1;
      }
    } else {
      exponent = Math.trunc(fadd(fmul(FINV_LN2, value), negative ? -0.5 : 0.5));
      const converted = Math.fround(exponent);
      highPart = fsub(value, fmul(converted, FLN2_HI));
      lowPart = fmul(converted, FLN2_LO);
    }
    value = fsub(highPart, lowPart);
    correction = fsub(fsub(highPart, value), lowPart);
  } else if (magnitude < 0x3300_0000) return value;
  else exponent = 0;
  const half = fmul(0.5, value);
  const halfSquare = fmul(value, half);
  const ratio = fadd(1, fmul(halfSquare, fadd(FQ1, fmul(halfSquare, FQ2))));
  const temporary = fsub(3, fmul(ratio, half));
  let error = fmul(
    halfSquare,
    fdiv(fsub(ratio, temporary), fsub(6, fmul(value, temporary))),
  );
  if (exponent === 0) return fsub(value, fsub(fmul(value, error), halfSquare));
  error = fsub(fmul(value, fsub(error, correction)), correction);
  error = fsub(error, halfSquare);
  if (exponent === -1) return fsub(fmul(0.5, fsub(value, error)), 0.5);
  if (exponent === 1) {
    return value < -0.25
      ? fmul(-2, fsub(error, fadd(value, 0.5)))
      : fadd(1, fmul(2, fsub(value, error)));
  }
  const power = f32FromBits((0x7f + exponent) << 23);
  if (exponent < 0 || exponent > 56) {
    let result = fadd(fsub(value, error), 1);
    result = exponent === 128
      ? fmul(fmul(result, 2), 2 ** 127)
      : fmul(result, power);
    return fsub(result, 1);
  }
  const inverse = f32FromBits((0x7f - exponent) << 23);
  return exponent < 23
    ? fmul(fadd(fsub(value, error), fsub(1, inverse)), power)
    : fmul(fadd(fsub(value, fadd(error, inverse)), 1), power);
}
