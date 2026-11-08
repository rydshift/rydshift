import type { Clone, PartialEq } from "../lang/traits.ts";
import type { Option } from "../option/index.ts";
import { some } from "../option/option.ts";
import type { Ref } from "../lang/ref.ts";
import { indexRef } from "../lang/ref.ts";
import { hasElement } from "./element.ts";
import { FORMATTED, LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { type Access, type ArrayIter, Iter } from "../iter/iter.ts";
import { SliceMut } from "./slice-mut.ts";
import { bufferOf } from "./capacity.ts";
import { of } from "../iter/sources.ts";
import { indexedRange, type SliceRange, sliceIndexFail, tryIndexedRange } from "../slice/range.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Integer } from "../num/integer/spec.ts";

/** `&mut [T]`: a whole array, or a view of part of one. */
export type MutSlice<T> = T[] | SliceMut<T>;
export type Slice<T> = MutSlice<T>;

export function length<T>(slice: Slice<T>): number {
  return slice.length;
}
export function set<T>(slice: Slice<T>, index: Integer, value: T): undefined {
  const position = Number(index);
  if (slice instanceof SliceMut) slice.array[slice.start + position] = value;
  else slice[position] = value;
}
export function arrayOf<T>(slice: Slice<T>): T[] {
  return slice instanceof SliceMut
    ? slice.array.slice(slice.start, slice.end)
    : slice;
}
function isElement<T>(
  element: T | undefined,
  index: number,
  length: number,
): element is T {
  return Number.isInteger(index) && index >= 0 && index < length;
}
export function checked<T>(slice: Slice<T>, index: Integer, at?: Location): T {
  const numeric = Number(index);
  if (slice instanceof SliceMut) {
    if (index >= 0 && index < slice.length) {
      const position = slice.start + numeric;
      const value = slice.array[position];
      if (hasElement(slice.array, position, value)) return value;
    }
  } else {
    const value = slice[numeric];
    if (isElement(value, numeric, slice.length)) return value;
  }
  return panic(
    `index out of bounds: the len is ${slice.length} but the index is ${index}`,
    FORMATTED,
    "report",
    at,
  );
}

/** `start..end` of a slice of `length`, where indexing by it would read, as Rust checks it. */
function checkRange(length: number, start: number, end: number): undefined {
  if (start > end || end > length) sliceIndexFail(start, end, length);
  return undefined;
}

export const index = checked;

/**
 * The element at `index`, on the author's word that it is there (`bounds = "unchecked"`):
 * nothing is checked, as `get_unchecked` checks nothing.
 */
export function indexUnchecked<T>(values: Slice<T>, index: Integer): T;
export function indexUnchecked(
  values: Slice<unknown>,
  index: Integer,
): unknown {
  const numeric = Number(index);
  return values instanceof SliceMut ? values.array[values.start + numeric] : values[numeric];
}

/** A reference to the element at `index`, on the author's word that it is there. */
export function indexMutUnchecked<T>(
  values: T[] | SliceMut<T>,
  index: Integer,
): Ref<T> {
  const numeric = Number(index);
  return values instanceof SliceMut ? indexRef(values.array, values.start + numeric) : indexRef(values, numeric);
}

export function indexMut<T>(
  values: T[] | SliceMut<T>,
  index: Integer,
  at?: Location,
): Ref<T> {
  checked(values, index, at);
  const numeric = Number(index);
  return values instanceof SliceMut ? indexRef(values.array, values.start + numeric) : indexRef(values, numeric);
}

export function indexRange<T>(
  values: Slice<T>,
  range: SliceRange,
  at?: Location,
): T[] {
  const [start, end] = indexedRange(range, length(values), at);
  return slice(values, start, end);
}

export function indexMutRange<T>(
  values: T[] | SliceMut<T>,
  range: SliceRange,
  at?: Location,
): SliceMut<T> {
  const [start, end] = indexedRange(range, length(values), at);
  return sliceMut(values, start, end);
}

export function indexRangeInclusive<T>(
  values: Slice<T>,
  range: SliceRange,
  at?: Location,
): T[] {
  return indexRange(values, { ...range, inclusive: true }, at);
}

export function indexMutRangeInclusive<T>(
  values: T[] | SliceMut<T>,
  range: SliceRange,
  at?: Location,
): SliceMut<T> {
  return indexMutRange(values, { ...range, inclusive: true }, at);
}

export function setIndex<T>(
  values: Slice<T>,
  index: Integer,
  value: T,
  at?: Location,
): undefined {
  if (
    (typeof index === "number" && !Number.isInteger(index)) || index < 0 ||
    index >= values.length
  ) {
    return panic(
      `index out of bounds: the len is ${values.length} but the index is ${index}`,
      FORMATTED,
      "report",
      at,
    );
  }
  const numeric = Number(index);
  if (values instanceof SliceMut) values.array[values.start + numeric] = value;
  else values[numeric] = value;
}

export function get<T>(values: Slice<T>, index: Integer): Option<T> {
  return index < 0 || index >= length(values) ? null : some(checked(values, index));
}

export function getRange<T>(values: Slice<T>, range: SliceRange): Option<T[]> {
  const bounds = tryIndexedRange(range, length(values));
  return bounds === null ? null : some(slice(values, bounds[0], bounds[1]));
}

export function getMutRange<T>(
  values: T[] | SliceMut<T>,
  range: SliceRange,
): Option<SliceMut<T>> {
  const bounds = tryIndexedRange(range, length(values));
  return bounds === null ? null : some(sliceMut(values, bounds[0], bounds[1]));
}

export function getMut<T>(
  values: T[] | SliceMut<T>,
  index: Integer,
): Option<Ref<T>> {
  if (index < 0 || index >= length(values)) return null;
  const numeric = Number(index);
  return some(
    values instanceof SliceMut ? indexRef(values.array, values.start + numeric) : indexRef(values, numeric),
  );
}

export function firstMut<T>(values: T[] | SliceMut<T>): Option<Ref<T>> {
  return getMut(values, 0);
}

export function lastMut<T>(values: T[] | SliceMut<T>): Option<Ref<T>> {
  return getMut(values, length(values) - 1);
}

export function first<T>(values: Slice<T>): Option<T> {
  return get(values, 0);
}

export function last<T>(values: Slice<T>): Option<T> {
  return get(values, length(values) - 1);
}

export function contains<T>(
  values: Slice<T>,
  target: T,
  eq: PartialEq<T>,
): boolean {
  for (const value of values) {
    if (eq.eq(value, target, stdLocations().slices.sliceContainsCompare)) {
      return true;
    }
  }
  return false;
}

/** A slice's `iter`, which the standard library reads by position wherever. */
export function iter<T>(values: Slice<T>): ArrayIter<T> {
  return of(arrayOf(values), undefined, "coercible");
}

export function iterMut<T>(values: T[] | SliceMut<T>): ArrayIter<Ref<T>> {
  return of(
    Array.from(
      { length: length(values) },
      (_unused, index) => values instanceof SliceMut ? indexRef(values.array, values.start + index) : indexRef(values, index),
    ),
    undefined,
    "coercible",
  );
}

export function iterMutObjects<T extends object>(
  values: Slice<T>,
): ArrayIter<T> {
  return of(arrayOf(values), undefined, "coercible");
}

/** What a vector or an array gives up, which the standard library reads by position, uncoerced, where its elements are `Copy`. */
export function intoIter<T>(
  values: T[],
  dropValue?: (value: T) => void,
  reading?: Access,
): ArrayIter<T> {
  const buffer = bufferOf(values);
  const moved = values.splice(0);
  const iterator = of(moved, dropValue, reading);
  iterator.buffer = buffer;
  iterator.direct = true;
  return iterator;
}

export function splitAt<T>(
  values: Slice<T>,
  middle: number,
  at?: Location,
): [T[], T[]] {
  const array = arrayOf(values);
  if (middle > array.length) panic(`mid > len`, LITERAL, "report", at);
  return [array.slice(0, middle), array.slice(middle)];
}

export function splitAtMut<T>(
  values: T[] | SliceMut<T>,
  middle: number,
  at?: Location,
): [SliceMut<T>, SliceMut<T>] {
  if (middle > length(values)) panic(`mid > len`, LITERAL, "report", at);
  return [
    sliceMut(values, 0, middle),
    sliceMut(values, middle, length(values)),
  ];
}

export function splitFirst<T>(values: Slice<T>): Option<[T, T[]]> {
  if (length(values) === 0) return null;
  return some([checked(values, 0), arrayOf(values).slice(1)]);
}

export function splitLast<T>(values: Slice<T>): Option<[T, T[]]> {
  if (length(values) === 0) return null;
  const lastIndex = length(values) - 1;
  return some([
    checked(values, lastIndex),
    arrayOf(values).slice(0, lastIndex),
  ]);
}

export function splitFirstMut<T>(
  values: T[] | SliceMut<T>,
): Option<[Ref<T>, SliceMut<T>]> {
  if (length(values) === 0) return null;
  const first = values instanceof SliceMut ? indexRef(values.array, values.start) : indexRef(values, 0);
  return some([first, sliceMut(values, 1, length(values))]);
}

export function splitFirstMutObjects<T extends object>(
  values: T[] | SliceMut<T>,
): Option<[T, SliceMut<T>]> {
  if (length(values) === 0) return null;
  return some([checked(values, 0), sliceMut(values, 1, length(values))]);
}

export function splitLastMut<T>(
  values: T[] | SliceMut<T>,
): Option<[Ref<T>, SliceMut<T>]> {
  if (length(values) === 0) return null;
  const lastIndex = length(values) - 1;
  const last = values instanceof SliceMut ? indexRef(values.array, values.start + lastIndex) : indexRef(values, lastIndex);
  return some([last, sliceMut(values, 0, lastIndex)]);
}

export function splitLastMutObjects<T extends object>(
  values: T[] | SliceMut<T>,
): Option<[T, SliceMut<T>]> {
  if (length(values) === 0) return null;
  const lastIndex = length(values) - 1;
  return some([
    checked(values, lastIndex),
    sliceMut(values, 0, lastIndex),
  ]);
}

export function slice<T>(values: Slice<T>, start: number, end: number): T[] {
  checkRange(length(values), start, end);
  return arrayOf(values).slice(start, end);
}

export function sliceMut<T>(
  values: T[] | SliceMut<T>,
  start: number,
  end: number,
): SliceMut<T> {
  checkRange(length(values), start, end);
  return values instanceof SliceMut ? new SliceMut(values.array, values.start + start, values.start + end) : new SliceMut(values, start, end);
}

export function copyFromSlice<T>(
  values: Slice<T>,
  source: Slice<T>,
  at?: Location,
): undefined {
  if (length(values) !== length(source)) {
    panic(
      `copy_from_slice: source slice length (${length(source)}) does not match destination slice length (${length(values)})`,
      FORMATTED,
      "report",
      at,
    );
  }
  const sourceValues = arrayOf(source);
  for (let index = 0; index < sourceValues.length; index += 1) {
    set(values, index, checked(sourceValues, index));
  }
}

/** `clone_from_slice` of a type that is not `Copy`, whose lengths the library asserts equal. */
export function cloneFromSlice<T>(
  values: Slice<T>,
  source: Slice<T>,
  clone: Clone<T>,
  at?: Location,
): undefined {
  if (length(values) !== length(source)) {
    panic(
      "destination and source slices have different lengths",
      LITERAL,
      "report",
      at,
    );
  }
  const sourceValues = arrayOf(source);
  for (let index = 0; index < sourceValues.length; index += 1) {
    set(values, index, clone.clone(checked(sourceValues, index)));
  }
}

/** `chunks_mut`: windows of `size` elements that each change the slice in place, the last
 * shorter where the length is not a multiple. */
export function chunksMut<T>(
  values: T[] | SliceMut<T>,
  size: number,
  at?: Location,
): ArrayIter<SliceMut<T>> {
  if (size === 0) panic("chunk size must be non-zero", LITERAL, "report", at);
  const result: SliceMut<T>[] = [];
  const total = length(values);
  for (let start = 0; start < total; start += size) {
    result.push(sliceMut(values, start, Math.min(start + size, total)));
  }
  return of(result);
}

/** `chunks_exact_mut`: windows of exactly `size` elements that change the slice in place. */
export function chunksExactMut<T>(values: T[] | SliceMut<T>, size: number, at?: Location): ArrayIter<SliceMut<T>> {
  if (size === 0) panic("chunk size must be non-zero", LITERAL, "report", at);
  const result: SliceMut<T>[] = [];
  const total = length(values);
  for (let start = 0; start + size <= total; start += size) {
    result.push(sliceMut(values, start, start + size));
  }
  return of(result);
}
