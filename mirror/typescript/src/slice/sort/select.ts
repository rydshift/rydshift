// Rust's selection (`core::slice::sort::select`): the element that belongs at an index, put
// there, with the lesser ones before it and the greater after.
import { FORMATTED, panic } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import { SELECT_NTH_UNSTABLE_INDEX } from "../../lang/std-locations.ts";
import type { SortLayout } from "./layout.ts";
import {
  at,
  choosePivot,
  insertionSortShiftLeft,
  type IsLess,
  type Pivot,
  swap,
} from "./shared.ts";
import { partition } from "./unstable.ts";

const INSERTION_SORT_THRESHOLD = 16;

/** `partition_at_index`. */
export function partitionAtIndex<T>(
  values: T[],
  start: number,
  length: number,
  index: number,
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  if (index >= length) {
    panic(`partition_at_index index ${index} greater than length of slice ${length}`, FORMATTED, "report", stdAt(SELECT_NTH_UNSTABLE_INDEX));
  }
  if (layout.size === 0) return;
  if (index === length - 1) {
    swap(values, start + maxIndex(values, start, length, isLess), start + index);
  } else if (index === 0) {
    swap(values, start + minIndex(values, start, length, isLess), start + index);
  } else {
    partitionAtIndexLoop(values, start, length, index, isLess, layout);
  }
}

function partitionAtIndexLoop<T>(
  values: T[],
  initialStart: number,
  initialLength: number,
  initialIndex: number,
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  let start = initialStart;
  let length = initialLength;
  let index = initialIndex;
  let ancestor: Pivot<T> | undefined;
  let limit = 16;
  for (;;) {
    if (length <= INSERTION_SORT_THRESHOLD) {
      if (length >= 2) insertionSortShiftLeft(values, start, length, 1, isLess);
      return;
    }
    if (limit === 0) {
      medianOfMedians(values, start, length, index, isLess, layout);
      return;
    }
    limit -= 1;
    const pivotPosition = choosePivot(values, start, length, isLess);
    if (ancestor !== undefined && !isLess(ancestor.value, at(values, start + pivotPosition))) {
      const middle = partition(
        values,
        start,
        length,
        pivotPosition,
        (left, right) => !isLess(right, left),
        layout,
      ) + 1;
      if (middle > index) return;
      start += middle;
      length -= middle;
      index -= middle;
      ancestor = undefined;
      continue;
    }
    const middle = partition(values, start, length, pivotPosition, isLess, layout);
    if (middle < index) {
      ancestor = { value: at(values, start + middle) };
      start += middle + 1;
      length -= middle + 1;
      index -= middle + 1;
    } else if (middle > index) {
      length = middle;
    } else {
      return;
    }
  }
}

/** The position of the first least element, as `reduce` finds it. */
function minIndex<T>(values: readonly T[], start: number, length: number, isLess: IsLess<T>): number {
  let found = 0;
  for (let index = 1; index < length; index += 1) {
    if (isLess(at(values, start + index), at(values, start + found))) found = index;
  }
  return found;
}

/** The position of the last greatest element, as `reduce` finds it. */
function maxIndex<T>(values: readonly T[], start: number, length: number, isLess: IsLess<T>): number {
  let found = 0;
  for (let index = 1; index < length; index += 1) {
    if (isLess(at(values, start + found), at(values, start + index))) found = index;
  }
  return found;
}

function medianOfMedians<T>(
  values: T[],
  initialStart: number,
  initialLength: number,
  initialIndex: number,
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  let start = initialStart;
  let length = initialLength;
  let index = initialIndex;
  for (;;) {
    if (length <= INSERTION_SORT_THRESHOLD) {
      if (length >= 2) insertionSortShiftLeft(values, start, length, 1, isLess);
      return;
    }
    if (index === length - 1) {
      swap(values, start + maxIndex(values, start, length, isLess), start + index);
      return;
    }
    if (index === 0) {
      swap(values, start + minIndex(values, start, length, isLess), start + index);
      return;
    }
    const middle = medianOfNinthers(values, start, length, isLess, layout);
    if (middle === index) return;
    if (middle > index) {
      length = middle;
    } else {
      start += middle + 1;
      length -= middle + 1;
      index -= middle + 1;
    }
  }
}

function medianOfNinthers<T>(
  values: T[],
  start: number,
  length: number,
  isLess: IsLess<T>,
  layout: SortLayout,
): number {
  const fraction = length <= 1024
    ? Math.floor(length / 12)
    : length <= 128 * 1024
    ? Math.floor(length / 64)
    : Math.floor(length / 1024);
  const pivot = Math.floor(fraction / 2);
  const low = Math.floor(length / 2) - pivot;
  const high = fraction + low;
  const gap = Math.floor((length - 9 * fraction) / 4);
  let before = low - 4 * fraction - gap;
  let after = high + gap;
  for (let middle = low; middle < high; middle += 1) {
    ninther(
      values,
      start,
      isLess,
      [before, middle - fraction, after, before + 1, middle, after + 1, before + 2, middle + fraction, after + 2],
    );
    before += 3;
    after += 3;
  }
  medianOfMedians(values, start + low, fraction, pivot, isLess, layout);
  return partition(values, start, length, low + pivot, isLess, layout);
}

/** `ninther`: puts the median of medians of the nine positions at the fifth. */
function ninther<T>(
  values: T[],
  start: number,
  isLess: IsLess<T>,
  positions: readonly [number, number, number, number, number, number, number, number, number],
): void {
  const less = (left: number, right: number): boolean =>
    isLess(at(values, start + left), at(values, start + right));
  const [first, second, third, fourth, fifth, sixth, seventh, eighth, ninth] = positions;
  let lowMedian = medianIndex(less, first, second, third);
  let highMedian = medianIndex(less, seventh, eighth, ninth);
  if (less(highMedian, lowMedian)) [lowMedian, highMedian] = [highMedian, lowMedian];
  let low = fourth;
  let high = sixth;
  if (less(high, low)) [low, high] = [high, low];
  if (less(fifth, low)) {
    // The middle median is below the middle trio: the trio's lowest is the candidate.
  } else if (less(high, fifth)) {
    low = high;
  } else {
    if (less(fifth, lowMedian)) swap(values, start + fifth, start + lowMedian);
    else if (less(highMedian, fifth)) swap(values, start + fifth, start + highMedian);
    return;
  }
  if (less(low, lowMedian)) low = lowMedian;
  else if (less(highMedian, low)) low = highMedian;
  swap(values, start + low, start + fifth);
}

/** `median_idx`: the position of the median of the three. */
function medianIndex(
  less: (left: number, right: number) => boolean,
  initialFirst: number,
  middle: number,
  initialLast: number,
): number {
  let first = initialFirst;
  let last = initialLast;
  if (less(last, first)) [first, last] = [last, first];
  if (less(last, middle)) return last;
  if (less(middle, first)) return first;
  return middle;
}
