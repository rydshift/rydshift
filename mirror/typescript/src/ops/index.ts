import type { Iter } from "../iter/iter.ts";
import type { RangeBounds } from "./range.ts";
import type { Bound as BoundObject } from "./bound.ts";

export * as Range from "./namespaces/range.ts";
export interface Range<T> extends Iter<T>, RangeBounds<T> {
  start: T;
  end: T;
  readonly inclusive: false;
}
export * as RangeInclusive from "./namespaces/range-inclusive.ts";
export interface RangeInclusive<T> extends Iter<T>, RangeBounds<T> {
  readonly start: T;
  readonly end: T;
  readonly inclusive: true;
}
export * as RangeFrom from "./namespaces/range-from.ts";
export interface RangeFrom<T> extends Iter<T>, RangeBounds<T> {
  start: T;
  readonly end: null;
  readonly inclusive: false;
}
export * as RangeTo from "./namespaces/range-to.ts";
export interface RangeTo<T> extends RangeBounds<T> {
  readonly start: null;
  end: T;
  readonly inclusive: false;
  readonly exhausted: false;
}
export * as RangeToInclusive from "./namespaces/range-to-inclusive.ts";
export interface RangeToInclusive<T> extends RangeBounds<T> {
  readonly start: null;
  end: T;
  readonly inclusive: true;
  readonly exhausted: false;
}
export * as RangeFull from "./namespaces/range-full.ts";
export interface RangeFull extends RangeBounds<never> {
  readonly start: null;
  readonly end: null;
  readonly inclusive: false;
  readonly exhausted: false;
}

export type { RangeBounds } from "./range.ts";
export * as Bound from "./namespaces/bound.ts";
export type Bound<T> = BoundObject<T>;
export type { RangeBoundsRecord } from "./bound.ts";
