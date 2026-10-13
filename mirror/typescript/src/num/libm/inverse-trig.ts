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

const PIO2_HI = 1.570796326794896558;
const PIO2_LO = 6.12323399573676603587e-17;
const PS0 = 1.66666666666666657415e-1;
const PS1 = -3.25565818622400915405e-1;
const PS2 = 2.01212532134862925881e-1;
const PS3 = -4.00555345006794114027e-2;
const PS4 = 7.91534994289814532176e-4;
const PS5 = 3.47933107596021167570e-5;
const QS1 = -2.40339491173441421878;
const QS2 = 2.02094576023350569471;
const QS3 = -6.88283971605453293030e-1;
const QS4 = 7.70381505559019352791e-2;

function ratio(value: number): number {
  const numerator = value *
    (PS0 +
      value *
        (PS1 + value * (PS2 + value * (PS3 + value * (PS4 + value * PS5)))));
  const denominator = 1 +
    value * (QS1 + value * (QS2 + value * (QS3 + value * QS4)));
  return numerator / denominator;
}

export function asin(input: number): number {
  let value = input;
  const high = highWord(value);
  const magnitude = high & 0x7fff_ffff;
  if (magnitude >= 0x3ff0_0000) {
    if ((((magnitude - 0x3ff0_0000) >>> 0) | lowWord(value)) === 0) {
      return value * PIO2_HI + 2 ** -120;
    }
    return 0 / (value - value);
  }
  if (magnitude < 0x3fe0_0000) {
    if (magnitude >= 0x0010_0000 && magnitude < 0x3e50_0000) return value;
    return value + value * ratio(value * value);
  }
  const reduced = (1 - Math.abs(value)) * 0.5;
  const root = Math.sqrt(reduced);
  const correction = ratio(reduced);
  if (magnitude >= 0x3fef_3333) {
    value = PIO2_HI - (2 * (root + root * correction) - PIO2_LO);
  } else {
    const truncated = fromWords(highWord(root), 0);
    const tail = (reduced - truncated * truncated) / (root + truncated);
    value = 0.5 * PIO2_HI -
      (2 * root * correction - (PIO2_LO - 2 * tail) -
        (0.5 * PIO2_HI - 2 * truncated));
  }
  return high >>> 31 ? -value : value;
}

export function acos(value: number): number {
  const high = highWord(value);
  const magnitude = high & 0x7fff_ffff;
  if (magnitude >= 0x3ff0_0000) {
    if ((((magnitude - 0x3ff0_0000) >>> 0) | lowWord(value)) === 0) {
      return high >>> 31 ? 2 * PIO2_HI + 2 ** -120 : 0;
    }
    return 0 / (value - value);
  }
  if (magnitude < 0x3fe0_0000) {
    if (magnitude <= 0x3c60_0000) return PIO2_HI + 2 ** -120;
    return PIO2_HI - (value - (PIO2_LO - value * ratio(value * value)));
  }
  if (high >>> 31) {
    const reduced = (1 + value) * 0.5;
    const root = Math.sqrt(reduced);
    const correction = ratio(reduced) * root - PIO2_LO;
    return 2 * (PIO2_HI - (root + correction));
  }
  const reduced = (1 - value) * 0.5;
  const root = Math.sqrt(reduced);
  const truncated = fromWords(highWord(root), 0);
  const tail = (reduced - truncated * truncated) / (root + truncated);
  return 2 * (truncated + (ratio(reduced) * root + tail));
}

const FPS0 = Math.fround(1.6666586697e-1);
const FPS1 = Math.fround(-4.2743422091e-2);
const FPS2 = Math.fround(-8.6563630030e-3);
const FQS1 = Math.fround(-7.0662963390e-1);
const FPIO2_HI = Math.fround(1.5707962513);
const FPIO2_LO = Math.fround(7.5497894159e-8);

function ratiof(value: number): number {
  const numerator = fmul(
    value,
    fadd(FPS0, fmul(value, fadd(FPS1, fmul(value, FPS2)))),
  );
  return fdiv(numerator, fadd(1, fmul(value, FQS1)));
}

export function asinf(input: number): number {
  let value = Math.fround(input);
  const bits = f32Bits(value);
  const magnitude = bits & 0x7fff_ffff;
  if (magnitude >= 0x3f80_0000) {
    if (magnitude === 0x3f80_0000) {
      return Math.fround(value * PIO2_HI + 2 ** -120);
    }
    return fdiv(0, fsub(value, value));
  }
  if (magnitude < 0x3f00_0000) {
    if (magnitude >= 0x0080_0000 && magnitude < 0x3980_0000) return value;
    return fadd(value, fmul(value, ratiof(fmul(value, value))));
  }
  const reduced = fmul(fsub(1, Math.abs(value)), 0.5);
  const root = Math.sqrt(reduced);
  value = Math.fround(PIO2_HI - 2 * (root + root * ratiof(reduced)));
  return bits >>> 31 ? -value : value;
}

export function acosf(input: number): number {
  const value = Math.fround(input);
  let bits = f32Bits(value);
  const magnitude = bits & 0x7fff_ffff;
  if (magnitude >= 0x3f80_0000) {
    if (magnitude === 0x3f80_0000) {
      return bits >>> 31 ? fadd(fmul(2, FPIO2_HI), 2 ** -120) : 0;
    }
    return fdiv(0, fsub(value, value));
  }
  if (magnitude < 0x3f00_0000) {
    if (magnitude <= 0x3280_0000) return fadd(FPIO2_HI, 2 ** -120);
    return fsub(
      FPIO2_HI,
      fsub(value, fsub(FPIO2_LO, fmul(value, ratiof(fmul(value, value))))),
    );
  }
  if (bits >>> 31) {
    const reduced = fmul(fadd(1, value), 0.5);
    const root = Math.fround(Math.sqrt(reduced));
    const correction = fsub(fmul(ratiof(reduced), root), FPIO2_LO);
    return fmul(2, fsub(FPIO2_HI, fadd(root, correction)));
  }
  const reduced = fmul(fsub(1, value), 0.5);
  const root = Math.fround(Math.sqrt(reduced));
  bits = f32Bits(root);
  const truncated = f32FromBits(bits & 0xffff_f000);
  const tail = fdiv(
    fsub(reduced, fmul(truncated, truncated)),
    fadd(root, truncated),
  );
  return fmul(2, fadd(truncated, fadd(fmul(ratiof(reduced), root), tail)));
}
