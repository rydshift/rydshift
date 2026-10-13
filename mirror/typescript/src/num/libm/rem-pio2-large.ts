import { scalbn } from "./bits.ts";

// 24-bit limbs of 2/pi. Binary64 needs only the first 48 limbs.
const IPIO2 = new Int32Array([
  0xa2f983,
  0x6e4e44,
  0x1529fc,
  0x2757d1,
  0xf534dd,
  0xc0db62,
  0x95993c,
  0x439041,
  0xfe5163,
  0xabdebb,
  0xc561b7,
  0x246e3a,
  0x424dd2,
  0xe00649,
  0x2eea09,
  0xd1921c,
  0xfe1deb,
  0x1cb129,
  0xa73ee8,
  0x8235f5,
  0x2ebb44,
  0x84e99c,
  0x7026b4,
  0x5f7e41,
  0x3991d6,
  0x398353,
  0x39f49c,
  0x845f8b,
  0xbdf928,
  0x3b1ff8,
  0x97ffde,
  0x05980f,
  0xef2f11,
  0x8b5a0a,
  0x6d1f6d,
  0x367ecf,
  0x27cb09,
  0xb74f46,
  0x3f669e,
  0x5fea2d,
  0x7527ba,
  0xc7ebe5,
  0xf17b3d,
  0x0739f7,
  0x8a5292,
  0xea6bfb,
  0x5fb11f,
  0x8d5d08,
  0x560330,
  0x46fc7b,
  0x6babf0,
  0xcfbc20,
  0x9af436,
  0x1da9e3,
  0x91615e,
  0xe61b08,
  0x659985,
  0x5f14a0,
  0x68408d,
  0xffd880,
  0x4d7327,
  0x310606,
  0x1556ca,
  0x73a8c9,
  0x60e27b,
  0xc08c6b,
]);
const PIO2 = new Float64Array([
  1.57079625129699707031e0,
  7.54978941586159635335e-8,
  5.39030252995776476554e-15,
  3.28200341580791294123e-22,
  1.27065575308067607349e-29,
  1.22933308981111328932e-36,
  2.73370053816464559624e-44,
  2.16741683877804819444e-51,
]);
const F = new Float64Array(20);
const FQ = new Float64Array(20);
const Q = new Float64Array(20);
const IQ = new Int32Array(20);

/** Payne-Hanek reduction, directly ported from compiler-builtins rem_pio2_large. */
export function remPio2Large(
  x0: number,
  x1: number,
  x2: number,
  nx: number,
  e0: number,
  prec: number,
  y: Float64Array,
): number {
  const jk = prec === 0 ? 3 : prec === 3 ? 6 : 4;
  const jp = jk;
  const jx = nx - 1;
  let jv = Math.trunc((e0 - 3) / 24);
  if (jv < 0) jv = 0;
  let q0 = e0 - 24 * (jv + 1);
  let source = jv - jx;
  const m = jx + jk;
  for (let i = 0; i <= m; i++, source++) {
    F[i] = source < 0 ? 0 : (IPIO2[source] ?? 0);
  }
  for (let i = 0; i <= jk; i++) {
    let fw = 0;
    if (jx >= 0) fw += x0 * (F[jx + i] ?? 0);
    if (jx >= 1) fw += x1 * (F[jx + i - 1] ?? 0);
    if (jx >= 2) fw += x2 * (F[jx + i - 2] ?? 0);
    Q[i] = fw;
  }
  let jz = jk;
  let z = 0;
  let n = 0;
  let ih = 0;
  recompute: for (;;) {
    z = Q[jz] ?? 0;
    let ii = 0;
    for (let j = jz; j >= 1; j--) {
      const fw = Math.trunc(2 ** -24 * z);
      IQ[ii++] = Math.trunc(z - 2 ** 24 * fw);
      z = (Q[j - 1] ?? 0) + fw;
    }
    z = scalbn(z, q0);
    z -= 8 * Math.floor(z * 0.125);
    n = Math.trunc(z);
    z -= n;
    ih = 0;
    if (q0 > 0) {
      const i = (IQ[jz - 1] ?? 0) >> (24 - q0);
      n += i;
      IQ[jz - 1] = (IQ[jz - 1] ?? 0) - (i << (24 - q0));
      ih = (IQ[jz - 1] ?? 0) >> (23 - q0);
    } else if (q0 === 0) ih = (IQ[jz - 1] ?? 0) >> 23;
    else if (z >= 0.5) ih = 2;
    if (ih > 0) {
      n++;
      let carry = 0;
      for (let i = 0; i < jz; i++) {
        const limb = IQ[i] ?? 0;
        if (carry === 0) {
          if (limb !== 0) {
            carry = 1;
            IQ[i] = 0x1000000 - limb;
          }
        } else IQ[i] = 0xffffff - limb;
      }
      if (q0 === 1) IQ[jz - 1] = (IQ[jz - 1] ?? 0) & 0x7fffff;
      else if (q0 === 2) IQ[jz - 1] = (IQ[jz - 1] ?? 0) & 0x3fffff;
      if (ih === 2) {
        z = 1 - z;
        if (carry !== 0) z -= scalbn(1, q0);
      }
    }
    if (z === 0) {
      let nonzero = 0;
      for (let i = jk; i <= jz - 1; i++) nonzero |= IQ[i] ?? 0;
      if (nonzero === 0) {
        let k = 1;
        while (IQ[jk - k] === 0) k++;
        for (let i = jz + 1; i <= jz + k; i++) {
          F[jx + i] = IPIO2[jv + i] ?? 0;
          let fw = 0;
          if (jx >= 0) fw += x0 * (F[jx + i] ?? 0);
          if (jx >= 1) fw += x1 * (F[jx + i - 1] ?? 0);
          if (jx >= 2) fw += x2 * (F[jx + i - 2] ?? 0);
          Q[i] = fw;
        }
        jz += k;
        continue recompute;
      }
    }
    break;
  }
  if (z === 0) {
    jz--;
    q0 -= 24;
    while (IQ[jz] === 0) {
      jz--;
      q0 -= 24;
    }
  } else {
    z = scalbn(z, -q0);
    if (z >= 2 ** 24) {
      const fw = Math.trunc(2 ** -24 * z);
      IQ[jz] = Math.trunc(z - 2 ** 24 * fw);
      jz++;
      q0 += 24;
      IQ[jz] = fw;
    } else IQ[jz] = Math.trunc(z);
  }
  let fw = scalbn(1, q0);
  for (let i = jz; i >= 0; i--) {
    Q[i] = fw * (IQ[i] ?? 0);
    fw *= 2 ** -24;
  }
  for (let i = jz; i >= 0; i--) {
    fw = 0;
    for (let k = 0; k <= jp && k <= jz - i; k++) {
      fw += (PIO2[k] ?? 0) * (Q[i + k] ?? 0);
    }
    FQ[jz - i] = fw;
  }
  fw = 0;
  for (let i = jz; i >= 0; i--) fw += FQ[i] ?? 0;
  y[0] = ih === 0 ? fw : -fw;
  if (prec !== 0) {
    fw = (FQ[0] ?? 0) - fw;
    for (let i = 1; i <= jz; i++) fw += FQ[i] ?? 0;
    y[1] = ih === 0 ? fw : -fw;
  }
  return n & 7;
}
