import {
  f32Bits,
  f32FromBits,
  fadd,
  fdiv,
  fmul,
  fromWords,
  fsub,
  highWord,
  lowWord,
} from "./bits.ts";

const LN2_HI = 6.93147180369123816490e-1;
const LN2_LO = 1.90821492927058770002e-10;
const LG1 = 6.666666666666735130e-1;
const LG2 = 3.999999999940941908e-1;
const LG3 = 2.857142874366239149e-1;
const LG4 = 2.222219843214978396e-1;
const LG5 = 1.818357216161805012e-1;
const LG6 = 1.531383769920937332e-1;
const LG7 = 1.479819860511658591e-1;

export function log(input: number): number {
  let value = input;
  let high = highWord(value);
  let low = lowWord(value);
  let exponent = 0;
  if (high < 0x0010_0000 || high >>> 31 !== 0) {
    if ((high & 0x7fff_ffff) === 0 && low === 0) return -1 / (value * value);
    if (high >>> 31 !== 0) return (value - value) / 0;
    exponent -= 54;
    value *= 2 ** 54;
    high = highWord(value);
    low = lowWord(value);
  } else if (high >= 0x7ff0_0000) return value;
  else if (high === 0x3ff0_0000 && low === 0) return 0;
  high = (high + 0x3ff0_0000 - 0x3fe6_a09e) >>> 0;
  exponent += (high >>> 20) - 0x3ff;
  high = (high & 0x000f_ffff) + 0x3fe6_a09e;
  value = fromWords(high, low);
  const fraction = value - 1;
  const halfSquare = 0.5 * fraction * fraction;
  const ratio = fraction / (2 + fraction);
  const square = ratio * ratio;
  const fourth = square * square;
  const first = fourth * (LG2 + fourth * (LG4 + fourth * LG6));
  const second = square *
    (LG1 + fourth * (LG3 + fourth * (LG5 + fourth * LG7)));
  const remainder = second + first;
  return ratio * (halfSquare + remainder) + exponent * LN2_LO - halfSquare +
    fraction + exponent * LN2_HI;
}

const FLN2_HI = Math.fround(6.9313812256e-1);
const FLN2_LO = Math.fround(9.0580006145e-6);
const FLG1 = Math.fround(0.66666662693);
const FLG2 = Math.fround(0.40000972152);
const FLG3 = Math.fround(0.28498786688);
const FLG4 = Math.fround(0.24279078841);

export function logf(input: number): number {
  let value = Math.fround(input);
  let bits = f32Bits(value);
  let exponent = 0;
  if (bits < 0x0080_0000 || bits >>> 31 !== 0) {
    if ((bits << 1) === 0) return fdiv(-1, fmul(value, value));
    if (bits >>> 31 !== 0) return fdiv(fsub(value, value), 0);
    exponent -= 25;
    value = fmul(value, 2 ** 25);
    bits = f32Bits(value);
  } else if (bits >= 0x7f80_0000) return value;
  else if (bits === 0x3f80_0000) return 0;
  bits = (bits + 0x3f80_0000 - 0x3f35_04f3) >>> 0;
  exponent += (bits >>> 23) - 0x7f;
  bits = (bits & 0x007f_ffff) + 0x3f35_04f3;
  value = f32FromBits(bits);
  const fraction = fsub(value, 1);
  const ratio = fdiv(fraction, fadd(2, fraction));
  const square = fmul(ratio, ratio);
  const fourth = fmul(square, square);
  const first = fmul(fourth, fadd(FLG2, fmul(fourth, FLG4)));
  const second = fmul(square, fadd(FLG1, fmul(fourth, FLG3)));
  const remainder = fadd(second, first);
  const halfSquare = fmul(fmul(0.5, fraction), fraction);
  const convertedExponent = Math.fround(exponent);
  let result = fmul(ratio, fadd(halfSquare, remainder));
  result = fadd(result, fmul(convertedExponent, FLN2_LO));
  result = fsub(result, halfSquare);
  result = fadd(result, fraction);
  return fadd(result, fmul(convertedExponent, FLN2_HI));
}

export function log1p(input: number): number {
  const inputHigh = highWord(input);
  let exponent = 1;
  let fraction = 0;
  let correction = 0;
  if (inputHigh < 0x3fda_827a || inputHigh >>> 31 !== 0) {
    if (inputHigh >= 0xbff0_0000) {
      if (input === -1) return input / 0;
      return (input - input) / 0;
    }
    if ((inputHigh << 1) >>> 0 < (0x3ca0_0000 << 1) >>> 0) return input;
    if (inputHigh <= 0xbfd2_bec4) {
      exponent = 0;
      fraction = input;
    }
  } else if (inputHigh >= 0x7ff0_0000) return input;
  if (exponent > 0) {
    const sum = 1 + input;
    const sumLow = lowWord(sum);
    let sumHigh = highWord(sum);
    let reducedHigh = (sumHigh + 0x3ff0_0000 - 0x3fe6_a09e) >>> 0;
    exponent = (reducedHigh >>> 20) - 0x3ff;
    if (exponent < 54) {
      correction = exponent >= 2 ? 1 - (sum - input) : input - (sum - 1);
      correction /= sum;
    }
    reducedHigh = (reducedHigh & 0x000f_ffff) + 0x3fe6_a09e;
    sumHigh = reducedHigh;
    fraction = fromWords(sumHigh, sumLow) - 1;
  }
  const halfSquare = 0.5 * fraction * fraction;
  const ratio = fraction / (2 + fraction);
  const square = ratio * ratio;
  const fourth = square * square;
  const first = fourth * (LG2 + fourth * (LG4 + fourth * LG6));
  const second = square *
    (LG1 + fourth * (LG3 + fourth * (LG5 + fourth * LG7)));
  const remainder = second + first;
  return ratio * (halfSquare + remainder) + (exponent * LN2_LO + correction) -
    halfSquare + fraction + exponent * LN2_HI;
}

export function log1pf(input: number): number {
  const value = Math.fround(input);
  const inputBits = f32Bits(value);
  let exponent = 1;
  let fraction = 0;
  let correction = 0;
  if (inputBits < 0x3ed4_13d0 || inputBits >>> 31 !== 0) {
    if (inputBits >= 0xbf80_0000) {
      if (value === -1) return fdiv(value, 0);
      return fdiv(fsub(value, value), 0);
    }
    if ((inputBits << 1) >>> 0 < (0x3380_0000 << 1) >>> 0) return value;
    if (inputBits <= 0xbe95_f619) {
      exponent = 0;
      fraction = value;
    }
  } else if (inputBits >= 0x7f80_0000) return value;
  if (exponent > 0) {
    const sum = fadd(1, value);
    const sumBits = f32Bits(sum);
    let reducedBits = (sumBits + 0x3f80_0000 - 0x3f35_04f3) >>> 0;
    exponent = (reducedBits >>> 23) - 0x7f;
    if (exponent < 25) {
      correction = exponent >= 2
        ? fsub(1, fsub(sum, value))
        : fsub(value, fsub(sum, 1));
      correction = fdiv(correction, sum);
    }
    reducedBits = (reducedBits & 0x007f_ffff) + 0x3f35_04f3;
    fraction = fsub(f32FromBits(reducedBits), 1);
  }
  const ratio = fdiv(fraction, fadd(2, fraction));
  const square = fmul(ratio, ratio);
  const fourth = fmul(square, square);
  const first = fmul(fourth, fadd(FLG2, fmul(fourth, FLG4)));
  const second = fmul(square, fadd(FLG1, fmul(fourth, FLG3)));
  const remainder = fadd(second, first);
  const halfSquare = fmul(fmul(0.5, fraction), fraction);
  const convertedExponent = Math.fround(exponent);
  let result = fmul(ratio, fadd(halfSquare, remainder));
  result = fadd(result, fadd(fmul(convertedExponent, FLN2_LO), correction));
  result = fsub(result, halfSquare);
  result = fadd(result, fraction);
  return fadd(result, fmul(convertedExponent, FLN2_HI));
}

/** The logarithm in another base, as `f64::log` computes it. */
export function logBase(value: number, base: number): number {
  return log(value) / log(base);
}

/** The logarithm in another base, as `f32::log` computes it. */
export function logBasef(value: number, base: number): number {
  return Math.fround(logf(value) / logf(base));
}
