import { atan, atan2, atan2f, atanf } from "./atan.ts";
import {
  acosh,
  acoshf,
  asinh,
  asinhf,
  atanh,
  atanhf,
} from "./inverse-hyperbolic.ts";
import { log, log1p, log1pf, logBase, logBasef, logf } from "./log.ts";
import { powi, powif } from "./powi.ts";
import { cbrt, cbrtf } from "./cbrt.ts";
import { hypot, hypotf } from "./hypot.ts";
import { exp, expf } from "./exp.ts";
import { expm1, expm1f } from "./exp-m1.ts";
import { cosh, coshf, sinh, sinhf, tanh, tanhf } from "./hyperbolic.ts";
import { acos, acosf, asin, asinf } from "./inverse-trig.ts";
import { log10, log10f, log2, log2f } from "./log-base.ts";
import { exp2, exp2f } from "./exp2.ts";
import { fma, fmaf } from "./fma.ts";
import { cos, cosf, sin, sincos, sincosf, sinf, tan, tanf } from "./trig.ts";
import { pow, powf } from "./pow.ts";

export interface FloatMath {
  readonly sin: (value: number) => number;
  readonly cos: (value: number) => number;
  readonly tan: (value: number) => number;
  readonly asin: (value: number) => number;
  readonly acos: (value: number) => number;
  readonly atan: (value: number) => number;
  readonly atan2: (value: number, other: number) => number;
  readonly sinCos: (value: number) => [number, number];
  readonly sinh: (value: number) => number;
  readonly cosh: (value: number) => number;
  readonly tanh: (value: number) => number;
  readonly asinh: (value: number) => number;
  readonly acosh: (value: number) => number;
  readonly atanh: (value: number) => number;
  readonly exp: (value: number) => number;
  readonly exp2: (value: number) => number;
  readonly expM1: (value: number) => number;
  readonly ln: (value: number) => number;
  readonly ln1p: (value: number) => number;
  readonly log: (value: number, base: number) => number;
  readonly log2: (value: number) => number;
  readonly log10: (value: number) => number;
  readonly powf: (value: number, exponent: number) => number;
  readonly powi: (value: number, exponent: number) => number;
  readonly cbrt: (value: number) => number;
  readonly hypot: (value: number, other: number) => number;
  readonly mulAdd: (
    value: number,
    multiplier: number,
    addend: number,
  ) => number;
}

export const libmF64: FloatMath = {
  sin,
  cos,
  tan,
  asin,
  acos,
  atan,
  atan2,
  sinCos: sincos,
  sinh,
  cosh,
  tanh,
  asinh,
  acosh,
  atanh,
  exp,
  exp2,
  expM1: expm1,
  ln: log,
  ln1p: log1p,
  log: logBase,
  log2,
  log10,
  powf: pow,
  powi,
  cbrt,
  hypot,
  mulAdd: fma,
};

export const libmF32: FloatMath = {
  sin: sinf,
  cos: cosf,
  tan: tanf,
  asin: asinf,
  acos: acosf,
  atan: atanf,
  atan2: atan2f,
  sinCos: sincosf,
  sinh: sinhf,
  cosh: coshf,
  tanh: tanhf,
  asinh: asinhf,
  acosh: acoshf,
  atanh: atanhf,
  exp: expf,
  exp2: exp2f,
  expM1: expm1f,
  ln: logf,
  ln1p: log1pf,
  log: logBasef,
  log2: log2f,
  log10: log10f,
  powf,
  powi: powif,
  cbrt: cbrtf,
  hypot: hypotf,
  mulAdd: fmaf,
};
