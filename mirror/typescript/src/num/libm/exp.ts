import {
  f32Bits,
  fadd,
  fdiv,
  fmul,
  fsub,
  highWord,
  scalbn,
  scalbnf,
} from "./bits.ts";

const LN2_HI = 6.93147180369123816490e-1;
const LN2_LO = 1.90821492927058770002e-10;
const INV_LN2 = 1.44269504088896338700;
const P1 = 1.66666666666666019037e-1;
const P2 = -2.77777777770155933842e-3;
const P3 = 6.61375632143793436117e-5;
const P4 = -1.65339022054652515390e-6;
const P5 = 4.13813679705723846039e-8;

export function exp(input: number): number {
  let value = input;
  let magnitude = highWord(value) & 0x7fff_ffff;
  const negative = highWord(value) >>> 31;
  if (magnitude >= 0x4086_232b) {
    if (Number.isNaN(value)) return value;
    if (value > 709.782712893383973096) return value * 2 ** 1023;
    if (value < -745.13321910194110842) return 0;
  }
  let exponent: number;
  let highPart: number;
  let lowPart: number;
  if (magnitude > 0x3fd6_2e42) {
    exponent = magnitude >= 0x3ff0_a2b2
      ? Math.trunc(INV_LN2 * value + (negative ? -0.5 : 0.5))
      : 1 - negative - negative;
    highPart = value - exponent * LN2_HI;
    lowPart = exponent * LN2_LO;
    value = highPart - lowPart;
  } else if (magnitude > 0x3e30_0000) {
    exponent = 0;
    highPart = value;
    lowPart = 0;
  } else return 1 + value;
  const square = value * value;
  const correction = value -
    square * (P1 + square * (P2 + square * (P3 + square * (P4 + square * P5))));
  const result = 1 +
    (value * correction / (2 - correction) - lowPart + highPart);
  return exponent === 0 ? result : scalbn(result, exponent);
}

const FLN2_HI = Math.fround(6.9314575195e-1);
const FLN2_LO = Math.fround(1.4286067653e-6);
const FINV_LN2 = Math.fround(1.4426950216);
const FP1 = Math.fround(1.6666625440e-1);
const FP2 = Math.fround(-2.7667332906e-3);

export function expf(input: number): number {
  let value = Math.fround(input);
  let magnitude = f32Bits(value);
  const negative = magnitude >>> 31;
  magnitude &= 0x7fff_ffff;
  if (magnitude >= 0x42ae_ac50) {
    if (magnitude > 0x7f80_0000) return value;
    if (magnitude >= 0x42b1_7218 && !negative) return fmul(value, 2 ** 127);
    if (negative && magnitude >= 0x42cf_f1b5) return 0;
  }
  let exponent: number;
  let highPart: number;
  let lowPart: number;
  if (magnitude > 0x3eb1_7218) {
    exponent = magnitude > 0x3f85_1592
      ? Math.trunc(fadd(fmul(FINV_LN2, value), negative ? -0.5 : 0.5))
      : 1 - negative - negative;
    const converted = Math.fround(exponent);
    highPart = fsub(value, fmul(converted, FLN2_HI));
    lowPart = fmul(converted, FLN2_LO);
    value = fsub(highPart, lowPart);
  } else if (magnitude > 0x3900_0000) {
    exponent = 0;
    highPart = value;
    lowPart = 0;
  } else return fadd(1, value);
  const square = fmul(value, value);
  const correction = fsub(value, fmul(square, fadd(FP1, fmul(square, FP2))));
  let inner = fdiv(fmul(value, correction), fsub(2, correction));
  inner = fsub(inner, lowPart);
  inner = fadd(inner, highPart);
  const result = fadd(1, inner);
  return exponent === 0 ? result : scalbnf(result, exponent);
}
