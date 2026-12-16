// The sorts, selection and sortedness checks of a slice, each comparing as its Rust method
// does: `sort` by `PartialOrd::lt`, `sort_by` by the closure giving `Less`, `sort_by_key` by
// `lt` of two keys, made and dropped for every comparison.
import type { PartialOrd } from "../lang/traits.ts";
import type { Ordering } from "../cmp/cmp.ts";
import { lessOrEqual, lessThan } from "../cmp/cmp.ts";
import { SliceMut } from "./slice-mut.ts";
import { type Slice, sliceMut } from "./indexing.ts";
import { at, type IsLess } from "../slice/sort/shared.ts";
import { dropEach } from "./element.ts";
import { unwinding, withCleanup } from "../lang/panic.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { stableSort } from "../slice/sort/stable.ts";
import { unstableSort } from "../slice/sort/unstable.ts";
import { partitionAtIndex } from "../slice/sort/select.ts";
import { indexRef, type Ref } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	ITERATOR_IS_SORTED_COMPARE,
	SLICE_IS_SORTED_COMPARE,
	SLICE_SELECT_NTH_UNSTABLE_BY_KEY_COMPARE,
	SLICE_SELECT_NTH_UNSTABLE_COMPARE,
	SLICE_SORT_BY_CACHED_KEY_COMPARE,
	SLICE_SORT_BY_KEY_COMPARE,
	SLICE_SORT_COMPARE,
	SLICE_SORT_UNSTABLE_BY_KEY_COMPARE,
	SLICE_SORT_UNSTABLE_COMPARE,
	SELECT_NTH_UNSTABLE_BY_KEY_LEFT_CALLED,
	SELECT_NTH_UNSTABLE_BY_KEY_RIGHT_CALLED,
	SORT_BY_KEY_LEFT_CALLED,
	SORT_BY_KEY_RIGHT_CALLED,
	SORT_UNSTABLE_BY_KEY_LEFT_CALLED,
	SORT_UNSTABLE_BY_KEY_RIGHT_CALLED,
} from "../lang/std-locations.ts";
import type { Location } from "../lang/location.ts";
import type { StdSite } from "../lang/std-site.ts";
import { calledAt } from "../lang/tracked.ts";

/** The array a slice is a view of, where the view starts in it, and its length. */
function region<T>(values: Slice<T>): [T[], number, number] {
  return values instanceof SliceMut
    ? [values.array, values.start, values.length]
    : [values, 0, values.length];
}

/**
 * `|a, b| f(a).lt(&f(b))`: the right key is dropped before the left, however the call ends. A key
 * that tracks its caller is handed the column of each of the two calls, `called`.
 */
function byKey<T, K>(
  key: (value: T) => K,
  ord: PartialOrd<K>,
  at: Location,
  called: readonly [StdSite, StdSite],
  dropKey?: (key: K) => void,
): IsLess<T> {
  return (left, right) => {
    const leftKey = calledAt(key, called[0], left);
    return withCleanup(() => {
      const rightKey = calledAt(key, called[1], right);
      return withCleanup(() => lessThan(ord, leftKey, rightKey, at), () => dropKey?.(rightKey));
    }, () => dropKey?.(leftKey));
  };
}

function ordered<T>(ord: PartialOrd<T>, at: Location): IsLess<T> {
  return (left, right) => lessThan(ord, left, right, at);
}

function byOrdering<T>(compare: (left: T, right: T) => Ordering): IsLess<T> {
  return (left, right) => compare(left, right) === "Less";
}

function stable<T>(values: Slice<T>, isLess: IsLess<T>, layout: SortLayout): undefined {
  const [array, start, length] = region(values);
  stableSort(array, start, length, isLess, layout);
}

function unstable<T>(values: Slice<T>, isLess: IsLess<T>, layout: SortLayout): undefined {
  const [array, start, length] = region(values);
  unstableSort(array, start, length, isLess, layout);
}

export function sort<T>(values: Slice<T>, ord: PartialOrd<T>, layout: SortLayout): undefined {
  return stable(values, ordered(ord, stdAt(SLICE_SORT_COMPARE)), layout);
}

export function sortBy<T>(
  values: Slice<T>,
  compare: (left: T, right: T) => Ordering,
  layout: SortLayout,
): undefined {
  return stable(values, byOrdering(compare), layout);
}

export function sortByKey<T, K>(
  values: Slice<T>,
  key: (value: T) => K,
  ord: PartialOrd<K>,
  layout: SortLayout,
  dropKey?: (key: K) => void,
): undefined {
  return stable(values, byKey(key, ord, stdAt(SLICE_SORT_BY_KEY_COMPARE), [SORT_BY_KEY_LEFT_CALLED, SORT_BY_KEY_RIGHT_CALLED], dropKey), layout);
}

export function sortUnstable<T>(values: Slice<T>, ord: PartialOrd<T>, layout: SortLayout): undefined {
  return unstable(values, ordered(ord, stdAt(SLICE_SORT_UNSTABLE_COMPARE)), layout);
}

export function sortUnstableBy<T>(
  values: Slice<T>,
  compare: (left: T, right: T) => Ordering,
  layout: SortLayout,
): undefined {
  return unstable(values, byOrdering(compare), layout);
}

export function sortUnstableByKey<T, K>(
  values: Slice<T>,
  key: (value: T) => K,
  ord: PartialOrd<K>,
  layout: SortLayout,
  dropKey?: (key: K) => void,
): undefined {
  return unstable(values, byKey(
    key,
    ord,
    stdAt(SLICE_SORT_UNSTABLE_BY_KEY_COMPARE),
    [SORT_UNSTABLE_BY_KEY_LEFT_CALLED, SORT_UNSTABLE_BY_KEY_RIGHT_CALLED],
    dropKey,
  ), layout);
}

/**
 * `sort_by_cached_key`: every key made once, in order, beside its position; the pairs sorted
 * unstably, `layout` being the pair's; the slice permuted to match. The keys are dropped with
 * the pairs, in the order the pairs are in when the sort ends or panics.
 */
export function sortByCachedKey<T, K>(
  values: Slice<T>,
  key: (value: T) => K,
  ord: PartialOrd<K>,
  narrow: SortLayout,
  wide: SortLayout,
  dropKey?: (key: K) => void,
): undefined {
  const [array, start, length] = region(values);
  if (length < 2) return;
  // A key and a `u32` position, where that pair is smaller than a key and a `usize` one.
  const layout = narrow.size < wide.size ? narrow : wide;
  const indices: [K, number][] = [];
  withCleanup(() => {
    for (let index = 0; index < length; index += 1) {
      indices.push([key(at(array, start + index)), index]);
    }
    // A pair's `lt` chains the key's `partial_cmp`, then compares the positions.
    unstableSort(indices, 0, length, (left, right) => {
      const ordering = ord.partialCmp(left[0], right[0], stdAt(SLICE_SORT_BY_CACHED_KEY_COMPARE));
      return ordering === "Equal" ? left[1] < right[1] : ordering === "Less";
    }, layout);
    for (let index = 0; index < length; index += 1) {
      let source = at(indices, index)[1];
      while (source < index) source = at(indices, source)[1];
      at(indices, index)[1] = source;
      const held = at(array, start + index);
      array[start + index] = at(array, start + source);
      array[start + source] = held;
    }
  }, () => {
    if (dropKey !== undefined) dropEach(indices.map((pair) => pair[0]), dropKey);
  });
}


/**
 * What `select_nth_unstable` gives: the slice before the index, the element, the slice after.
 * A mutable borrow of an element that is an object is the object itself (`Objects`); any other
 * is a reference to its place in the slice.
 */
type Selected<T, E> = [SliceMut<T>, E, SliceMut<T>];

function select<T, E>(
  values: Slice<T>,
  index: number,
  isLess: IsLess<T>,
  layout: SortLayout,
  element: (array: T[], position: number) => E,
): Selected<T, E> {
  const [array, start, length] = region(values);
  partitionAtIndex(array, start, length, index, isLess, layout);
  return [
    sliceMut(values, 0, index),
    element(array, start + index),
    sliceMut(values, index + 1, length),
  ];
}

const place = <T>(array: T[], position: number): Ref<T> => indexRef(array, position);
const object = <T>(array: T[], position: number): T => at(array, position);

export function selectNthUnstable<T>(
  values: Slice<T>,
  index: number,
  ord: PartialOrd<T>,
  layout: SortLayout,
): Selected<T, Ref<T>> {
  return select(values, index, ordered(ord, stdAt(SLICE_SELECT_NTH_UNSTABLE_COMPARE)), layout, place);
}

export function selectNthUnstableObjects<T extends object>(
  values: Slice<T>,
  index: number,
  ord: PartialOrd<T>,
  layout: SortLayout,
): Selected<T, T> {
  return select(values, index, ordered(ord, stdAt(SLICE_SELECT_NTH_UNSTABLE_COMPARE)), layout, object);
}

export function selectNthUnstableBy<T>(
  values: Slice<T>,
  index: number,
  compare: (left: T, right: T) => Ordering,
  layout: SortLayout,
): Selected<T, Ref<T>> {
  return select(values, index, byOrdering(compare), layout, place);
}

export function selectNthUnstableByObjects<T extends object>(
  values: Slice<T>,
  index: number,
  compare: (left: T, right: T) => Ordering,
  layout: SortLayout,
): Selected<T, T> {
  return select(values, index, byOrdering(compare), layout, object);
}

/** The comparison of a selection by key. */
function selectedByKey<T, K>(key: (value: T) => K, ord: PartialOrd<K>, dropKey?: (key: K) => void): IsLess<T> {
  return byKey(
    key,
    ord,
    stdAt(SLICE_SELECT_NTH_UNSTABLE_BY_KEY_COMPARE),
    [SELECT_NTH_UNSTABLE_BY_KEY_LEFT_CALLED, SELECT_NTH_UNSTABLE_BY_KEY_RIGHT_CALLED],
    dropKey,
  );
}

export function selectNthUnstableByKey<T, K>(
  values: Slice<T>,
  index: number,
  key: (value: T) => K,
  ord: PartialOrd<K>,
  layout: SortLayout,
  dropKey?: (key: K) => void,
): Selected<T, Ref<T>> {
  return select(values, index, selectedByKey(key, ord, dropKey), layout, place);
}

export function selectNthUnstableByKeyObjects<T extends object, K>(
  values: Slice<T>,
  index: number,
  key: (value: T) => K,
  ord: PartialOrd<K>,
  layout: SortLayout,
  dropKey?: (key: K) => void,
): Selected<T, T> {
  return select(values, index, selectedByKey(key, ord, dropKey), layout, object);
}

const IS_SORTED_CHUNK = 33;

/**
 * `is_sorted`: from 33 elements on, chunks of 33 overlapping by one, each compared whole
 * before the next is looked at, as Rust compares them to vectorize.
 */
export function isSorted<T>(values: Slice<T>, ord: PartialOrd<T>): boolean {
  const [array, start, length] = region(values);
  const ordered = (index: number): boolean =>
    lessOrEqual(ord, at(array, start + index), at(array, start + index + 1), stdAt(SLICE_IS_SORTED_COMPARE));
  const windows = (from: number, to: number): boolean => {
    for (let index = from; index + 1 < to; index += 1) if (!ordered(index)) return false;
    return true;
  };
  if (length < IS_SORTED_CHUNK) return windows(0, length);
  let chunk = 0;
  while (chunk < length - IS_SORTED_CHUNK) {
    let sorted = true;
    for (let index = chunk; index + 1 < chunk + IS_SORTED_CHUNK; index += 1) {
      sorted = ordered(index) && sorted;
    }
    if (!sorted) return false;
    chunk += IS_SORTED_CHUNK - 1;
  }
  return windows(chunk, length);
}

export function isSortedBy<T>(values: Slice<T>, compare: (left: T, right: T) => boolean): boolean {
  const [array, start, length] = region(values);
  for (let index = 0; index + 1 < length; index += 1) {
    if (!compare(at(array, start + index), at(array, start + index + 1))) return false;
  }
  return true;
}

/** `is_sorted_by_key`: the iterator's, over the keys of the elements. */
export function isSortedByKey<T, K>(
  values: Slice<T>,
  key: (value: T) => K,
  ord: PartialOrd<K>,
  dropKey?: (key: K) => void,
): boolean {
  const [array, start, length] = region(values);
  if (length === 0) return true;
  let previous = key(at(array, start));
  return withCleanup(() => {
    for (let index = 1; index < length; index += 1) {
      const current = key(at(array, start + index));
      let ordered: boolean;
      try {
        ordered = lessOrEqual(ord, previous, current, stdAt(ITERATOR_IS_SORTED_COMPARE));
      } catch (error) {
        unwinding(error, () => dropKey?.(current));
        throw error;
      }
      if (!ordered) {
        dropKey?.(current);
        return false;
      }
      const replaced = previous;
      previous = current;
      dropKey?.(replaced);
    }
    return true;
  }, () => dropKey?.(previous));
}
