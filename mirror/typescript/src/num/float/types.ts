import type { Result } from "../../result/index.ts";
import type {
  Binary,
  Clone,
  Debug,
  Default,
  Display,
  FromStr,
  Hash,
  LowerExp,
  LowerHex,
  PartialEq,
  PartialOrd,
  UpperExp,
  UpperHex,
} from "../../lang/traits.ts";
import type { Ordering } from "../../cmp/index.ts";
import type { ParseFloatError } from "./parse.ts";

export interface FloatNamespace<Bits extends number | bigint> {
  // Operator trait records, for generic code bounded by `Add<Output = T>` and friends.
  readonly Add: { add: FloatNamespace<Bits>["add"] };
  readonly Sub: { sub: FloatNamespace<Bits>["sub"] };
  readonly Mul: { mul: FloatNamespace<Bits>["mul"] };
  readonly Div: { div: FloatNamespace<Bits>["div"] };
  readonly Rem: { rem: FloatNamespace<Bits>["rem"] };
  readonly Neg: { neg: FloatNamespace<Bits>["neg"] };
  readonly RADIX: number;
  readonly MANTISSA_DIGITS: number;
  readonly DIGITS: number;
  readonly EPSILON: number;
  readonly MIN: number;
  readonly MIN_POSITIVE: number;
  readonly MAX: number;
  readonly MIN_EXP: number;
  readonly MAX_EXP: number;
  readonly MIN_10_EXP: number;
  readonly MAX_10_EXP: number;
  readonly NAN: number;
  readonly INFINITY: number;
  readonly NEG_INFINITY: number;
  add(left: number, right: number): number;
  sub(left: number, right: number): number;
  mul(left: number, right: number): number;
  div(left: number, right: number): number;
  rem(left: number, right: number): number;
  neg(value: number): number;
  abs(value: number): number;
  floor(value: number): number;
  ceil(value: number): number;
  round(value: number): number;
  roundTiesEven(value: number): number;
  trunc(value: number): number;
  fract(value: number): number;
  recip(value: number): number;
  sqrt(value: number): number;
  cbrt(value: number): number;
  powi(value: number, exponent: number): number;
  powf(value: number, exponent: number): number;
  exp(value: number): number;
  exp2(value: number): number;
  expM1(value: number): number;
  ln(value: number): number;
  ln1p(value: number): number;
  log(value: number, base: number): number;
  log10(value: number): number;
  log2(value: number): number;
  sin(value: number): number;
  cos(value: number): number;
  tan(value: number): number;
  asin(value: number): number;
  acos(value: number): number;
  atan(value: number): number;
  atan2(value: number, other: number): number;
  sinCos(value: number): [number, number];
  sinh(value: number): number;
  cosh(value: number): number;
  tanh(value: number): number;
  asinh(value: number): number;
  acosh(value: number): number;
  atanh(value: number): number;
  min(left: number, right: number): number;
  max(left: number, right: number): number;
  minimum(left: number, right: number): number;
  maximum(left: number, right: number): number;
  clamp(value: number, minimum: number, maximum: number): number;
  mulAdd(value: number, multiplier: number, addend: number): number;
  /** Rejects a value from outside generated code that is not a value of this type. */
  expect(value: unknown): undefined;
  hypot(value: number, other: number): number;
  toDegrees(value: number): number;
  toRadians(value: number): number;
  isNan(value: number): boolean;
  isInfinite(value: number): boolean;
  isFinite(value: number): boolean;
  isNormal(value: number): boolean;
  isSubnormal(value: number): boolean;
  isSignPositive(value: number): boolean;
  isSignNegative(value: number): boolean;
  signum(value: number): number;
  copysign(value: number, sign: number): number;
  totalCmp(left: number, right: number): Ordering;
  nextUp(value: number): number;
  nextDown(value: number): number;
  toBits(value: number): Bits;
  fromBits(bits: Bits): number;
  fromStr(value: string): Result<number, ParseFloatError>;
  /** An integer of 64 bits or more cast to the float, rounded once. */
  fromBigInt(value: bigint): number;
  readonly PartialEq: PartialEq<number>;
  readonly PartialOrd: PartialOrd<number>;
  readonly Hash: Hash<number>;
  readonly Clone: Clone<number>;
  readonly Default: Default<number>;
  readonly FromStr: FromStr<number, ParseFloatError>;
  /** `Sum` starts from `-0.0`, so an empty or all `-0.0` sum is `-0.0` like std. */
  readonly sumIdentity: number;
  readonly productIdentity: number;
  readonly Display: Display<number>;
  readonly Debug: Debug<number>;
  readonly LowerHex: LowerHex<number>;
  readonly UpperHex: UpperHex<number>;
  readonly Binary: Binary<number>;
  readonly LowerExp: LowerExp<number>;
  readonly UpperExp: UpperExp<number>;
}
