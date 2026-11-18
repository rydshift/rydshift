// What Rust's stable and unstable sorts share (`core::slice::sort::shared`): runs, pivots and
// the small sorts. Every function works on `values` from `start`, its positions absolute, so a
// comparison that panics leaves the slice exactly as Rust's guards leave it.
import { LITERAL, panic } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import { SORT_ORDER_VIOLATION } from "../../lang/std-locations.ts";
import { hasElement } from "../../vec/element.ts";
import type { SortLayout } from "./layout.ts";

/** A comparison as Rust's sorts take it: whether `left` orders before `right`. */
export type IsLess<T> = (left: T, right: T) => boolean;

/** A pivot a later partition is compared against, apart from the absence of one. */
export interface Pivot<T> {
  readonly value: T;
}

/** The element at `index`, which a sort reads only where it has written one. */
export function at<T>(values: readonly T[], index: number): T {
  const value = values[index];
  if (hasElement(values, index, value)) return value;
  throw new Error(`a sort read position ${index}, which holds nothing`);
}

export function copy<T>(
  source: readonly T[],
  from: number,
  target: T[],
  to: number,
  count: number,
): void {
  for (let offset = 0; offset < count; offset += 1) {
    target[to + offset] = at(source, from + offset);
  }
}

export function swap<T>(values: T[], left: number, right: number): void {
  const held = at(values, left);
  values[left] = at(values, right);
  values[right] = held;
}

export function reverse<T>(values: T[], start: number, length: number): void {
  for (let left = start, right = start + length - 1; left < right; left += 1, right -= 1) {
    swap(values, left, right);
  }
}

/** `(length | 1).ilog2()`, for a length below 2^32. */
export function lengthLog2(length: number): number {
  return 31 - Math.clz32(length | 1);
}

export function panicOnOrdViolation(): never {
  return panic("user-provided comparison function does not correctly implement a total order", LITERAL, "report", stdAt(SORT_ORDER_VIOLATION));
}

/** `insert_tail`: sorts `begin..=tail`, of which `begin..tail` is sorted. */
export function insertTail<T>(values: T[], begin: number, tail: number, isLess: IsLess<T>): void {
  let sift = tail - 1;
  if (!isLess(at(values, tail), at(values, sift))) return;
  const held = at(values, tail);
  let gap = tail;
  try {
    for (;;) {
      values[gap] = at(values, sift);
      gap = sift;
      if (sift === begin) break;
      sift -= 1;
      if (!isLess(held, at(values, sift))) break;
    }
  } finally {
    values[gap] = held;
  }
}

/** `insertion_sort_shift_left`: sorts the `length` elements, the first `offset` sorted. */
export function insertionSortShiftLeft<T>(
  values: T[],
  start: number,
  length: number,
  offset: number,
  isLess: IsLess<T>,
): void {
  if (offset === 0 || offset > length) throw new Error("an insertion sort past its slice");
  for (let tail = start + offset; tail !== start + length; tail += 1) {
    insertTail(values, start, tail, isLess);
  }
}

/** `find_existing_run`: how long the sorted run at the start is, and whether it descends. */
export function findExistingRun<T>(
  values: readonly T[],
  start: number,
  length: number,
  isLess: IsLess<T>,
): [number, boolean] {
  if (length < 2) return [length, false];
  let runLength = 2;
  const descending = isLess(at(values, start + 1), at(values, start));
  if (descending) {
    while (
      runLength < length &&
      isLess(at(values, start + runLength), at(values, start + runLength - 1))
    ) runLength += 1;
  } else {
    while (
      runLength < length &&
      !isLess(at(values, start + runLength), at(values, start + runLength - 1))
    ) runLength += 1;
  }
  return [runLength, descending];
}

const PSEUDO_MEDIAN_REC_THRESHOLD = 64;

/** `choose_pivot`: the position, from `start`, of a pseudomedian of the slice. */
export function choosePivot<T>(
  values: readonly T[],
  start: number,
  length: number,
  isLess: IsLess<T>,
): number {
  if (length < 8) throw new Error("a pivot chosen from fewer than eight elements");
  const eighth = Math.floor(length / 8);
  const first = start;
  const middle = start + eighth * 4;
  const last = start + eighth * 7;
  const chosen = length < PSEUDO_MEDIAN_REC_THRESHOLD
    ? median3(values, first, middle, last, isLess)
    : median3Rec(values, first, middle, last, eighth, isLess);
  return chosen - start;
}

function median3Rec<T>(
  values: readonly T[],
  first: number,
  middle: number,
  last: number,
  count: number,
  isLess: IsLess<T>,
): number {
  if (count * 8 < PSEUDO_MEDIAN_REC_THRESHOLD) return median3(values, first, middle, last, isLess);
  const eighth = Math.floor(count / 8);
  return median3(
    values,
    median3Rec(values, first, first + eighth * 4, first + eighth * 7, eighth, isLess),
    median3Rec(values, middle, middle + eighth * 4, middle + eighth * 7, eighth, isLess),
    median3Rec(values, last, last + eighth * 4, last + eighth * 7, eighth, isLess),
    isLess,
  );
}

function median3<T>(
  values: readonly T[],
  first: number,
  middle: number,
  last: number,
  isLess: IsLess<T>,
): number {
  const firstBelowMiddle = isLess(at(values, first), at(values, middle));
  const firstBelowLast = isLess(at(values, first), at(values, last));
  if (firstBelowMiddle === firstBelowLast) {
    const middleBelowLast = isLess(at(values, middle), at(values, last));
    return middleBelowLast !== firstBelowMiddle ? last : middle;
  }
  return first;
}

/** `sort4_stable`: the four elements at `from`, sorted into `target` at `to`. */
function sort4Stable<T>(
  source: readonly T[],
  from: number,
  target: T[],
  to: number,
  isLess: IsLess<T>,
): void {
  // Two ordered pairs, then their least and greatest, then the two left between.
  const firstSwapped = isLess(at(source, from + 1), at(source, from));
  const secondSwapped = isLess(at(source, from + 3), at(source, from + 2));
  const firstLow = from + (firstSwapped ? 1 : 0);
  const firstHigh = from + (firstSwapped ? 0 : 1);
  const secondLow = from + 2 + (secondSwapped ? 1 : 0);
  const secondHigh = from + 2 + (secondSwapped ? 0 : 1);
  const secondLowLeast = isLess(at(source, secondLow), at(source, firstLow));
  const firstHighGreatest = isLess(at(source, secondHigh), at(source, firstHigh));
  const min = secondLowLeast ? secondLow : firstLow;
  const max = firstHighGreatest ? firstHigh : secondHigh;
  const unknownLeft = secondLowLeast ? firstLow : firstHighGreatest ? secondLow : firstHigh;
  const unknownRight = firstHighGreatest ? secondHigh : secondLowLeast ? firstHigh : secondLow;
  const crossed = isLess(at(source, unknownRight), at(source, unknownLeft));
  const low = crossed ? unknownRight : unknownLeft;
  const high = crossed ? unknownLeft : unknownRight;
  target[to] = at(source, min);
  target[to + 1] = at(source, low);
  target[to + 2] = at(source, high);
  target[to + 3] = at(source, max);
}

/** `sort8_stable`, through eight places of `scratch` from `scratchFrom`. */
function sort8Stable<T>(
  source: readonly T[],
  from: number,
  target: T[],
  to: number,
  scratch: T[],
  scratchFrom: number,
  isLess: IsLess<T>,
): void {
  sort4Stable(source, from, scratch, scratchFrom, isLess);
  sort4Stable(source, from + 4, scratch, scratchFrom + 4, isLess);
  bidirectionalMerge(scratch, scratchFrom, 8, target, to, isLess);
}

/** `bidirectional_merge`: merges both sorted halves of `source` from both ends into `target`. */
function bidirectionalMerge<T>(
  source: readonly T[],
  from: number,
  length: number,
  target: T[],
  to: number,
  isLess: IsLess<T>,
): void {
  const half = Math.floor(length / 2);
  let left = from;
  let right = from + half;
  let out = to;
  let leftBack = from + half - 1;
  let rightBack = from + length - 1;
  let outBack = to + length - 1;
  for (let step = 0; step < half; step += 1) {
    const upLeft = !isLess(at(source, right), at(source, left));
    target[out] = at(source, upLeft ? left : right);
    right += upLeft ? 0 : 1;
    left += upLeft ? 1 : 0;
    out += 1;
    const downLeft = !isLess(at(source, rightBack), at(source, leftBack));
    target[outBack] = at(source, downLeft ? rightBack : leftBack);
    rightBack -= downLeft ? 1 : 0;
    leftBack -= downLeft ? 0 : 1;
    outBack -= 1;
  }
  const leftEnd = leftBack + 1;
  const rightEnd = rightBack + 1;
  if (length % 2 !== 0) {
    const leftRemains = left < leftEnd;
    target[out] = at(source, leftRemains ? left : right);
    left += leftRemains ? 1 : 0;
    right += leftRemains ? 0 : 1;
  }
  if (left !== leftEnd || right !== rightEnd) panicOnOrdViolation();
}

/** `small_sort_general_with_scratch`, which needs sixteen places of `scratch` beyond `length`. */
export function smallSortGeneral<T>(
  values: T[],
  start: number,
  length: number,
  scratch: T[],
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  if (length < 2) return;
  if (scratch.length < length + 16) throw new Error("a small sort without its scratch");
  const half = Math.floor(length / 2);
  let presorted: number;
  if (layout.size <= 16 && length >= 16) {
    sort8Stable(values, start, scratch, 0, scratch, length, isLess);
    sort8Stable(values, start + half, scratch, half, scratch, length + 8, isLess);
    presorted = 8;
  } else if (length >= 8) {
    sort4Stable(values, start, scratch, 0, isLess);
    sort4Stable(values, start + half, scratch, half, isLess);
    presorted = 4;
  } else {
    scratch[0] = at(values, start);
    scratch[half] = at(values, start + half);
    presorted = 1;
  }
  for (const offset of [0, half]) {
    const desired = offset === 0 ? half : length - half;
    for (let index = presorted; index < desired; index += 1) {
      scratch[offset + index] = at(values, start + offset + index);
      insertTail(scratch, offset, offset + index, isLess);
    }
  }
  let merged = false;
  try {
    bidirectionalMerge(scratch, 0, length, values, start, isLess);
    merged = true;
  } finally {
    if (!merged) copy(scratch, 0, values, start, length);
  }
}

const NETWORK_9: readonly (readonly [number, number])[] = [
  [0, 3], [1, 7], [2, 5], [4, 8], [0, 7], [2, 4], [3, 8], [5, 6], [0, 2], [1, 3], [4, 5],
  [7, 8], [1, 4], [3, 6], [5, 7], [0, 1], [2, 4], [3, 5], [6, 8], [2, 3], [4, 5], [6, 7],
  [1, 2], [3, 4], [5, 6],
];

const NETWORK_13: readonly (readonly [number, number])[] = [
  [0, 12], [1, 10], [2, 9], [3, 7], [5, 11], [6, 8], [1, 6], [2, 3], [4, 11], [7, 9],
  [8, 10], [0, 4], [1, 2], [3, 6], [7, 8], [9, 10], [11, 12], [4, 6], [5, 9], [8, 11],
  [10, 12], [0, 5], [3, 8], [4, 7], [6, 11], [9, 10], [0, 1], [2, 5], [6, 9], [7, 8],
  [10, 11], [1, 3], [2, 4], [5, 6], [9, 10], [1, 2], [3, 4], [5, 7], [6, 8], [2, 3],
  [4, 5], [6, 7], [8, 9], [3, 4], [5, 6],
];

/** `sort9_optimal` and `sort13_optimal`: a sorting network over the region at `start`. */
function sortNetwork<T>(
  values: T[],
  start: number,
  network: readonly (readonly [number, number])[],
  isLess: IsLess<T>,
): void {
  for (const [first, second] of network) {
    if (isLess(at(values, start + second), at(values, start + first))) {
      swap(values, start + first, start + second);
    }
  }
}

/** `small_sort_network`, for a `Copy` type of at most eight bytes. */
export function smallSortNetwork<T>(
  values: T[],
  start: number,
  length: number,
  isLess: IsLess<T>,
): void {
  if (length < 2) return;
  if (length > 32) throw new Error("a network sort of more than thirty-two elements");
  const half = Math.floor(length / 2);
  const noMerge = length < 18;
  let regionStart = start;
  let regionLength = noMerge ? length : half;
  for (;;) {
    let presorted = 1;
    if (regionLength >= 13) {
      sortNetwork(values, regionStart, NETWORK_13, isLess);
      presorted = 13;
    } else if (regionLength >= 9) {
      sortNetwork(values, regionStart, NETWORK_9, isLess);
      presorted = 9;
    }
    insertionSortShiftLeft(values, regionStart, regionLength, presorted, isLess);
    if (noMerge) return;
    if (regionStart !== start) break;
    regionStart = start + half;
    regionLength = length - half;
  }
  const merged = new Array<T>(length);
  bidirectionalMerge(values, start, length, merged, 0, isLess);
  copy(merged, 0, values, start, length);
}
