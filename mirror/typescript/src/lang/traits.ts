import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Ordering } from "../cmp/cmp.ts";
import type { Result } from "../result/result.ts";
import type { Location } from "./location.ts";
import type { RustString } from "../string/rust-string.ts";
import type { Ref } from "./ref.ts";

/** A type that overrides `ne` hands its own; otherwise `ne` is `!eq`. */
/** Each method that an impl may track its caller by is handed where it is called. */
export interface PartialEq<T, U = T> {
  /** Whether Rust's marker trait `Eq` also holds, for standard-library specialization. */
  isEq?: boolean | undefined;
  eq(left: T, right: U, at?: Location): boolean;
  ne?(left: T, right: U, at?: Location): boolean;
  /**
   * `Eq::assert_receiver_is_total_eq`, where the type's impl of `Eq` writes its own. A method, as
   * `eq` is, so that a tuple's record takes those of its fields at `unknown`.
   */
  assertReceiverIsTotalEq?(value: T): undefined;
}
/** A type that overrides `lt`, `le`, `gt` or `ge` hands its own; the rest follow `partial_cmp`. */
export interface PartialOrd<T, U = T> {
  partialCmp(left: T, right: U, at?: Location): Ordering | null;
  lt?(left: T, right: U, at?: Location): boolean;
  le?(left: T, right: U, at?: Location): boolean;
  gt?(left: T, right: U, at?: Location): boolean;
  ge?(left: T, right: U, at?: Location): boolean;
}
/** A type that overrides `max`, `min` or `clamp` hands its own. */
export interface Ord<T> {
  cmp(left: T, right: T): Ordering;
  max?(left: T, right: T): T;
  min?(left: T, right: T): T;
  clamp?(value: T, min: T, max: T, at?: Location): T;
}
/** A type that hashes a slice of its values otherwise than one by one, as an integer does, hands its own `hashSlice`. */
export interface Hash<T> {
  hash(value: T, state: Hasher): undefined;
  hashSlice?(values: readonly T[], state: Hasher): undefined;
  /** Whether a JavaScript `Map` tells the type's values apart as Rust's equality does. */
  readonly primitiveKey?: boolean;
}
export interface Clone<T> {
  clone(value: T, at?: Location): T;
  /**
   * A method, so a clone of a narrower iterator is one of a wider. Its target is the place it clones into: a
   * reference of a value, or the object a value the runtime holds as one is, which is its own `&mut`.
   */
  cloneFrom?(target: T | Ref<T>, source: T, at?: Location): undefined;
}
export interface Default<T> { default(): T }
/** `FromStr`: a value of the type parsed from text, or the error that says why it is not one. */
export interface FromStr<T, E> { fromStr(value: string): Result<T, E> }
export interface Display<T> {
  fmt(value: T, formatter: Formatter): unknown;
  specToString?(value: T): RustString;
}
export interface Debug<T> {
  /** Whether this iterator supports Rust's trusted random-access specialization. */
  trustedRandomAccess?: boolean | undefined;
  fmt(value: T, formatter: Formatter): unknown;
}
export interface LowerHex<T> { fmt(value: T, formatter: Formatter): unknown }
export interface UpperHex<T> { fmt(value: T, formatter: Formatter): unknown }
export interface Octal<T> { fmt(value: T, formatter: Formatter): unknown }
export interface Binary<T> { fmt(value: T, formatter: Formatter): unknown }
export interface LowerExp<T> { fmt(value: T, formatter: Formatter): unknown }
export interface UpperExp<T> { fmt(value: T, formatter: Formatter): unknown }
