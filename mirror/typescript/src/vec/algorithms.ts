import type { Clone, Ord, PartialEq } from "../lang/traits.ts";
import type { Ordering } from "../cmp/index.ts";
import { LITERAL, panic, unwinding } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdLocations } from "../lang/std-locations.ts";
import { dropEach } from "./element.ts";
import { type ArrayIter, Iter } from "../iter/iter.ts";
import { extendFromSlice } from "./basics.ts";
import { arrayOf, checked, length, set, type Slice } from "./indexing.ts";
import { of } from "../iter/sources.ts";

export function binarySearch<T>(
  values: Slice<T>,
  target: T,
  ord: Ord<T>,
): { ok: true; value: number } | { ok: false; error: number } {
  return binarySearchBy(values, (value) => ord.cmp(value, target));
}

export function binarySearchBy<T>(
  values: Slice<T>,
  compare: (value: T) => Ordering,
): { ok: true; value: number } | { ok: false; error: number } {
  let size = length(values);
  if (size === 0) return { ok: false, error: 0 };
  let base = 0;
  while (size > 1) {
    const half = Math.floor(size / 2);
    const middle = base + half;
    if (compare(checked(values, middle)) !== "Greater") base = middle;
    size -= half;
  }
  const ordering = compare(checked(values, base));
  return ordering === "Equal"
    ? { ok: true, value: base }
    : { ok: false, error: base + (ordering === "Less" ? 1 : 0) };
}

/** `binary_search_by_key`: each key it makes of an element is dropped once compared, as Rust's temporary is. */
export function binarySearchByKey<T, K>(
  values: Slice<T>,
  key: K,
  project: (value: T) => K,
  ord: Ord<K>,
  dropKey?: (key: K) => void,
): { ok: true; value: number } | { ok: false; error: number } {
  return binarySearchBy(values, (value) => {
    const made = project(value);
    let ordering: Ordering;
    try {
      ordering = ord.cmp(made, key);
    } catch (error) {
      unwinding(error, () => dropKey?.(made));
      throw error;
    }
    dropKey?.(made);
    return ordering;
  });
}

/** The first index whose element does not satisfy `predicate`, probing exactly as Rust does. */
export function partitionPoint<T>(
  values: Slice<T>,
  predicate: (value: T) => boolean,
): number {
  let size = length(values);
  if (size === 0) return 0;
  let base = 0;
  while (size > 1) {
    const half = Math.floor(size / 2);
    const middle = base + half;
    if (predicate(checked(values, middle))) base = middle;
    size -= half;
  }
  return base + (predicate(checked(values, base)) ? 1 : 0);
}

export function reverse<T>(values: Slice<T>): undefined {
  for (
    let left = 0, right = length(values) - 1;
    left < right;
    left += 1, right -= 1
  ) swap(values, left, right);
}

export function swap<T>(
  values: Slice<T>,
  left: number,
  right: number,
  at?: Location,
): undefined {
  const leftValue = checked(values, left, at);
  const rightValue = checked(values, right, at);
  set(values, left, rightValue);
  set(values, right, leftValue);
}

export function fill<T>(
  values: Slice<T>,
  value: T,
  clone?: Clone<T>,
): undefined {
  const finalIndex = length(values) - 1;
  for (let index = 0; index < finalIndex; index += 1) {
    set(values, index, clone === undefined ? value : clone.clone(value));
  }
  if (finalIndex >= 0) set(values, finalIndex, value);
}

/** `fill_with`: each element made, then the one it writes over dropped, as `*element = make()` drops it. */
export function fillWith<T>(values: Slice<T>, makeValue: () => T, dropValue?: (value: T) => void): undefined {
  for (let index = 0; index < length(values); index += 1) {
    const made = makeValue();
    const replaced = checked(values, index);
    set(values, index, made);
    dropValue?.(replaced);
  }
}

export function rotateLeft<T>(values: Slice<T>, amount: number): undefined {
  if (amount > length(values)) panic("assertion failed: mid <= self.len()", LITERAL, "report", stdLocations().slices.rotateLeft);
  const copy = arrayOf(values).slice();
  for (let index = 0; index < copy.length; index += 1) {
    const value = copy[(index + amount) % copy.length];
    if (value !== undefined) set(values, index, value);
  }
}

export function rotateRight<T>(values: Slice<T>, amount: number): undefined {
  if (amount > length(values)) panic("assertion failed: k <= self.len()", LITERAL, "report", stdLocations().library.sliceRotateRight);
  if (length(values) !== 0) rotateLeft(values, length(values) - amount);
}

export function windows<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<T[]> {
  if (size === 0) panic("window size must be non-zero", LITERAL, "report", at);
  const result: T[][] = [];
  for (let index = 0; index + size <= length(values); index += 1) {
    result.push(arrayOf(values).slice(index, index + size));
  }
  return of(result);
}

export function chunks<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<T[]> {
  if (size === 0) panic("chunk size must be non-zero", LITERAL, "report", at);
  const result: T[][] = [];
  const array = arrayOf(values);
  for (let index = 0; index < array.length; index += size) {
    result.push(array.slice(index, index + size));
  }
  return of(result);
}

export function chunksExact<T>(values: Slice<T>, size: number, at?: Location): ArrayIter<Slice<T>> {
  if (size === 0) panic("chunk size must be non-zero", LITERAL, "report", at);
  const result: T[][] = [];
  const array = arrayOf(values);
  for (let index = 0; index + size <= array.length; index += size) {
    result.push(array.slice(index, index + size));
  }
  return of<Slice<T>>(result);
}

/** Builds a vector by `fill`; a clone that panics drops what was built, in order. */
function building<T>(fill: (output: T[]) => void, dropValue?: (value: T) => void): T[] {
  const output: T[] = [];
  try {
    fill(output);
  } catch (error) {
    unwinding(error, () => {
      if (dropValue !== undefined) dropEach(output, dropValue);
    });
    throw error;
  }
  return output;
}

export function concat<T>(values: Slice<Slice<T>>, clone?: Clone<T>, dropValue?: (value: T) => void): T[] {
  return building((output) => {
    for (const part of values) extendFromSlice(output, part, clone);
  }, dropValue);
}

type Borrow<Value, Borrowed> = { borrow: (value: Value) => Borrowed };

export function concatBorrowed<Value, T>(
  values: Slice<Value>, borrowing: Borrow<Value, Slice<T>>, clone?: Clone<T>,
  dropValue?: (value: T) => void,
): T[] {
  const borrowed: Slice<T>[] = [];
  for (const value of values) borrowed.push(borrowing.borrow(value));
  return concat(borrowed, clone, dropValue);
}

export function join<T>(
  values: Slice<Slice<T>>,
  separator: T,
  clone?: Clone<T>,
  dropValue?: (value: T) => void,
): T[] {
  return building((output) => {
    let index = 0;
    for (const part of values) {
      if (index !== 0) output.push(clone === undefined ? separator : clone.clone(separator, stdLocations().slices.sliceJoinSeparatorClone));
      extendFromSlice(output, part, clone);
      index += 1;
    }
  }, dropValue);
}

export function joinBorrowed<Value, T>(
  values: Slice<Value>, separator: T, borrowing: Borrow<Value, Slice<T>>, clone?: Clone<T>,
  dropValue?: (value: T) => void,
): T[] {
  const borrowed: Slice<T>[] = [];
  for (const value of values) borrowed.push(borrowing.borrow(value));
  return join(borrowed, separator, clone, dropValue);
}

export function joinSlice<T>(
  values: Slice<Slice<T>>,
  separator: Slice<T>,
  clone?: Clone<T>,
  dropValue?: (value: T) => void,
): T[] {
  return building((output) => {
    let index = 0;
    for (const part of values) {
      if (index !== 0) extendFromSlice(output, separator, clone);
      extendFromSlice(output, part, clone);
      index += 1;
    }
  }, dropValue);
}

export function joinBorrowedSlice<Value, T>(
  values: Slice<Value>, separator: Slice<T>, borrowing: Borrow<Value, Slice<T>>,
  clone?: Clone<T>, dropValue?: (value: T) => void,
): T[] {
  const borrowed: Slice<T>[] = [];
  for (const value of values) borrowed.push(borrowing.borrow(value));
  return joinSlice(borrowed, separator, clone, dropValue);
}

export function startsWith<T>(
  values: Slice<T>,
  prefix: Slice<T>,
  eq: PartialEq<T>,
): boolean {
  // `needle == &self[..n]`: each of the prefix's elements is the left of its comparison.
  return length(prefix) <= length(values) &&
    arrayOf(prefix).every((value, index) =>
      eq.eq(value, checked(values, index))
    );
}

export function endsWith<T>(
  values: Slice<T>,
  suffix: Slice<T>,
  eq: PartialEq<T>,
): boolean {
  const offset = length(values) - length(suffix);
  return offset >= 0 &&
    arrayOf(suffix).every((value, index) =>
      eq.eq(value, checked(values, offset + index))
    );
}
