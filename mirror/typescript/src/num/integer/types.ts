import type { Result } from "../../result/index.ts";
import type { ParseIntError, TryFromIntError } from "./errors.ts";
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
  Octal,
  Ord,
  PartialEq,
  PartialOrd,
  UpperExp,
  UpperHex,
} from "../../lang/traits.ts";
import type { Integer } from "./spec.ts";

export type IntKindName =
  | "i8"
  | "i16"
  | "i32"
  | "i64"
  | "i128"
  | "isize"
  | "u8"
  | "u16"
  | "u32"
  | "u64"
  | "u128"
  | "usize";
export type CastSourceKind = IntKindName | "f32" | "f64" | "char" | "bool";
export interface IntegerNamespace<T extends Integer> {
  // Operator trait records, for generic code bounded by `Add<Output = T>` and friends.
  readonly Add: { add: IntegerNamespace<T>["add"] };
  readonly Sub: { sub: IntegerNamespace<T>["sub"] };
  readonly Mul: { mul: IntegerNamespace<T>["mul"] };
  readonly Div: { div: IntegerNamespace<T>["div"] };
  readonly Rem: { rem: IntegerNamespace<T>["rem"] };
  readonly Neg: { neg: IntegerNamespace<T>["neg"] };
  readonly Not: { not: IntegerNamespace<T>["not"] };
  readonly BitAnd: { bitand: IntegerNamespace<T>["bitAnd"] };
  readonly BitOr: { bitor: IntegerNamespace<T>["bitOr"] };
  readonly BitXor: { bitxor: IntegerNamespace<T>["bitXor"] };
  readonly Shl: { shl: IntegerNamespace<T>["shl"] };
  readonly Shr: { shr: IntegerNamespace<T>["shr"] };
  readonly MIN: T;
  readonly MAX: T;
  readonly BITS: number;
  readonly kind: IntKindName;
  readonly signed: boolean;
  /** Rejects a value from outside generated code that is not a value of this type. */
  expect(value: unknown): undefined;
  add(left: T, right: T): T;
  sub(left: T, right: T): T;
  mul(left: T, right: T): T;
  div(left: T, right: T): T;
  rem(left: T, right: T): T;
  neg(value: T): T;
  not(value: T): T;
  bitAnd(left: T, right: T): T;
  bitOr(left: T, right: T): T;
  bitXor(left: T, right: T): T;
  shl(value: T, amount: number | bigint): T;
  shr(value: T, amount: number | bigint): T;
  pow(value: T, exponent: number): T;
  abs(value: T): T;
  checkedAbs(value: T): T | null;
  wrappingAbs(value: T): T;
  saturatingAbs(value: T): T;
  overflowingAbs(value: T): [T, boolean];
  wrappingAdd(left: T, right: T): T;
  wrappingSub(left: T, right: T): T;
  wrappingMul(left: T, right: T): T;
  wrappingDiv(left: T, right: T): T;
  wrappingRem(left: T, right: T): T;
  wrappingNeg(value: T): T;
  wrappingShl(value: T, amount: number | bigint): T;
  wrappingShr(value: T, amount: number | bigint): T;
  wrappingPow(value: T, exponent: number): T;
  checkedAdd(left: T, right: T): T | null;
  checkedSub(left: T, right: T): T | null;
  checkedMul(left: T, right: T): T | null;
  checkedDiv(left: T, right: T): T | null;
  checkedRem(left: T, right: T): T | null;
  checkedDivEuclid(left: T, right: T): T | null;
  checkedRemEuclid(left: T, right: T): T | null;
  checkedNeg(value: T): T | null;
  checkedShl(value: T, amount: number | bigint): T | null;
  checkedShr(value: T, amount: number | bigint): T | null;
  checkedPow(value: T, exponent: number): T | null;
  saturatingAdd(left: T, right: T): T;
  saturatingSub(left: T, right: T): T;
  saturatingMul(left: T, right: T): T;
  saturatingDiv(left: T, right: T): T;
  saturatingRem(left: T, right: T): T;
  saturatingNeg(value: T): T;
  saturatingShl(value: T, amount: number | bigint): T;
  saturatingShr(value: T, amount: number | bigint): T;
  saturatingPow(value: T, exponent: number): T;
  overflowingAdd(left: T, right: T): [T, boolean];
  overflowingSub(left: T, right: T): [T, boolean];
  overflowingMul(left: T, right: T): [T, boolean];
  overflowingDiv(left: T, right: T): [T, boolean];
  overflowingRem(left: T, right: T): [T, boolean];
  overflowingNeg(value: T): [T, boolean];
  overflowingShl(value: T, amount: number | bigint): [T, boolean];
  overflowingShr(value: T, amount: number | bigint): [T, boolean];
  overflowingPow(value: T, exponent: number): [T, boolean];
  divEuclid(left: T, right: T): T;
  remEuclid(left: T, right: T): T;
  isPositive(value: T): boolean;
  isNegative(value: T): boolean;
  signum(value: T): T;
  countOnes(value: T): number;
  countZeros(value: T): number;
  leadingOnes(value: T): number;
  leadingZeros(value: T): number;
  trailingOnes(value: T): number;
  trailingZeros(value: T): number;
  rotateLeft(value: T, amount: number): T;
  rotateRight(value: T, amount: number): T;
  swapBytes(value: T): T;
  reverseBits(value: T): T;
  min(left: T, right: T): T;
  max(left: T, right: T): T;
  clamp(value: T, minimum: T, maximum: T): T;
  absDiff(left: T, right: T): T;
  isPowerOfTwo(value: T): boolean;
  isMultipleOf(value: T, divisor: T): boolean;
  nextPowerOfTwo(value: T): T;
  checkedNextPowerOfTwo(value: T): T | null;
  wrappingNextPowerOfTwo(value: T): T;
  isqrt(value: T): T;
  checkedIsqrt(value: T): T | null;
  ilog(value: T, base: T): number;
  ilog2(value: T): number;
  ilog10(value: T): number;
  checkedIlog(value: T, base: T): number | null;
  checkedIlog2(value: T): number | null;
  checkedIlog10(value: T): number | null;
  unsignedAbs(value: T): T;
  toString(value: T): string;
  fromStr(value: string): Result<T, ParseIntError>;
  fromStrRadix(value: string, radix: number): Result<T, ParseIntError>;
  toLeBytes(value: T): number[];
  toBeBytes(value: T): number[];
  toNeBytes(value: T): number[];
  fromLeBytes(bytes: number[]): T;
  fromBeBytes(bytes: number[]): T;
  fromNeBytes(bytes: number[]): T;
  cast(value: Integer | string | boolean, fromKind: CastSourceKind): T;
  tryCast(
    value: Integer | string | boolean,
    fromKind: CastSourceKind,
  ): Result<T, TryFromIntError>;
  readonly PartialEq: PartialEq<T>;
  readonly PartialOrd: PartialOrd<T>;
  readonly Ord: Ord<T>;
  readonly Hash: Hash<T>;
  readonly Clone: Clone<T>;
  readonly Default: Default<T>;
  readonly FromStr: FromStr<T, ParseIntError>;
  readonly sumIdentity: T;
  readonly productIdentity: T;
  readonly Display: Display<T>;
  readonly Debug: Debug<T>;
  readonly LowerHex: LowerHex<T>;
  readonly UpperHex: UpperHex<T>;
  readonly Octal: Octal<T>;
  readonly Binary: Binary<T>;
  readonly LowerExp: LowerExp<T>;
  readonly UpperExp: UpperExp<T>;
}
