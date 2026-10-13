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

const LG1 = 6.666666666666735130e-1;
const LG2 = 3.999999999940941908e-1;
const LG3 = 2.857142874366239149e-1;
const LG4 = 2.222219843214978396e-1;
const LG5 = 1.818357216161805012e-1;
const LG6 = 1.531383769920937332e-1;
const LG7 = 1.479819860511658591e-1;

function logBase(input: number, decimal: boolean): number {
  let value = input;
  let high = highWord(value);
  let low = lowWord(value);
  let exponent = 0;
  if (high < 0x0010_0000 || high >>> 31) {
    if ((high & 0x7fff_ffff) === 0 && low === 0) return -1 / (value * value);
    if (high >>> 31) return (value - value) / 0;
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
  let main = fraction - halfSquare;
  main = fromWords(highWord(main), 0);
  const tail = fraction - main - halfSquare + ratio * (halfSquare + remainder);
  if (!decimal) {
    let highResult = main * 1.44269504072144627571;
    let lowResult = (tail + main) * 1.67517131648865118353e-10 +
      tail * 1.44269504072144627571;
    const converted = exponent;
    const sum = converted + highResult;
    lowResult += (converted - sum) + highResult;
    highResult = sum;
    return lowResult + highResult;
  }
  let highResult = main * 4.34294481878168880939e-1;
  const converted = exponent;
  const exponentHigh = converted * 3.01029995663611771306e-1;
  let lowResult = converted * 3.69423907715893078616e-13 +
    (tail + main) * 2.50829467116452752298e-11 +
    tail * 4.34294481878168880939e-1;
  const sum = exponentHigh + highResult;
  lowResult += (exponentHigh - sum) + highResult;
  highResult = sum;
  return lowResult + highResult;
}

export function log2(value: number): number {
  return logBase(value, false);
}

export function log10(value: number): number {
  return logBase(value, true);
}

const FLG1 = Math.fround(0.66666662693);
const FLG2 = Math.fround(0.40000972152);
const FLG3 = Math.fround(0.28498786688);
const FLG4 = Math.fround(0.24279078841);

function logBasef(input: number, decimal: boolean): number {
  let value = Math.fround(input);
  let bits = f32Bits(value);
  let exponent = 0;
  if (bits < 0x0080_0000 || bits >>> 31) {
    if ((bits << 1) === 0) return fdiv(-1, fmul(value, value));
    if (bits >>> 31) return fdiv(fsub(value, value), 0);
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
  let main = fsub(fraction, halfSquare);
  main = f32FromBits(f32Bits(main) & 0xffff_f000);
  let tail = fsub(fsub(fraction, main), halfSquare);
  tail = fadd(tail, fmul(ratio, fadd(halfSquare, remainder)));
  const converted = Math.fround(exponent);
  if (!decimal) {
    let result = fmul(fadd(tail, main), Math.fround(-1.7605285393e-4));
    result = fadd(result, fmul(tail, Math.fround(1.4428710938)));
    result = fadd(result, fmul(main, Math.fround(1.4428710938)));
    return fadd(result, converted);
  }
  let result = fmul(converted, Math.fround(7.9034151668e-7));
  result = fadd(result, fmul(fadd(tail, main), Math.fround(-3.1689971365e-5)));
  result = fadd(result, fmul(tail, Math.fround(4.3432617188e-1)));
  result = fadd(result, fmul(main, Math.fround(4.3432617188e-1)));
  return fadd(result, fmul(converted, Math.fround(3.0102920532e-1)));
}

export function log2f(value: number): number {
  return logBasef(value, false);
}

export function log10f(value: number): number {
  return logBasef(value, true);
}
