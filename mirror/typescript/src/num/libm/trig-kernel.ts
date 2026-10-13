import { fromWords, highWord } from "./bits.ts";

export function kernelSin(x: number, y: number, iy: number): number {
  const z = x * x;
  const w = z * z;
  const r = 8.33333333332248946124e-3 +
    z * (-1.98412698298579493134e-4 + z * 2.75573137070700676789e-6) +
    z * w * (-2.50507602534068634195e-8 + z * 1.58969099521155010221e-10);
  const v = z * x;
  return iy === 0
    ? x + v * (-1.66666666666666324348e-1 + z * r)
    : x - ((z * (0.5 * y - v * r) - y) - v * -1.66666666666666324348e-1);
}

export function kernelCos(x: number, y: number): number {
  const z = x * x;
  const w2 = z * z;
  const r = z *
      (4.16666666666666019037e-2 +
        z * (-1.38888888888741095749e-3 + z * 2.48015872894767294178e-5)) +
    w2 * w2 *
      (-2.75573143513906633035e-7 +
        z * (2.08757232129817482790e-9 + z * -1.13596475577881948265e-11));
  const hz = 0.5 * z;
  const w = 1 - hz;
  return w + (((1 - w) - hz) + (z * r - x * y));
}

const T = [
  3.33333333333334091986e-1,
  1.33333333333201242699e-1,
  5.39682539762260521377e-2,
  2.18694882948595424599e-2,
  8.86323982359930005737e-3,
  3.59207910759131235356e-3,
  1.45620945432529025516e-3,
  5.88041240820264096874e-4,
  2.46463134818469906812e-4,
  7.817944429395570923e-5,
  7.14072491382608190305e-5,
  -1.85586374855275456654e-5,
  2.59073051863633712884e-5,
];

export function kernelTan(xInput: number, yInput: number, odd: number): number {
  let x = xInput;
  let y = yInput;
  const hx = highWord(x);
  const big = (hx & 0x7fffffff) >= 0x3fe59428;
  if (big) {
    if ((hx >>> 31) !== 0) {
      x = -x;
      y = -y;
    }
    x = (0.785398163397448278999 - x) + (3.06161699786838301793e-17 - y);
    y = 0;
  }
  const z = x * x;
  const w2 = z * z;
  const r0 = (T[1] ?? 0) +
    w2 *
      ((T[3] ?? 0) +
        w2 *
          ((T[5] ?? 0) +
            w2 * ((T[7] ?? 0) + w2 * ((T[9] ?? 0) + w2 * (T[11] ?? 0)))));
  const v0 = z *
    ((T[2] ?? 0) +
      w2 *
        ((T[4] ?? 0) +
          w2 *
            ((T[6] ?? 0) +
              w2 * ((T[8] ?? 0) + w2 * ((T[10] ?? 0) + w2 * (T[12] ?? 0))))));
  const s0 = z * x;
  const r = y + z * (s0 * (r0 + v0) + y) + s0 * (T[0] ?? 0);
  const w = x + r;
  if (big) {
    const s = 1 - 2 * odd;
    const v = s - 2 * (x + (r - w * w / (w + s)));
    return (hx >>> 31) !== 0 ? -v : v;
  }
  if (odd === 0) return w;
  const w0 = fromWords(highWord(w), 0);
  const v = r - (w0 - x);
  const a = -1 / w;
  const a0 = fromWords(highWord(a), 0);
  return a0 + a * (1 + a0 * w0 + a0 * v);
}

export function kernelSinf(x: number): number {
  const z = x * x, w = z * z;
  const r = -0.000198393348360966317347 + z * 0.0000027183114939898219064;
  const s = z * x;
  return Math.fround(
    (x + s * (-0.166666666416265235595 + z * 0.0083333293858894631756)) +
      s * w * r,
  );
}

export function kernelCosf(x: number): number {
  const z = x * x, w = z * z;
  return Math.fround(
    ((1 + z * -0.499999997251031003120) + w * 0.0416666233237390631894) +
      (w * z) * (-0.00138867637746099294692 + z * 0.0000243904487962774090654),
  );
}

export function kernelTanf(x: number, odd: boolean): number {
  const z = x * x;
  let r = 0.00297435743359967304927 + z * 0.00946564784943673166728;
  const t = 0.0533812378445670393523 + z * 0.0245283181166547278873;
  const w = z * z, s = z * x;
  const u = 0.333331395030791399758 + z * 0.133392002712976742718;
  r = (x + s * u) + (s * w) * (t + w * r);
  return Math.fround(odd ? -1 / r : r);
}
