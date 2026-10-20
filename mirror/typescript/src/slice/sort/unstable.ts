// Rust's unstable sort, ipnsort (`core::slice::sort::unstable`): a quicksort that falls back to
// heapsort, with a partition and a small sort chosen by the element type's layout.
import {
  ALWAYS_INSERTION_SORT_LENGTH,
  partitionsBranchless,
  SMALL_SORT_GENERAL_SCRATCH_LENGTH,
  type SortLayout,
  unstableSmallSort,
} from "./layout.ts";
import {
  at,
  choosePivot,
  findExistingRun,
  insertionSortShiftLeft,
  type IsLess,
  lengthLog2,
  type Pivot,
  reverse,
  smallSortGeneral,
  smallSortNetwork,
  swap,
} from "./shared.ts";

/** `slice::sort::unstable::sort`. */
export function unstableSort<T>(
  values: T[],
  start: number,
  length: number,
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  if (layout.size === 0 || length < 2) return;
  if (length <= ALWAYS_INSERTION_SORT_LENGTH) {
    insertionSortShiftLeft(values, start, length, 1, isLess);
    return;
  }
  const [runLength, descending] = findExistingRun(values, start, length, isLess);
  if (runLength === length) {
    if (descending) reverse(values, start, length);
    return;
  }
  quicksort(values, start, length, undefined, 2 * lengthLog2(length), isLess, layout);
}

/** The small sort of the unstable quicksort, for a run no longer than its threshold. */
export function unstableSmallSortRun<T>(
  values: T[],
  start: number,
  length: number,
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  switch (unstableSmallSort(layout).kind) {
    case "network":
      smallSortNetwork(values, start, length, isLess);
      return;
    case "general":
      smallSortGeneral(
        values,
        start,
        length,
        new Array<T>(SMALL_SORT_GENERAL_SCRATCH_LENGTH),
        isLess,
        layout,
      );
      return;
    case "insertion":
      if (length >= 2) insertionSortShiftLeft(values, start, length, 1, isLess);
      return;
  }
}

/** `unstable::quicksort::quicksort`: past `limit` bad pivots, heapsort. */
function quicksort<T>(
  values: T[],
  initialStart: number,
  initialLength: number,
  initialAncestor: Pivot<T> | undefined,
  initialLimit: number,
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  let start = initialStart;
  let length = initialLength;
  let ancestor = initialAncestor;
  let limit = initialLimit;
  const threshold = unstableSmallSort(layout).threshold;
  for (;;) {
    if (length <= threshold) {
      unstableSmallSortRun(values, start, length, isLess, layout);
      return;
    }
    if (limit === 0) {
      heapsort(values, start, length, isLess);
      return;
    }
    limit -= 1;
    const pivotPosition = choosePivot(values, start, length, isLess);
    // A pivot equal to its predecessor is the least of what is left: what equals it goes left.
    if (ancestor !== undefined && !isLess(ancestor.value, at(values, start + pivotPosition))) {
      const numLt = partition(
        values,
        start,
        length,
        pivotPosition,
        (left, right) => !isLess(right, left),
        layout,
      );
      start += numLt + 1;
      length -= numLt + 1;
      ancestor = undefined;
      continue;
    }
    const numLt = partition(values, start, length, pivotPosition, isLess, layout);
    const pivot = { value: at(values, start + numLt) };
    quicksort(values, start, numLt, ancestor, limit, isLess, layout);
    start += numLt + 1;
    length -= numLt + 1;
    ancestor = pivot;
  }
}

/**
 * `partition`: the elements less than the one at `pivotPosition` to its left, the rest to its
 * right, and the count of the first.
 */
export function partition<T>(
  values: T[],
  start: number,
  length: number,
  pivotPosition: number,
  isLess: IsLess<T>,
  layout: SortLayout,
): number {
  if (length === 0) return 0;
  if (pivotPosition >= length) throw new Error("a partition around no element");
  swap(values, start, start + pivotPosition);
  const pivot = at(values, start);
  const numLt = partitionsBranchless(layout)
    ? partitionLomuto(values, start + 1, length - 1, pivot, isLess)
    : partitionHoare(values, start + 1, length - 1, pivot, isLess);
  if (numLt >= length) throw new Error("a partition counted past its slice");
  swap(values, start, start + numLt);
  return numLt;
}

/**
 * `partition_lomuto_branchless_cyclic`: the first element is held out, leaving a gap that
 * each step moves to the element it looked at, and that the held element fills at the end,
 * or when a comparison panics.
 */
function partitionLomuto<T>(
  values: T[],
  start: number,
  length: number,
  pivot: T,
  isLess: IsLess<T>,
): number {
  if (length === 0) return 0;
  const held = at(values, start);
  let numLt = 0;
  let gap = start;
  let filled = false;
  const step = (right: T, rightPosition: number): void => {
    const rightIsLt = isLess(right, pivot);
    const left = start + numLt;
    values[gap] = at(values, left);
    values[left] = right;
    gap = rightPosition;
    numLt += rightIsLt ? 1 : 0;
  };
  try {
    for (let right = 1; right < length; right += 1) {
      step(at(values, start + right), start + right);
    }
    const isLessHeld = isLess(held, pivot);
    const left = start + numLt;
    filled = true;
    values[gap] = at(values, left);
    values[left] = held;
    numLt += isLessHeld ? 1 : 0;
  } finally {
    if (!filled) values[gap] = held;
  }
  return numLt;
}

/** `partition_hoare_branchy_cyclic`, for types over 96 bytes. */
function partitionHoare<T>(
  values: T[],
  start: number,
  length: number,
  pivot: T,
  isLess: IsLess<T>,
): number {
  if (length === 0) return 0;
  let left = start;
  let right = start + length;
  let gap: { position: number; readonly value: T } | undefined;
  try {
    for (;;) {
      while (left < right && isLess(at(values, left), pivot)) left += 1;
      for (;;) {
        right -= 1;
        if (left >= right || isLess(at(values, right), pivot)) break;
      }
      if (left >= right) break;
      if (gap === undefined) gap = { position: right, value: at(values, left) };
      else values[gap.position] = at(values, left);
      gap.position = right;
      values[left] = at(values, right);
      left += 1;
    }
  } finally {
    if (gap !== undefined) values[gap.position] = gap.value;
  }
  return left - start;
}

/** `heapsort`, which never compares an element with one it has not looked at. */
export function heapsort<T>(values: T[], start: number, length: number, isLess: IsLess<T>): void {
  for (let index = length + Math.floor(length / 2) - 1; index >= 0; index -= 1) {
    let sift = index - length;
    if (index < length) {
      swap(values, start, start + index);
      sift = 0;
    }
    siftDown(values, start, Math.min(index, length), sift, isLess);
  }
}

function siftDown<T>(
  values: T[],
  start: number,
  length: number,
  initialNode: number,
  isLess: IsLess<T>,
): void {
  let node = initialNode;
  for (;;) {
    let child = 2 * node + 1;
    if (child >= length) return;
    if (child + 1 < length && isLess(at(values, start + child), at(values, start + child + 1))) {
      child += 1;
    }
    if (!isLess(at(values, start + node), at(values, start + child))) return;
    swap(values, start + node, start + child);
    node = child;
  }
}
