// `BinaryHeap`, as Rust's: the same array, sifted with the same comparisons (`<=`, `>=`, `<`
// of `PartialOrd`), so the order it holds its elements in, which iteration and `Debug` show, is
// Rust's. A hole that a panicking comparison leaves is filled before the panic goes on.
import type { Clone, Debug, Default, PartialOrd } from "../../lang/traits.ts";
import { greaterOrEqual, lessOrEqual, lessThan } from "../../cmp/cmp.ts";
import { cloneEach, dropEach, hasElement } from "../../vec/element.ts";
import { unwinding, withCleanup } from "../../lang/panic.ts";
import { retain as retainVec } from "../../vec/basics.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Option } from "../../option/index.ts";
import { some } from "../../option/option.ts";
import { type ArrayIter, Iter } from "../../iter/iter.ts";
import { of } from "../../iter/sources.ts";
import { debugList as debugListFormatter, entriesDebugList, finishDebugList } from "../../fmt/fmt.ts";
import { consume } from "../../iter/consume.ts";

export class BinaryHeap<T> implements Iterable<T> {
  values: T[] = [];
  constructor(public readonly order: PartialOrd<T>) {}
  [Symbol.iterator](): Iterator<T> {
    return this.values[Symbol.iterator]();
  }
}

export function newBinaryHeap<T>(order: PartialOrd<T>): BinaryHeap<T> {
  return new BinaryHeap(order);
}

export function withCapacity<T>(_capacity: number, order: PartialOrd<T>): BinaryHeap<T> {
  return newBinaryHeap(order);
}

function at<T>(heap: BinaryHeap<T>, index: number): T {
  const value = heap.values[index];
  if (hasElement(heap.values, index, value)) return value;
  throw new Error(`a heap read position ${index}, which holds nothing`);
}

/**
 * Runs `step` on the element at `position` taken out, which `step` moves a hole through; the
 * element fills the hole where `step` leaves it, or where a panic does.
 */
function withHole<T>(
  heap: BinaryHeap<T>,
  position: number,
  step: (element: T, hole: { position: number }) => void,
): number {
  const element = at(heap, position);
  const hole = { position };
  try {
    step(element, hole);
  } finally {
    heap.values[hole.position] = element;
  }
  return hole.position;
}

function moveHole<T>(heap: BinaryHeap<T>, hole: { position: number }, to: number): void {
  heap.values[hole.position] = at(heap, to);
  hole.position = to;
}

/** `sift_up`: the element at `position` rises while it is above its parent. */
function siftUp<T>(heap: BinaryHeap<T>, start: number, position: number): number {
  return withHole(heap, position, (element, hole) => {
    while (hole.position > start) {
      const parent = Math.floor((hole.position - 1) / 2);
      if (lessOrEqual(heap.order, element, at(heap, parent))) return;
      moveHole(heap, hole, parent);
    }
  });
}

/** `sift_down_range`: the element at `position` sinks below `end` while a child is above it. */
function siftDownRange<T>(heap: BinaryHeap<T>, position: number, end: number): number {
  return withHole(heap, position, (element, hole) => {
    let child = 2 * hole.position + 1;
    while (child <= Math.max(end - 2, 0)) {
      if (lessOrEqual(heap.order, at(heap, child), at(heap, child + 1))) child += 1;
      if (greaterOrEqual(heap.order, element, at(heap, child))) return;
      moveHole(heap, hole, child);
      child = 2 * hole.position + 1;
    }
    if (child === end - 1 && lessThan(heap.order, element, at(heap, child))) {
      moveHole(heap, hole, child);
    }
  });
}

/** `sift_down_to_bottom`: down to a leaf along the greater children, then up again. */
function siftDownToBottom<T>(heap: BinaryHeap<T>, position: number): void {
  const end = heap.values.length;
  const bottom = withHole(heap, position, (_element, hole) => {
    let child = 2 * hole.position + 1;
    while (child <= Math.max(end - 2, 0)) {
      if (lessOrEqual(heap.order, at(heap, child), at(heap, child + 1))) child += 1;
      moveHole(heap, hole, child);
      child = 2 * hole.position + 1;
    }
    if (child === end - 1) moveHole(heap, hole, child);
  });
  siftUp(heap, position, bottom);
}

function rebuild<T>(heap: BinaryHeap<T>): void {
  for (let node = Math.floor(heap.values.length / 2) - 1; node >= 0; node -= 1) {
    siftDownRange(heap, node, heap.values.length);
  }
}

/** `rebuild_tail`: the elements from `start` on sifted up, or the whole heap rebuilt, whichever Rust reckons cheaper. */
function rebuildTail<T>(heap: BinaryHeap<T>, start: number): void {
  const length = heap.values.length;
  if (start === length) return;
  const tail = length - start;
  const better = start < tail
    ? true
    : length <= 2048
    ? 2 * length < tail * (31 - Math.clz32(start))
    : 2 * length < tail * 11;
  if (better) rebuild(heap);
  else for (let index = start; index < heap.values.length; index += 1) siftUp(heap, 0, index);
}

/**
 * `From<Vec<T>>` and `FromIterator`: the values as they come, then rebuilt. A comparison that
 * panics drops the heap, and every value in it.
 */
export function from<T>(values: Iterable<T>, order: PartialOrd<T>, dropValue?: (value: T) => void): BinaryHeap<T> {
  const heap = newBinaryHeap(order);
  heap.values = Array.from(values);
  dropping(heap, dropValue, () => rebuild(heap));
  return heap;
}

/** Runs `operation`, which consumes the heap: a panic in it drops what the heap holds. */
function dropping<T>(heap: BinaryHeap<T>, dropValue: ((value: T) => void) | undefined, operation: () => void): void {
  try {
    operation();
  } catch (error) {
    unwinding(error, () => {
      if (dropValue !== undefined) dropEach(heap.values.splice(0), dropValue);
    });
    throw error;
  }
}

export function push<T>(self: BinaryHeap<T>, value: T): undefined {
  self.values.push(value);
  siftUp(self, 0, self.values.length - 1);
}

/** The greatest value, its place taken by the last; a panic while that one sinks drops the greatest. */
export function pop<T>(self: BinaryHeap<T>, dropValue?: (value: T) => void): Option<T> {
  if (self.values.length === 0) return null;
  const last = self.values.length - 1;
  let item = at(self, last);
  self.values.length = last;
  if (self.values.length !== 0) {
    const top = at(self, 0);
    self.values[0] = item;
    item = top;
    try {
      siftDownToBottom(self, 0);
    } catch (error) {
      unwinding(error, () => dropValue?.(item));
      throw error;
    }
  }
  return some(item);
}

export function peek<T>(self: BinaryHeap<T>): Option<T> {
  return self.values.length === 0 ? null : some(at(self, 0));
}

export function len<T>(self: BinaryHeap<T>): number {
  return self.values.length;
}

export function isEmpty<T>(self: BinaryHeap<T>): boolean {
  return self.values.length === 0;
}

export function iter<T>(self: BinaryHeap<T>): ArrayIter<T> {
  return of(self.values);
}

export function clear<T>(self: BinaryHeap<T>, dropValue?: (value: T) => void): undefined {
  const removed = self.values.splice(0);
  if (dropValue !== undefined) dropEach(removed, dropValue);
}

export function drain<T>(self: BinaryHeap<T>, dropValue?: (value: T) => void): ArrayIter<T> {
  return of(self.values.splice(0), dropValue);
}

/** `retain`: the vector's, then the heap rebuilt from the first value removed, however it ends. */
export function retain<T>(self: BinaryHeap<T>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  let firstRemoved = self.values.length;
  let index = 0;
  withCleanup(() => retainVec(self.values, (value) => {
    const keep = predicate(value);
    if (!keep && index < firstRemoved) firstRemoved = index;
    index += 1;
    return keep;
  }, dropValue), () => rebuildTail(self, firstRemoved));
}

/** `extend`: the values appended, then the heap rebuilt from where they start, however it ends. */
export function extend<T>(self: BinaryHeap<T>, values: Iterable<T>): undefined {
  const start = self.values.length;
  withCleanup(() => consume(values, (value) => self.values.push(value)), () => rebuildTail(self, start));
}

/** `append`: the shorter heap's values added to the longer one's, which the result keeps. */
export function append<T>(self: BinaryHeap<T>, other: BinaryHeap<T>): undefined {
  if (self.values.length < other.values.length) [self.values, other.values] = [other.values, self.values];
  const start = self.values.length;
  self.values.push(...other.values.splice(0));
  rebuildTail(self, start);
}

/** `into_sorted_vec`: the greatest swapped to the end, again and again; a panic drops the heap. */
export function intoSortedVec<T>(self: BinaryHeap<T>, dropValue?: (value: T) => void): T[] {
  dropping(self, dropValue, () => {
    for (let end = self.values.length - 1; end > 0; end -= 1) {
      const greatest = at(self, 0);
      self.values[0] = at(self, end);
      self.values[end] = greatest;
      siftDownRange(self, 0, end);
    }
  });
  return self.values.splice(0);
}

export function intoVec<T>(self: BinaryHeap<T>): T[] {
  return self.values.splice(0);
}

/** `Clone`: the vector cloned as it is, in the heap's order, as a vector's clone is. */
export function CloneBinaryHeap<T>(element: Clone<T>, dropElement?: (value: T) => void): Clone<BinaryHeap<T>> {
  return {
    clone: (source) => {
      const heap = newBinaryHeap(source.order);
      heap.values = cloneEach(source.values, (value) => element.clone(value), dropElement);
      return heap;
    },
  };
}

export function DebugBinaryHeap<T>(element: Debug<T>): Debug<BinaryHeap<T>> {
  return {
    fmt: (heap, formatter: Formatter) => {
      const builder = debugListFormatter(formatter);
      entriesDebugList(builder, heap, element);
      finishDebugList(builder);
    },
  };
}

export function DefaultBinaryHeap<T>(order: PartialOrd<T>): Default<BinaryHeap<T>> {
  return { default: () => newBinaryHeap(order) };
}
