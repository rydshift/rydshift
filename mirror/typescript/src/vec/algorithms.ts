import type { Clone, Ord, PartialEq } from "../lang/traits.ts";
import type { Ordering } from "../cmp/index.ts";
import { panic } from "../lang/panic.ts";
import { Iter } from "../iter/iter.ts";
import { extendFromSlice } from "./basics.ts";
import { arrayOf, checked, length, set, type Slice } from "./indexing.ts";
import { of } from "../iter/sources.ts";

function stableSort<T>(
  values: Slice<T>,
  compare: (left: T, right: T) => Ordering,
): undefined {
  let source = arrayOf(values).slice();
  let destination = new Array<T>(source.length);
  for (let width = 1; width < source.length; width *= 2) {
    for (let start = 0; start < source.length; start += width * 2) {
      const middle = Math.min(start + width, source.length);
      const end = Math.min(start + width * 2, source.length);
      let left = start;
      let right = middle;
      for (let output = start; output < end; output += 1) {
        if (
          right >= end ||
          (left < middle &&
            compare(checked(source, left), checked(source, right)) !==
              "Greater")
        ) {
          destination[output] = checked(source, left);
          left += 1;
        } else {
          destination[output] = checked(source, right);
          right += 1;
        }
      }
    }
    const previous = source;
    source = destination;
    destination = previous;
  }
  for (let index = 0; index < source.length; index += 1) {
    set(values, index, checked(source, index));
  }
}

export function sort<T>(values: Slice<T>, ord: Ord<T>): undefined {
  stableSort(values, ord.cmp);
}

export function sortUnstable<T>(values: Slice<T>, ord: Ord<T>): undefined {
  stableSort(values, ord.cmp);
}

export function sortBy<T>(
  values: Slice<T>,
  compare: (left: T, right: T) => Ordering,
): undefined {
  stableSort(values, compare);
}

export function sortByKey<T, K>(
  values: Slice<T>,
  key: (value: T) => K,
  ord: Ord<K>,
): undefined {
  stableSort(values, (left, right) => ord.cmp(key(left), key(right)));
}

export function sortUnstableBy<T>(
  values: Slice<T>,
  compare: (left: T, right: T) => Ordering,
): undefined {
  stableSort(values, compare);
}

export function sortUnstableByKey<T, K>(
  values: Slice<T>,
  key: (value: T) => K,
  ord: Ord<K>,
): undefined {
  sortByKey(values, key, ord);
}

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

export function binarySearchByKey<T, K>(
  values: Slice<T>,
  key: K,
  project: (value: T) => K,
  ord: Ord<K>,
): { ok: true; value: number } | { ok: false; error: number } {
  return binarySearchBy(values, (value) => ord.cmp(project(value), key));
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
): undefined {
  const leftValue = checked(values, left);
  const rightValue = checked(values, right);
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

export function fillWith<T>(values: Slice<T>, makeValue: () => T): undefined {
  for (let index = 0; index < length(values); index += 1) {
    set(values, index, makeValue());
  }
}

export function rotateLeft<T>(values: Slice<T>, amount: number): undefined {
  if (amount > length(values)) panic(`mid > len`);
  const copy = arrayOf(values).slice();
  for (let index = 0; index < copy.length; index += 1) {
    const value = copy[(index + amount) % copy.length];
    if (value !== undefined) set(values, index, value);
  }
}

export function rotateRight<T>(values: Slice<T>, amount: number): undefined {
  if (amount > length(values)) panic(`mid > len`);
  if (length(values) !== 0) rotateLeft(values, length(values) - amount);
}

export function windows<T>(values: Slice<T>, size: number): Iter<T[]> {
  if (size === 0) panic("window size must be non-zero");
  const result: T[][] = [];
  for (let index = 0; index + size <= length(values); index += 1) {
    result.push(arrayOf(values).slice(index, index + size));
  }
  return of(result);
}

export function chunks<T>(values: Slice<T>, size: number): Iter<T[]> {
  if (size === 0) panic("chunk size must be non-zero");
  const result: T[][] = [];
  const array = arrayOf(values);
  for (let index = 0; index < array.length; index += size) {
    result.push(array.slice(index, index + size));
  }
  return of(result);
}

export function chunksExact<T>(values: Slice<T>, size: number): Iter<T[]> {
  if (size === 0) panic("chunk size must be non-zero");
  const result: T[][] = [];
  const array = arrayOf(values);
  for (let index = 0; index + size <= array.length; index += size) {
    result.push(array.slice(index, index + size));
  }
  return of(result);
}

export function concat<T>(values: Slice<Slice<T>>, clone?: Clone<T>): T[] {
  const output: T[] = [];
  for (const part of values) extendFromSlice(output, part, clone);
  return output;
}

export function join<T>(
  values: Slice<Slice<T>>,
  separator: T,
  clone?: Clone<T>,
): T[] {
  const output: T[] = [];
  let index = 0;
  for (const part of values) {
    if (index !== 0) {
      output.push(clone === undefined ? separator : clone.clone(separator));
    }
    extendFromSlice(output, part, clone);
    index += 1;
  }
  return output;
}

export function startsWith<T>(
  values: Slice<T>,
  prefix: Slice<T>,
  eq: PartialEq<T>,
): boolean {
  return length(prefix) <= length(values) &&
    arrayOf(prefix).every((value, index) =>
      eq.eq(checked(values, index), value)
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
      eq.eq(checked(values, offset + index), value)
    );
}
