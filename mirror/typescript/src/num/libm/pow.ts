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
  scalbn,
  scalbnf,
  withHighWord,
} from "./bits.ts";

const DP_H = 5.84962487220764160156e-1, DP_L = 1.35003920212974897128e-8;
const L1 = 5.99999999999994648725e-1, L2 = 4.28571428578550184252e-1;
const L3 = 3.33333329818377432918e-1, L4 = 2.72728123808534006489e-1;
const L5 = 2.30660745775561754067e-1, L6 = 2.06975017800338417784e-1;
const P1 = 1.66666666666666019037e-1, P2 = -2.77777777770155933842e-3;
const P3 = 6.61375632143793436117e-5, P4 = -1.65339022054652515390e-6;
const P5 = 4.13813679705723846039e-8, LG2 = 6.93147180559945286227e-1;
const LG2_H = 6.93147182464599609375e-1, LG2_L = -1.90465429995776804525e-9;
const CP = 9.61796693925975554329e-1, CP_H = 9.61796700954437255859e-1;
const CP_L = -7.02846165095275826516e-9, IVLN2 = 1.442695040888963387;
const IVLN2_H = 1.44269502162933349609, IVLN2_L = 1.92596299112661746887e-8;

export function pow(x: number, y: number): number {
  const hx = highWord(x) | 0,
    lx = lowWord(x),
    hy = highWord(y) | 0,
    ly = lowWord(y);
  let ix = hx & 0x7fffffff, iy = hy & 0x7fffffff;
  if ((iy | ly) === 0) return 1;
  if (hx === 0x3ff00000 && lx === 0) return 1;
  if (
    ix > 0x7ff00000 || (ix === 0x7ff00000 && lx !== 0) || iy > 0x7ff00000 ||
    (iy === 0x7ff00000 && ly !== 0)
  ) return x + y;
  let yisint = 0;
  if (hx < 0) {
    if (iy >= 0x43400000) yisint = 2;
    else if (iy >= 0x3ff00000) {
      const k = (iy >>> 20) - 0x3ff;
      if (k > 20) {
        const shift = 52 - k, j = ly >>> shift;
        if ((j << shift) >>> 0 === ly) yisint = 2 - (j & 1);
      } else if (ly === 0) {
        const shift = 20 - k, j = iy >>> shift;
        if ((j << shift) === iy) yisint = 2 - (j & 1);
      }
    }
  }
  if (ly === 0) {
    if (iy === 0x7ff00000) {
      if (((ix - 0x3ff00000) | lx) === 0) return 1;
      if (ix >= 0x3ff00000) return hy >= 0 ? y : 0;
      return hy >= 0 ? 0 : -y;
    }
    if (iy === 0x3ff00000) return hy >= 0 ? x : 1 / x;
    if (hy === 0x40000000) return x * x;
    if (hy === 0x3fe00000 && hx >= 0) return Math.sqrt(x);
  }
  let ax = Math.abs(x);
  if (lx === 0 && (ix === 0x7ff00000 || ix === 0 || ix === 0x3ff00000)) {
    let z = hy < 0 ? 1 / ax : ax;
    if (hx < 0) {
      if (((ix - 0x3ff00000) | yisint) === 0) z = (z - z) / (z - z);
      else if (yisint === 1) z = -z;
    }
    return z;
  }
  let sign = 1;
  if (hx < 0) {
    if (yisint === 0) return (x - x) / (x - x);
    if (yisint === 1) sign = -1;
  }
  let t1: number, t2: number;
  if (iy > 0x41e00000) {
    if (iy > 0x43f00000) {
      if (ix <= 0x3fefffff) return hy < 0 ? Infinity : 0;
      if (ix >= 0x3ff00000) return hy > 0 ? Infinity : 0;
    }
    if (ix < 0x3fefffff) return hy < 0 ? sign * Infinity : sign * 0;
    if (ix > 0x3ff00000) return hy > 0 ? sign * Infinity : sign * 0;
    const t = ax - 1;
    const w = t * t * (0.5 - t * (0.3333333333333333333333 - t * 0.25));
    const u = IVLN2_H * t, v = t * IVLN2_L - w * IVLN2;
    t1 = fromWords(highWord(u + v), 0);
    t2 = v - (t1 - u);
  } else {
    let n = 0;
    if (ix < 0x00100000) {
      ax *= 2 ** 53;
      n -= 53;
      ix = highWord(ax) | 0;
    }
    n += (ix >> 20) - 0x3ff;
    const j = ix & 0xfffff;
    ix = j | 0x3ff00000;
    let k: number;
    if (j <= 0x3988e) k = 0;
    else if (j < 0xbb67a) k = 1;
    else {
      k = 0;
      n++;
      ix -= 0x00100000;
    }
    ax = withHighWord(ax, ix);
    const bp = k === 0 ? 1 : 1.5, u = ax - bp, v = 1 / (ax + bp), ss = u * v;
    const sh = fromWords(highWord(ss), 0);
    const th = fromWords(((ix >>> 1) | 0x20000000) + 0x00080000 + (k << 18), 0);
    const tl = ax - (th - bp), sl = v * ((u - sh * th) - sh * tl);
    let s2 = ss * ss;
    let r = s2 * s2 *
      (L1 + s2 * (L2 + s2 * (L3 + s2 * (L4 + s2 * (L5 + s2 * L6)))));
    r += sl * (sh + ss);
    s2 = sh * sh;
    const th2 = fromWords(highWord(3 + s2 + r), 0), tl2 = r - ((th2 - 3) - s2);
    const uu = sh * th2, vv = sl * th2 + tl2 * ss;
    const ph = fromWords(highWord(uu + vv), 0), pl = vv - (ph - uu);
    const zh = CP_H * ph, zl = CP_L * ph + pl * CP + (k === 0 ? 0 : DP_L);
    const nt = n;
    t1 = fromWords(highWord(((zh + zl) + (k === 0 ? 0 : DP_H)) + nt), 0);
    t2 = zl - (((t1 - nt) - (k === 0 ? 0 : DP_H)) - zh);
  }
  const y1 = fromWords(highWord(y), 0);
  const pl = (y - y1) * t1 + y * t2;
  let ph = y1 * t1;
  const product = pl + ph;
  let j = highWord(product) | 0;
  const low = lowWord(product) | 0;
  if (j >= 0x40900000) {
    if (
      ((j - 0x40900000) | low) !== 0 ||
      pl + 8.0085662595372944372e-17 > product - ph
    ) return sign * Infinity;
  } else if ((j & 0x7fffffff) >= 0x4090cc00) {
    if ((((j >>> 0) - 0xc090cc00) | (low >>> 0)) !== 0 || pl <= product - ph) {
      return sign * 0;
    }
  }
  let i = j & 0x7fffffff, k = (i >> 20) - 0x3ff, n = 0;
  if (i > 0x3fe00000) {
    n = j + (0x00100000 >> (k + 1));
    k = ((n & 0x7fffffff) >> 20) - 0x3ff;
    const t = fromWords((n & ~(0x000fffff >> k)) >>> 0, 0);
    n = ((n & 0xfffff) | 0x100000) >> (20 - k);
    if (j < 0) n = -n;
    ph -= t;
  }
  const t = fromWords(highWord(pl + ph), 0), u = t * LG2_H;
  const v = (pl - (t - ph)) * LG2 + t * LG2_L;
  let z = u + v;
  const w = v - (z - u), square = z * z;
  const q = z -
    square * (P1 + square * (P2 + square * (P3 + square * (P4 + square * P5))));
  const r = z * q / (q - 2) - (w + z * w);
  z = 1 - (r - z);
  j = (highWord(z) | 0) + (n << 20);
  z = (j >> 20) <= 0 ? scalbn(z, n) : withHighWord(z, j);
  return sign * z;
}

const F = Math.fround;
const FL1 = F(6.0000002384e-1),
  FL2 = F(4.2857143283e-1),
  FL3 = F(3.3333334327e-1);
const FL4 = F(2.7272811532e-1),
  FL5 = F(2.3066075146e-1),
  FL6 = F(2.0697501302e-1);
const FP1 = F(1.6666667163e-1),
  FP2 = F(-2.777777845e-3),
  FP3 = F(6.613755977e-5);
const FP4 = F(-1.6533901999e-6), FP5 = F(4.1381369442e-8);
const FLG2 = F(6.9314718246e-1),
  FLG2H = F(6.93145752e-1),
  FLG2L = F(1.42860654e-6);
const FCP = F(9.6179670095e-1),
  FCPH = F(9.619140625e-1),
  FCPL = F(-1.1736857402e-4);
const FIV = F(1.4426950216), FIVH = F(1.4426879883), FIVL = F(7.0526075433e-6);

export function powf(xInput: number, yInput: number): number {
  const x = F(xInput), y = F(yInput), hx = f32Bits(x) | 0, hy = f32Bits(y) | 0;
  let ix = hx & 0x7fffffff;
  const iy = hy & 0x7fffffff;
  if (iy === 0 || hx === 0x3f800000) return 1;
  if (ix > 0x7f800000 || iy > 0x7f800000) return fadd(x, y);
  let yisint = 0;
  if (hx < 0) {
    if (iy >= 0x4b800000) yisint = 2;
    else if (iy >= 0x3f800000) {
      const k = (iy >>> 23) - 0x7f, j = iy >>> (23 - k);
      if ((j << (23 - k)) === iy) yisint = 2 - (j & 1);
    }
  }
  if (iy === 0x7f800000) {
    if (ix === 0x3f800000) return 1;
    if (ix > 0x3f800000) return hy >= 0 ? y : 0;
    return hy >= 0 ? 0 : -y;
  }
  if (iy === 0x3f800000) return hy >= 0 ? x : fdiv(1, x);
  if (hy === 0x40000000) return fmul(x, x);
  if (hy === 0x3f000000 && hx >= 0) return F(Math.sqrt(x));
  let ax = Math.abs(x);
  if (ix === 0x7f800000 || ix === 0 || ix === 0x3f800000) {
    let z = hy < 0 ? fdiv(1, ax) : ax;
    if (hx < 0) {
      if (((ix - 0x3f800000) | yisint) === 0) z = fdiv(fsub(z, z), fsub(z, z));
      else if (yisint === 1) z = -z;
    }
    return z;
  }
  let sign = 1;
  if (hx < 0) {
    if (yisint === 0) return fdiv(fsub(x, x), fsub(x, x));
    if (yisint === 1) sign = -1;
  }
  let t1: number, t2: number;
  if (iy > 0x4d000000) {
    if (ix < 0x3f7ffff8) return hy < 0 ? sign * Infinity : sign * 0;
    if (ix > 0x3f800007) return hy > 0 ? sign * Infinity : sign * 0;
    const t = fsub(ax, 1);
    const w = fmul(
      fmul(t, t),
      fsub(0.5, fmul(t, fsub(F(0.333333333333), fmul(t, 0.25)))),
    );
    const u = fmul(FIVH, t), v = fsub(fmul(t, FIVL), fmul(w, FIV));
    t1 = fadd(u, v);
    t1 = f32FromBits(f32Bits(t1) & 0xfffff000);
    t2 = fsub(v, fsub(t1, u));
  } else {
    let n = 0;
    if (ix < 0x00800000) {
      ax = fmul(ax, 2 ** 24);
      n -= 24;
      ix = f32Bits(ax) | 0;
    }
    n += (ix >> 23) - 0x7f;
    const j = ix & 0x7fffff;
    ix = j | 0x3f800000;
    let k: number;
    if (j <= 0x1cc471) k = 0;
    else if (j < 0x5db3d7) k = 1;
    else {
      k = 0;
      n++;
      ix -= 0x00800000;
    }
    ax = f32FromBits(ix);
    const bp = k === 0 ? 1 : 1.5,
      u = fsub(ax, bp),
      v = fdiv(1, fadd(ax, bp)),
      ss = fmul(u, v);
    const sh = f32FromBits(f32Bits(ss) & 0xfffff000);
    const th = f32FromBits(
      (((ix >>> 1) & 0xfffff000) | 0x20000000) + 0x00400000 + (k << 21),
    );
    const tl = fsub(ax, fsub(th, bp)),
      sl = fmul(v, fsub(fsub(u, fmul(sh, th)), fmul(sh, tl)));
    let s2 = fmul(ss, ss);
    let r = fmul(
      fmul(s2, s2),
      fadd(
        FL1,
        fmul(
          s2,
          fadd(
            FL2,
            fmul(
              s2,
              fadd(
                FL3,
                fmul(s2, fadd(FL4, fmul(s2, fadd(FL5, fmul(s2, FL6))))),
              ),
            ),
          ),
        ),
      ),
    );
    r = fadd(r, fmul(sl, fadd(sh, ss)));
    s2 = fmul(sh, sh);
    const th2 = f32FromBits(f32Bits(fadd(fadd(3, s2), r)) & 0xfffff000);
    const tl2 = fsub(r, fsub(fsub(th2, 3), s2));
    const uu = fmul(sh, th2), vv = fadd(fmul(sl, th2), fmul(tl2, ss));
    let ph = fadd(uu, vv);
    ph = f32FromBits(f32Bits(ph) & 0xfffff000);
    const pl = fsub(vv, fsub(ph, uu)), zh = fmul(FCPH, ph);
    const zl = fadd(
      fadd(fmul(FCPL, ph), fmul(pl, FCP)),
      k === 0 ? 0 : F(1.56322085e-6),
    );
    t1 = fadd(fadd(fadd(zh, zl), k === 0 ? 0 : F(5.84960938e-1)), n);
    t1 = f32FromBits(f32Bits(t1) & 0xfffff000);
    t2 = fsub(zl, fsub(fsub(fsub(t1, n), k === 0 ? 0 : F(5.84960938e-1)), zh));
  }
  const y1 = f32FromBits(f32Bits(y) & 0xfffff000);
  let pl = fadd(fmul(fsub(y, y1), t1), fmul(y, t2));
  let ph = fmul(y1, t1), z = fadd(pl, ph);
  let j = f32Bits(z) | 0;
  if (
    j > 0x43000000 ||
    (j === 0x43000000 && fadd(pl, F(4.2995665694e-8)) > fsub(z, ph))
  ) return sign * Infinity;
  if (
    (j & 0x7fffffff) > 0x43160000 ||
    ((j >>> 0) === 0xc3160000 && pl <= fsub(z, ph))
  ) return sign * 0;
  let i = j & 0x7fffffff, k = (i >> 23) - 0x7f, n = 0;
  if (i > 0x3f000000) {
    n = j + (0x00800000 >> (k + 1));
    k = ((n & 0x7fffffff) >> 23) - 0x7f;
    const t = f32FromBits(n & ~(0x007fffff >> k));
    n = ((n & 0x7fffff) | 0x00800000) >> (23 - k);
    if (j < 0) n = -n;
    ph = fsub(ph, t);
  }
  let t = fadd(pl, ph);
  t = f32FromBits(f32Bits(t) & 0xffff8000);
  const u = fmul(t, FLG2H),
    v = fadd(fmul(fsub(pl, fsub(t, ph)), FLG2), fmul(t, FLG2L));
  z = fadd(u, v);
  const w = fsub(v, fsub(z, u)), square = fmul(z, z);
  const q = fsub(
    z,
    fmul(
      square,
      fadd(
        FP1,
        fmul(
          square,
          fadd(
            FP2,
            fmul(square, fadd(FP3, fmul(square, fadd(FP4, fmul(square, FP5))))),
          ),
        ),
      ),
    ),
  );
  const r = fsub(fdiv(fmul(z, q), fsub(q, 2)), fadd(w, fmul(z, w)));
  z = fsub(1, fsub(r, z));
  j = (f32Bits(z) | 0) + (n << 23);
  z = (j >> 23) <= 0 ? scalbnf(z, n) : f32FromBits(j);
  return fmul(sign, z);
}
