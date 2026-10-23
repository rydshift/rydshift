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

const B1 = 709958130;
const B2 = 642849266;

export function cbrtf(input: number): number {
  const value = Math.fround(input);
  let bits = f32Bits(value);
  let magnitude = bits & 0x7fff_ffff;
  if (magnitude >= 0x7f80_0000) return fadd(value, value);
  if (magnitude < 0x0080_0000) {
    if (magnitude === 0) return value;
    bits = f32Bits(fmul(value, 2 ** 24));
    magnitude = bits & 0x7fff_ffff;
    magnitude = Math.floor(magnitude / 3) + B2;
  } else magnitude = Math.floor(magnitude / 3) + B1;
  bits = (bits & 0x8000_0000) | magnitude;
  let approximation = f32FromBits(bits);
  let cube = approximation * approximation * approximation;
  approximation = approximation * (value + value + cube) /
    (value + cube + cube);
  cube = approximation * approximation * approximation;
  approximation = approximation * (value + value + cube) /
    (value + cube + cube);
  return Math.fround(approximation);
}

const ESCALE1 = fromWords(0x3ff428a2, 0xf98d728b);
const ESCALE2 = fromWords(0x3ff965fe, 0xa53d6e3d);
const C0 = fromWords(0x3fe1b0ba, 0xbccfef9c);
const C1 = fromWords(0x3fe2c9a3, 0xe94d1da5);
const C2 = -fromWords(0x3fc4dc30, 0xb1a1ddba);
const C3 = fromWords(0x3f97a8d3, 0xe4ec9b07);

export function cbrt(x: number): number {
  let hx = highWord(x), lx = lowWord(x);
  const sign = hx >>> 31;
  let exponent = (hx >>> 20) & 0x7ff;
  const magnitudeHigh = hx & 0x7fffffff;
  if (exponent === 0x7ff || (magnitudeHigh === 0 && lx === 0)) return x + x;
  if (exponent === 0) {
    const scaled = x * 2 ** 54;
    hx = highWord(scaled);
    lx = lowWord(scaled);
    exponent = ((hx >>> 20) & 0x7ff) - 54;
  }
  const e = exponent + 3072;
  const et = Math.floor(e / 3), it = e % 3;
  const z = fromWords((0x3ff00000 | (hx & 0xfffff)) >>> 0, lx);
  const zz = fromWords(
    (((0x3ff + it) << 20) | (hx & 0xfffff) | (sign << 31)) >>> 0,
    lx,
  );
  const scale = it === 0 ? 1 : it === 1 ? ESCALE1 : ESCALE2;
  const signedScale = sign ? -scale : scale;
  const r = 1 / z;
  const scaleIndex = (it << 1) | sign;
  const rr = r *
    (scaleIndex === 0
      ? 1
      : scaleIndex === 1
      ? -1
      : scaleIndex === 2
      ? 0.5
      : scaleIndex === 3
      ? -0.5
      : scaleIndex === 4
      ? 0.25
      : -0.25);
  const z2 = z * z;
  let y = (C0 + z * C1) + z2 * (C2 + z * C3);
  let y2 = y * y;
  let h = y2 * (y * r) - 1;
  y -= (h * y) *
    (fromWords(0x3fd55555, 0x55555555) - fromWords(0x3fcc71c7, 0x1c71c71c) * h);
  y *= signedScale;
  y2 = y * y;
  // `y` is near the cube root of `zz`, within 2^2 of 1, where a product's error is exact.
  let y2l = productError(y, y, y2);
  let y3 = y2 * y;
  let y3l = productError(y, y2, y3) + y * y2l;
  h = ((y3 - zz) + y3l) * rr;
  let dy = h * (y * fromWords(0x3fd55555, 0x55555555));
  let y1 = y - dy;
  dy = (y - y1) - dy;
  let ady = Math.abs(dy);
  let ady0 = Math.abs(ady - 2 ** -53);
  let ady1 = Math.abs(ady - (2 ** -52 + 2 ** -53));
  if (ady0 < 2 ** -75 || ady1 < 2 ** -75) {
    y2 = y1 * y1;
    y2l = productError(y1, y1, y2);
    y3 = y2 * y1;
    y3l = productError(y1, y2, y3) + y1 * y2l;
    h = ((y3 - zz) + y3l) * rr;
    dy = h * (y1 * fromWords(0x3fd55555, 0x55555555));
    y = y1 - dy;
    dy = (y1 - y) - dy;
    y1 = y;
    ady = Math.abs(dy);
    ady0 = Math.abs(ady - 2 ** -53);
    ady1 = Math.abs(ady - (2 ** -52 + 2 ** -53));
    if (ady0 < 2 ** -98 || ady1 < 2 ** -98) {
      const azz = Math.abs(zz);
      if (azz === fromWords(0x4009b782, 0x23aa307c)) {
        y1 = (sign ? -1 : 1) * fromWords(0x3ff79d15, 0xd0e8d59c);
      }
      if (azz === fromWords(0x401a202b, 0xfc89ddff)) {
        y1 = (sign ? -1 : 1) * fromWords(0x3ffde87a, 0xa837820f);
      }
    }
  }
  let rh = highWord(y1), rl = lowWord(y1);
  rh = (rh + ((et - 1365) << 20)) >>> 0;
  const shiftedHigh = ((rh << 30) | (rl >>> 2)) >>> 0;
  const shiftedLow = (rl << 30) >>> 0;
  const nearZero = shiftedHigh === 0 && shiftedLow <= 0x40000000;
  const nearOnes = shiftedHigh === 0xffffffff &&
    ((~shiftedLow) >>> 0) <= 0x40000000;
  if (nearZero || nearOnes) {
    const probeLow0 = lowWord(y1), probeLow = (probeLow0 + (164 << 15)) >>> 0;
    const probeHigh = (highWord(y1) + (probeLow < probeLow0 ? 1 : 0)) >>> 0;
    const roundedProbe = fromWords(probeHigh, probeLow & 0xffff0000);
    if (Math.abs((roundedProbe - y1) - dy) < 2 ** -60 || Math.abs(zz) === 1) {
      const oldLow = rl;
      rl = (rl + (1 << 15)) >>> 0;
      if (rl < oldLow) rh = (rh + 1) >>> 0;
      rl &= 0xffff0000;
    }
  }
  return fromWords(rh, rl);
}
