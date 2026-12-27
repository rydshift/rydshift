import type { Clone, PartialEq } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import type { Ref } from "../lang/ref.ts";
import { indexRef, indexRefUnchecked } from "../lang/ref.ts";
import { moveElements, viewRow } from "../lang/address.ts";
import { hasElement } from "./element.ts";
import { FORMATTED, LITERAL, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { type Access, type ArrayIter, Iter } from "../iter/iter.ts";
import { SliceIterMut } from "./slice-iter-mut.ts";
import { SliceMut } from "./slice-mut.ts";
import { bufferOf } from "./capacity.ts";
import { of } from "../iter/sources.ts";
import { indexedRange, type SliceRange, sliceIndexFail, sliceRange, tryIndexedRange } from "../slice/range.ts";
import { stdAt } from "../lang/std-site.ts";
import {
  CLONE_FROM_CLONE,
  SLICE_CONTAINS_COMPARE,
} from "../lang/std-locations.ts";
import { type Integer, usizeText } from "../num/integer/spec.ts";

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
    `index out of bounds: the len is ${slice.length} but the index is ${usizeText(index)}`,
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
  return values instanceof SliceMut ? indexRefUnchecked(values.array, values.start + numeric) : indexRefUnchecked(values, numeric);
}

export function indexMut<T>(
  values: T[] | SliceMut<T>,
  index: Integer,
  at?: Location,
): Ref<T> {
  checked(values, index, at);
  const numeric = Number(index);
  return values instanceof SliceMut ? indexRefUnchecked(values.array, values.start + numeric) : indexRefUnchecked(values, numeric);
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
      `index out of bounds: the len is ${values.length} but the index is ${usizeText(index)}`,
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

/** `getRange`, as a view of the elements, which lies where they do. */
export function getRangePlaced<T>(values: Slice<T>, range: SliceRange): Option<Slice<T>> {
  const bounds = tryIndexedRange(range, length(values));
  return bounds === null ? null : some(sliceMut(values, bounds[0], bounds[1]));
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
    if (eq.eq(value, target, stdAt(SLICE_CONTAINS_COMPARE))) {
      return true;
    }
  }
  return false;
}

/** A slice's `iter`, which the standard library reads by position wherever. */
export function iter<T>(values: Slice<T>): ArrayIter<T> {
  const iterator = of(arrayOf(values), undefined, "coercible");
  iterator.origin = values;
  return iterator;
}

export function iterMut<T>(values: T[] | SliceMut<T>): ArrayIter<Ref<T>> {
  return new SliceIterMut(
    Array.from(
      { length: length(values) },
      (_unused, index) => values instanceof SliceMut ? indexRef(values.array, values.start + index) : indexRef(values, index),
    ),
    values,
  );
}

export function iterMutObjects<T extends object>(
  values: T[] | SliceMut<T>,
): ArrayIter<T> {
  const iterator = new SliceIterMut(arrayOf(values), values);
  iterator.origin = values;
  return iterator;
}

/** `as_slice` of a slice's `Iter` or a vector's `IntoIter`: what it has not given, which lies where that has it. */
export function iterAsSlice<T>(iterator: ArrayIter<T>): T[] {
  const left = iterator.asSlice();
  const origin = iterator.origin;
  if (origin instanceof SliceMut) viewRow(left, origin.array, origin.start + iterator.front);
  else if (origin !== undefined) viewRow(left, origin, iterator.front);
  return left;
}

/** `slice::Iter::as_slice` of an iterator that lends the place of each element: what it has not given, a view of its slice. */
export function iterPlacesAsSlice<T>(iterator: ArrayIter<Ref<T>>): Slice<T> {
  // One no slice made, as `Default` makes, has nothing.
  return iterator.len() === 0 && !(iterator instanceof SliceIterMut) ? [] : iterMutIntoSlice(iterator);
}

/** `slice::IterMut::into_slice`: what the iterator has not given, lent as its slice was. */
export function iterMutIntoSlice<T>(iterator: ArrayIter<Ref<T>> | ArrayIter<T | Ref<T>>): SliceMut<T>;
export function iterMutIntoSlice<T>(iterator: ArrayIter<T> | ArrayIter<Ref<T>>): SliceMut<T> {
  if (!(iterator instanceof SliceIterMut)) throw new Error("rydshift: a slice's `IterMut` that no slice made");
  return sliceMut<T>(iterator.slice, iterator.front, iterator.back);
}

/** What a vector or an array gives up, which the standard library reads by position, uncoerced, where its elements are `Copy`. */
export function intoIter<T>(
  values: T[],
  dropValue?: (value: T) => void,
  reading?: Access,
): ArrayIter<T> {
  const buffer = bufferOf(values);
  const moved = values.splice(0);
  moveElements(values, moved);
  const iterator = of(moved, dropValue, reading);
  iterator.origin = moved;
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

/** `split_at` of a slice whose elements' addresses the program reads: views of the slice. */
export function splitAtPlaced<T>(values: Slice<T>, middle: number, at?: Location): [Slice<T>, Slice<T>] {
  if (middle > length(values)) panic(`mid > len`, LITERAL, "report", at);
  return [sliceMut(values, 0, middle), sliceMut(values, middle, length(values))];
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

/** `slice::from_ref`: the one value a shared borrow reaches, as a slice of it. */
export function fromRef<T>(value: T): T[] {
  return [value];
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

/**
 * `copy_within`: the elements `range` names written over those from `dest` on, which they may
 * overlap. The range is checked as `slice::range` checks it, then the destination asserted in
 * the slice, each where it is called.
 */
export function copyWithin<T>(
  values: Slice<T>,
  range: SliceRange,
  dest: Integer,
  at?: Location,
): undefined {
  const [start, end] = sliceRange(range, length(values), at);
  if (dest > length(values) - (end - start)) panic("dest is out of bounds", LITERAL, "report", at);
  const copied: T[] = [];
  for (let index = start; index < end; index += 1) copied.push(checked(values, index));
  const first = Number(dest);
  copied.forEach((value, offset) => set(values, first + offset, value));
}

/**
 * `clone_from_slice` of a type that is not `Copy`, whose lengths the library asserts equal: each
 * element cloned from the source's in place, by its `clone_from`.
 */
export function cloneFromSlice<T>(
  values: Slice<T>,
  source: Slice<T>,
  clone: Clone<T>,
  dropValue?: (value: T) => void,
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
    const from = checked(sourceValues, index);
    const cloneFrom = clone.cloneFrom;
    if (cloneFrom !== undefined) {
      cloneFrom(indexMutUnchecked(values, index), from, at);
    } else {
      const replaced = checked(values, index);
      set(values, index, clone.clone(from, stdAt(CLONE_FROM_CLONE)));
      dropValue?.(replaced);
    }
  }
}
