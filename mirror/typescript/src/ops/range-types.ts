// The types of Rust's ranges, as generated code holds them: what steps is an iterator.
import type { Iter } from "../iter/iter.ts";
import type { RangeBounds } from "./range.ts";

export interface Range<T> extends Iter<T>, RangeBounds<T> {
  start: T;
  end: T;
  readonly inclusive: false;
}

export interface RangeInclusive<T> extends Iter<T>, RangeBounds<T> {
  readonly start: T;
  readonly end: T;
  readonly inclusive: true;
}

export interface RangeFrom<T> extends Iter<T>, RangeBounds<T> {
  start: T;
  readonly end: null;
  readonly inclusive: false;
}

export interface RangeTo<T> extends RangeBounds<T> {
  readonly start: null;
  end: T;
  readonly inclusive: false;
  readonly exhausted: false;
}

export interface RangeToInclusive<T> extends RangeBounds<T> {
  readonly start: null;
  end: T;
  readonly inclusive: true;
  readonly exhausted: false;
}

export interface RangeFull extends RangeBounds<never> {
  readonly start: null;
  readonly end: null;
  readonly inclusive: false;
  readonly exhausted: false;
}
