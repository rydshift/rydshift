import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Ordering } from "../cmp/index.ts";

export interface PartialEq<T> { eq(left: T, right: T): boolean }
export interface PartialOrd<T> { partialCmp(left: T, right: T): Ordering | null }
export interface Ord<T> { cmp(left: T, right: T): Ordering }
export interface Hash<T> { hash(value: T, state: Hasher): undefined }
export interface Clone<T> { clone(value: T): T }
export interface Default<T> { default(): T }
export interface Display<T> { fmt(value: T, formatter: Formatter): unknown }
export interface Debug<T> { fmt(value: T, formatter: Formatter): unknown }
export interface LowerHex<T> { fmt(value: T, formatter: Formatter): unknown }
export interface UpperHex<T> { fmt(value: T, formatter: Formatter): unknown }
export interface Octal<T> { fmt(value: T, formatter: Formatter): unknown }
export interface Binary<T> { fmt(value: T, formatter: Formatter): unknown }
export interface LowerExp<T> { fmt(value: T, formatter: Formatter): unknown }
export interface UpperExp<T> { fmt(value: T, formatter: Formatter): unknown }
