// Rust's stable sort, driftsort (`core::slice::sort::stable`): runs found or made, merged in
// the order powersort chooses, with a stable quicksort for what has no run of its own.
import {
  ALWAYS_INSERTION_SORT_LENGTH,
  SMALL_SORT_GENERAL_SCRATCH_LENGTH,
  type SortLayout,
  stableSmallSort,
} from "./layout.ts";
import {
  at,
  choosePivot,
  copy,
  findExistingRun,
  insertionSortShiftLeft,
  type IsLess,
  lengthLog2,
  type Pivot,
  reverse,
  smallSortGeneral,
} from "./shared.ts";

const MAX_FULL_ALLOC_BYTES = 8_000_000;
const STACK_SCRATCH_BYTES = 4096;
const MIN_SQRT_RUN_LENGTH = 64;

/** A logical run: its length, and whether it is sorted yet. */
interface Run {
  readonly length: number;
  readonly sorted: boolean;
}

/** `slice::sort::stable::sort`. */
export function stableSort<T>(
  values: T[],
  start: number,
  length: number,
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  // Values of a type with no size are all equal.
  if (layout.size === 0 || length < 2) return;
  if (length <= ALWAYS_INSERTION_SORT_LENGTH) {
    insertionSortShiftLeft(values, start, length, 1, isLess);
    return;
  }
  // The scratch is as long as Rust's: four kilobytes on the stack when that holds what the
  // sort asks for, and otherwise what it asks for.
  const allocation = Math.max(
    length - Math.floor(length / 2),
    Math.min(length, Math.floor(MAX_FULL_ALLOC_BYTES / Number(layout.size))),
    SMALL_SORT_GENERAL_SCRATCH_LENGTH,
  );
  const stack = Math.floor(STACK_SCRATCH_BYTES / Number(layout.size));
  const scratch = new Array<T>(stack >= allocation ? stack : allocation);
  const eager = length <= stableSmallSort(layout).threshold * 2;
  driftSort(values, start, length, scratch, eager, isLess, layout);
}

/** `drift::sort`: when `eager`, only small sorts and merges. */
function driftSort<T>(
  values: T[],
  start: number,
  length: number,
  scratch: T[],
  eager: boolean,
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  if (length < 2) return;
  const scale = mergeTreeScaleFactor(length);
  const minGoodRunLength = length <= MIN_SQRT_RUN_LENGTH * MIN_SQRT_RUN_LENGTH
    ? Math.min(length - Math.floor(length / 2), MIN_SQRT_RUN_LENGTH)
    : sqrtApprox(length);
  const runs: Run[] = [];
  const depths: number[] = [];
  let scan = 0;
  let previous: Run = { length: 0, sorted: true };
  for (;;) {
    let next: Run = { length: 0, sorted: true };
    let desiredDepth = 0;
    if (scan < length) {
      next = createRun(
        values,
        start + scan,
        length - scan,
        scratch,
        minGoodRunLength,
        eager,
        isLess,
        layout,
      );
      desiredDepth = mergeTreeDepth(scan - previous.length, scan, scan + next.length, scale);
    }
    for (;;) {
      const left = runs.at(-1);
      const depth = depths.at(-1);
      if (runs.length <= 1 || left === undefined || depth === undefined || depth < desiredDepth) {
        break;
      }
      runs.pop();
      depths.pop();
      const merged = left.length + previous.length;
      previous = logicalMerge(
        values,
        start + scan - merged,
        merged,
        scratch,
        left,
        previous,
        isLess,
        layout,
      );
    }
    runs.push(previous);
    depths.push(desiredDepth);
    if (scan >= length) break;
    scan += next.length;
    previous = next;
  }
  if (!previous.sorted) stableQuicksort(values, start, length, scratch, isLess, layout);
}

/** `ceil(2^62 / length)`, which rescales a position to the merge tree's number line. */
function mergeTreeScaleFactor(length: number): bigint {
  const count = BigInt(length);
  return ((1n << 62n) + count - 1n) / count;
}

/** The depth the merge node between `left..middle` and `middle..right` wants. */
function mergeTreeDepth(left: number, middle: number, right: number, scale: bigint): number {
  const leftPoint = BigInt.asUintN(64, scale * BigInt(left + middle));
  const rightPoint = BigInt.asUintN(64, scale * BigInt(middle + right));
  const differing = leftPoint ^ rightPoint;
  const high = Number(differing >> 32n);
  return high !== 0 ? Math.clz32(high) : 32 + Math.clz32(Number(differing & 0xffff_ffffn));
}

/** `sqrt_approx`: `2^ceil(log2(n) / 2)` refined once by Newton's method. */
function sqrtApprox(length: number): number {
  const shift = Math.ceil(lengthLog2(length) / 2);
  return Math.floor((2 ** shift + Math.floor(length / 2 ** shift)) / 2);
}

/** `logical_merge`: two runs merge lazily unless one is sorted or they outgrow the scratch. */
function logicalMerge<T>(
  values: T[],
  start: number,
  length: number,
  scratch: T[],
  left: Run,
  right: Run,
  isLess: IsLess<T>,
  layout: SortLayout,
): Run {
  if (length <= scratch.length && !left.sorted && !right.sorted) {
    return { length, sorted: false };
  }
  if (!left.sorted) stableQuicksort(values, start, left.length, scratch, isLess, layout);
  if (!right.sorted) {
    stableQuicksort(values, start + left.length, length - left.length, scratch, isLess, layout);
  }
  merge(values, start, length, scratch, left.length, isLess);
  return { length, sorted: true };
}

/** `create_run`: a run already there that is long enough, or one made or left to make. */
function createRun<T>(
  values: T[],
  start: number,
  length: number,
  scratch: T[],
  minGoodRunLength: number,
  eager: boolean,
  isLess: IsLess<T>,
  layout: SortLayout,
): Run {
  if (length >= minGoodRunLength) {
    const [runLength, descending] = findExistingRun(values, start, length, isLess);
    if (runLength >= minGoodRunLength) {
      if (descending) reverse(values, start, runLength);
      return { length: runLength, sorted: true };
    }
  }
  if (eager) {
    const eagerLength = Math.min(stableSmallSort(layout).threshold, length);
    quicksort(values, start, eagerLength, scratch, 0, undefined, isLess, layout);
    return { length: eagerLength, sorted: true };
  }
  return { length: Math.min(minGoodRunLength, length), sorted: false };
}

function stableQuicksort<T>(
  values: T[],
  start: number,
  length: number,
  scratch: T[],
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  quicksort(values, start, length, scratch, 2 * lengthLog2(length), undefined, isLess, layout);
}

/** `stable::quicksort::quicksort`: past `limit` bad pivots, an eager driftsort. */
function quicksort<T>(
  values: T[],
  initialStart: number,
  initialLength: number,
  scratch: T[],
  initialLimit: number,
  initialAncestor: Pivot<T> | undefined,
  isLess: IsLess<T>,
  layout: SortLayout,
): void {
  let start = initialStart;
  let length = initialLength;
  let limit = initialLimit;
  let leftAncestor = initialAncestor;
  const small = stableSmallSort(layout);
  for (;;) {
    if (length <= small.threshold) {
      if (small.kind === "general") {
        smallSortGeneral(values, start, length, scratch, isLess, layout);
      } else if (length >= 2) insertionSortShiftLeft(values, start, length, 1, isLess);
      return;
    }
    if (limit === 0) {
      driftSort(values, start, length, scratch, true, isLess, layout);
      return;
    }
    limit -= 1;
    const pivotPosition = choosePivot(values, start, length, isLess);
    // A copy of the pivot for the partition to its right is sound only for a `Freeze` type.
    const pivot: Pivot<T> | undefined = layout.freeze
      ? { value: at(values, start + pivotPosition) }
      : undefined;
    let equalPartition = leftAncestor !== undefined &&
      !isLess(leftAncestor.value, at(values, start + pivotPosition));
    let leftLength = 0;
    if (!equalPartition) {
      leftLength = stablePartition(values, start, length, scratch, pivotPosition, false, isLess);
      equalPartition = leftLength === 0;
    }
    if (equalPartition) {
      const middle = stablePartition(
        values,
        start,
        length,
        scratch,
        pivotPosition,
        true,
        (left, right) => !isLess(right, left),
      );
      start += middle;
      length -= middle;
      leftAncestor = undefined;
      continue;
    }
    quicksort(
      values,
      start + leftLength,
      length - leftLength,
      scratch,
      limit,
      pivot,
      isLess,
      layout,
    );
    length = leftLength;
  }
}

/**
 * `stable_partition`: the elements less than the pivot, in order, then the rest, in order. It
 * writes into the scratch and leaves the slice untouched until every comparison is made.
 */
function stablePartition<T>(
  values: T[],
  start: number,
  length: number,
  scratch: T[],
  pivotPosition: number,
  pivotGoesLeft: boolean,
  isLess: IsLess<T>,
): number {
  if (scratch.length < length || pivotPosition >= length) {
    throw new Error("a stable partition without its scratch");
  }
  const pivot = at(values, start + pivotPosition);
  let numLeft = 0;
  let back = length;
  let scan = 0;
  const partitionOne = (towardsLeft: boolean): void => {
    back -= 1;
    scratch[(towardsLeft ? 0 : back) + numLeft] = at(values, start + scan);
    numLeft += towardsLeft ? 1 : 0;
    scan += 1;
  };
  let loopEnd = pivotPosition;
  for (;;) {
    while (scan < loopEnd) partitionOne(isLess(at(values, start + scan), pivot));
    if (loopEnd === length) break;
    // The pivot is never compared with itself.
    partitionOne(pivotGoesLeft);
    loopEnd = length;
  }
  copy(scratch, 0, values, start, numLeft);
  for (let index = 0; index < length - numLeft; index += 1) {
    values[start + numLeft + index] = at(scratch, length - 1 - index);
  }
  return numLeft;
}

/**
 * `merge`: merges the sorted `start..start + middle` and the rest, the shorter one copied into
 * the scratch. However it ends, what of that copy is left fills the gap it leaves.
 */
function merge<T>(
  values: T[],
  start: number,
  length: number,
  scratch: T[],
  middle: number,
  isLess: IsLess<T>,
): void {
  if (middle === 0 || middle >= length || scratch.length < Math.min(middle, length - middle)) {
    return;
  }
  const leftShorter = middle <= length - middle;
  const saved = leftShorter ? start : start + middle;
  let savedStart = 0;
  let savedEnd = leftShorter ? middle : length - middle;
  copy(values, saved, scratch, 0, savedEnd);
  let gap = saved;
  try {
    if (leftShorter) {
      let right = start + middle;
      const rightEnd = start + length;
      while (savedStart !== savedEnd && right !== rightEnd) {
        const takeLeft = !isLess(at(values, right), at(scratch, savedStart));
        values[gap] = takeLeft ? at(scratch, savedStart) : at(values, right);
        savedStart += takeLeft ? 1 : 0;
        right += takeLeft ? 0 : 1;
        gap += 1;
      }
    } else {
      let out = start + length;
      for (;;) {
        const left = gap - 1;
        const right = savedEnd - 1;
        out -= 1;
        const takeLeft = isLess(at(scratch, right), at(values, left));
        values[out] = takeLeft ? at(values, left) : at(scratch, right);
        gap = left + (takeLeft ? 0 : 1);
        savedEnd = right + (takeLeft ? 1 : 0);
        if (gap === start || savedEnd === 0) break;
      }
    }
  } finally {
    copy(scratch, savedStart, values, gap, savedEnd - savedStart);
  }
}
