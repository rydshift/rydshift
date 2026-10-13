import type { Clone, PartialEq } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { some } from "../option/option.ts";
import type { Ref } from "../lang/ref.ts";
import { indexRef } from "../lang/ref.ts";
import { panic } from "../lang/panic.ts";
import { Iter } from "../iter/iter.ts";
import {
  arrayOf,
  checked,
  length,
  rangeBounds,
  type Slice,
  type SliceRange,
} from "./indexing.ts";
import { of, splice as spliceIter } from "../iter/sources.ts";

export function checkIndex<T>(values: Slice<T>, index: number): undefined {
  checked(values, index);
}

export function newVec<T>(): T[] {
  return [];
}

export function withCapacity<T>(_capacity: number): T[] {
  return [];
}

export function from<T>(values: Iterable<T>): T[] {
  return Array.from(values);
}

export function fromStringBytes(value: string): number[] {
  return Array.from(new TextEncoder().encode(value));
}

export function len<T>(values: Slice<T>): number {
  return length(values);
}

export function isEmpty<T>(values: Slice<T>): boolean {
  return length(values) === 0;
}

export function push<T>(values: T[], value: T): undefined {
  values.push(value);
}

export function pop<T>(values: T[]): Option<T> {
  if (values.length === 0) return null;
  const value = checked(values, values.length - 1);
  values.length -= 1;
  return some(value);
}

export function insert<T>(values: T[], index: number, value: T): undefined {
  if (index < 0 || index > values.length) {
    panic(
      `insertion index (is ${index}) should be <= len (is ${values.length})`,
    );
  }
  values.splice(index, 0, value);
}

export function remove<T>(values: T[], index: number): T {
  if (index < 0 || index >= values.length) {
    panic(
      `removal index (is ${index}) should be < len (is ${values.length})`,
    );
  }
  const removed = checked(values, index);
  values.splice(index, 1);
  return removed;
}

export function swapRemove<T>(values: T[], index: number): T {
  if (index < 0 || index >= values.length) {
    panic(
      `swap_remove index (is ${index}) should be < len (is ${values.length})`,
    );
  }
  const removed = checked(values, index);
  const last = checked(values, values.length - 1);
  values.length -= 1;
  if (index < values.length) values[index] = last;
  return removed;
}

export function truncate<T>(
  values: T[],
  newLength: number,
  dropValue?: (value: T) => void,
): undefined {
  if (newLength >= values.length) return undefined;
  if (dropValue === undefined) {
    values.length = Math.max(0, newLength);
    return undefined;
  }
  for (const value of values.splice(Math.max(0, newLength))) dropValue(value);
}

export function clear<T>(
  values: T[],
  dropValue?: (value: T) => void,
): undefined {
  truncate(values, 0, dropValue);
}

export function extend<T>(values: T[], iterable: Iterable<T>): undefined {
  for (const value of iterable) values.push(value);
}

export function extendFromSlice<T>(
  values: T[],
  extra: Slice<T>,
  clone?: Clone<T>,
): undefined {
  for (const value of extra) {
    values.push(clone === undefined ? value : clone.clone(value));
  }
}

export function append<T>(values: T[], other: T[]): undefined {
  values.push(...other);
  other.length = 0;
}

export function retain<T>(
  values: T[],
  predicate: (value: T) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  let output = 0;
  for (const value of values) {
    if (predicate(value)) {
      values[output] = value;
      output += 1;
    } else dropValue?.(value);
  }
  values.length = output;
}

export function retainMut<T>(
  values: T[],
  predicate: (value: Ref<T>) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  let index = 0;
  while (index < values.length) {
    const place = indexRef(values, index);
    if (predicate(place)) index += 1;
    else {
      const removed = values.splice(index, 1)[0];
      if (removed !== undefined) dropValue?.(removed);
    }
  }
}

export function retainMutObjects<T extends object>(
  values: T[],
  predicate: (value: T) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  retain(values, predicate, dropValue);
}

export function dedup<T>(
  values: T[],
  eq: PartialEq<T>,
  dropValue?: (value: T) => void,
): undefined {
  dedupBy(values, (left, right) => eq.eq(left.v, right.v), dropValue);
}

export function dedupBy<T>(
  values: T[],
  sameBucket: (left: Ref<T>, right: Ref<T>) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  let index = 1;
  while (index < values.length) {
    if (sameBucket(indexRef(values, index), indexRef(values, index - 1))) {
      const removed = values.splice(index, 1)[0];
      if (removed !== undefined) dropValue?.(removed);
    } else index += 1;
  }
}

export function dedupByObjects<T extends object>(
  values: T[],
  sameBucket: (left: T, right: T) => boolean,
  dropValue?: (value: T) => void,
): undefined {
  let index = 1;
  while (index < values.length) {
    if (sameBucket(checked(values, index), checked(values, index - 1))) {
      const removed = values.splice(index, 1)[0];
      if (removed !== undefined) dropValue?.(removed);
    } else index += 1;
  }
}

export function dedupByKey<T, K>(
  values: T[],
  key: (value: Ref<T>) => K,
  eq: PartialEq<K>,
  dropValue?: (value: T) => void,
): undefined {
  dedupBy(
    values,
    (left, right) => eq.eq(key(left), key(right)),
    dropValue,
  );
}

export function dedupByKeyObjects<T extends object, K>(
  values: T[],
  key: (value: T) => K,
  eq: PartialEq<K>,
  dropValue?: (value: T) => void,
): undefined {
  dedupByObjects(
    values,
    (left, right) => eq.eq(key(left), key(right)),
    dropValue,
  );
}

export function drain<T>(
  values: T[],
  range: SliceRange,
  dropValue?: (value: T) => void,
): Iter<T> {
  const [start, end] = rangeBounds(range, values.length);
  return of(values.splice(start, end - start), dropValue);
}

export function splice<T>(
  values: T[],
  range: SliceRange,
  replacements: Iterable<T>,
  dropValue?: (value: T) => void,
): Iter<T> {
  const [start, end] = rangeBounds(range, values.length);
  const removed = values.splice(start, end - start);
  return spliceIter(values, start, removed, replacements, dropValue);
}

export function splitOff<T>(values: T[], atIndex: number): T[] {
  if (atIndex > values.length) {
    panic(
      `\`at\` split index (is ${atIndex}) should be <= len (is ${values.length})`,
    );
  }
  return values.splice(atIndex);
}

export function resize<T>(
  values: T[],
  newLength: number,
  value: T,
  clone?: Clone<T>,
  dropValue?: (value: T) => void,
): undefined {
  if (newLength < values.length) {
    truncate(values, newLength, dropValue);
    dropValue?.(value);
  } else {
    while (values.length + 1 < newLength) {
      values.push(clone === undefined ? value : clone.clone(value));
    }
    if (values.length < newLength) values.push(value);
  }
}

export function resizeWith<T>(
  values: T[],
  newLength: number,
  makeValue: () => T,
  dropValue?: (value: T) => void,
): undefined {
  if (newLength < values.length) truncate(values, newLength, dropValue);
  else while (values.length < newLength) values.push(makeValue());
}

export function fromElem<T>(value: T, count: number, clone: Clone<T>): T[] {
  const values: T[] = [];
  while (values.length + 1 < count) values.push(clone.clone(value));
  if (count !== 0) values.push(value);
  return values;
}

export function toVec<T>(values: Slice<T>, clone?: Clone<T>): T[] {
  const result: T[] = [];
  extendFromSlice(result, arrayOf(values), clone);
  return result;
}

export function repeat<T>(
  values: Slice<T>,
  count: number,
  clone?: Clone<T>,
): T[] {
  const result: T[] = [];
  for (let iteration = 0; iteration < count; iteration += 1) {
    extendFromSlice(result, arrayOf(values), clone);
  }
  return result;
}
