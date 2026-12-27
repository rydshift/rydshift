// `BinaryHeap`, as Rust's: the same array, sifted with the same comparisons (`<=`, `>=`, `<`
// of `PartialOrd`), so the order it holds its elements in, which iteration and `Debug` show, is
// Rust's. A hole that a panicking comparison leaves is filled before the panic goes on.
import type { Clone, Debug, Default, PartialOrd } from "../../lang/traits.ts";
import { greaterOrEqual, lessOrEqual, lessThan } from "../../cmp/cmp.ts";
import { cloneEach, dropEach, hasElement } from "../../vec/element.ts";
import { unwinding, withCleanup } from "../../lang/panic.ts";
import { extend as extendVec, retain as retainVec } from "../../vec/basics.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Option } from "../../option/option.ts";
import { some, unwrapSome } from "../../option/option.ts";
import { indexRef, REF_BRAND, type Ref } from "../../lang/ref.ts";
import { indexUnchecked } from "../../vec/indexing.ts";
import { type ArrayIter, Iter } from "../../iter/iter.ts";
import { of } from "../../iter/sources.ts";
import { debugList as debugListFormatter, debugTuple as debugTupleFormatter, entriesDebugList, fieldDebugTuple, finishDebugList, finishDebugTuple } from "../../fmt/builders.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import { moveElements } from "../../lang/address.ts";
import { stdAt } from "../../lang/std-site.ts";
import {
	BINARY_HEAP_SIFT_DOWN_CHILDREN_LE,
	BINARY_HEAP_SIFT_DOWN_ELEMENT_GE,
	BINARY_HEAP_SIFT_DOWN_LAST_LT,
	BINARY_HEAP_SIFT_DOWN_TO_BOTTOM_CHILDREN_LE,
	BINARY_HEAP_SIFT_UP_LE,
	CLONE_FROM_CLONE,
	SLICE_CLONE_INTO_ELEMENT,
	VEC_CLONE_ELEMENT,
} from "../../lang/std-locations.ts";
import { reserveExact as reserveExactVec, reserve as reserveVec, room, tryReserve as tryReserveVec, tryReserveExact as tryReserveExactVec } from "../../vec/room.ts";
import type { TryReserveError } from "../try-reserve-error/try-reserve-error.ts";
import type { Result } from "../../result/result.ts";
import { bufferOf, capacity, type Count, exactCount, grownByOne, layoutOf, made, moved, reserved, shrunk } from "../../vec/capacity.ts";

export class BinaryHeap<T> implements Iterable<T> {
  values: T[] = [];
  constructor(public readonly order: PartialOrd<T>) {}
  [Symbol.iterator](): Iterator<T> {
    return this.values[Symbol.iterator]();
  }
}

/** `BinaryHeap::new`, whose vector grows by `layout`, where the code that made it handed one. */
export function newBinaryHeap<T>(order: PartialOrd<T>, layout?: SortLayout): BinaryHeap<T> {
  const heap = new BinaryHeap(order);
  heap.values = made([], layout, 0);
  return heap;
}

/** `with_capacity`: room as its vector's, laid out as `layout` says. */
export function withCapacity<T>(capacity: Count, order: PartialOrd<T>, layout: SortLayout | undefined): BinaryHeap<T> {
  if (layout !== undefined) room(exactCount(capacity), layout.size);
  const heap = new BinaryHeap(order);
  heap.values = made([], layout, capacity);
  return heap;
}

/** `reserve`: its vector's. */
export function reserve<T>(heap: BinaryHeap<T>, additional: Count, layout: SortLayout | undefined): undefined {
  return reserveVec(heap.values, additional, layout);
}

/** `reserve_exact`: its vector's. */
export function reserveExact<T>(heap: BinaryHeap<T>, additional: Count, layout: SortLayout | undefined): undefined {
  return reserveExactVec(heap.values, additional, layout);
}

/** `try_reserve` and `try_reserve_exact`: its vector's. */
export function tryReserve<T>(heap: BinaryHeap<T>, additional: Count, layout: SortLayout | undefined): Result<undefined, TryReserveError> {
  return tryReserveVec(heap.values, additional, layout);
}

export function tryReserveExact<T>(heap: BinaryHeap<T>, additional: Count, layout: SortLayout | undefined): Result<undefined, TryReserveError> {
  return tryReserveExactVec(heap.values, additional, layout);
}

/** `capacity`: its vector's. */
export function capacityBinaryHeap<T>(heap: BinaryHeap<T>): number {
  return capacity(heap.values);
}

export function shrinkToFit<T>(heap: BinaryHeap<T>): undefined {
  return shrunk(heap.values, 0);
}

export function shrinkTo<T>(heap: BinaryHeap<T>, minimum: number): undefined {
  return shrunk(heap.values, minimum);
}

/** `into_iter`: its vector's own, which holds the vector's buffer. */
export function intoIter<T>(heap: BinaryHeap<T>, dropValue?: (value: T) => void): ArrayIter<T> {
  const buffer = bufferOf(heap.values);
  const taken = bufferTaken(heap.values);
  const iterator = of(taken, dropValue);
  iterator.origin = taken;
  iterator.buffer = buffer;
  iterator.direct = true;
  return iterator;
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
      if (lessOrEqual(heap.order, element, at(heap, parent), stdAt(BINARY_HEAP_SIFT_UP_LE))) return;
      moveHole(heap, hole, parent);
    }
  });
}

/** `sift_down_range`: the element at `position` sinks below `end` while a child is above it. */
function siftDownRange<T>(heap: BinaryHeap<T>, position: number, end: number): number {
  return withHole(heap, position, (element, hole) => {
    let child = 2 * hole.position + 1;
    while (child <= Math.max(end - 2, 0)) {
      if (lessOrEqual(heap.order, at(heap, child), at(heap, child + 1), stdAt(BINARY_HEAP_SIFT_DOWN_CHILDREN_LE))) child += 1;
      if (greaterOrEqual(heap.order, element, at(heap, child), stdAt(BINARY_HEAP_SIFT_DOWN_ELEMENT_GE))) return;
      moveHole(heap, hole, child);
      child = 2 * hole.position + 1;
    }
    if (child === end - 1 && lessThan(heap.order, element, at(heap, child), stdAt(BINARY_HEAP_SIFT_DOWN_LAST_LT))) {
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
      if (lessOrEqual(heap.order, at(heap, child), at(heap, child + 1), stdAt(BINARY_HEAP_SIFT_DOWN_TO_BOTTOM_CHILDREN_LE))) child += 1;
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
/**
 * `From` of a vector, whose buffer the heap takes, and of an array, which has room for exactly
 * what it holds; anything else is gathered as a vector is.
 */
export function from<T>(values: Iterable<T>, order: PartialOrd<T>, layout?: SortLayout, dropValue?: (value: T) => void): BinaryHeap<T> {
  const heap = new BinaryHeap(order);
  heap.values = Array.isArray(values) && layoutOf(values) !== undefined ? values : made(Array.from(values), layout);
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
  grownByOne(self.values);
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

/** `peek_mut`: the guard of the greatest value, where there is one. */
export function peekMut<T>(self: BinaryHeap<T>): Option<PeekMut<T>> {
  return self.values.length === 0 ? null : new PeekMut(self);
}

/**
 * `binary_heap::PeekMut`, as Rust's: its first mutable borrow sets the rest of the heap aside
 * while the heap holds more than one, as Rust's leaks them until the guard drops, so a guard that
 * is never dropped leaves the heap holding the greatest alone. Its drop puts them back and sifts
 * the greatest down, where it was lent mutably.
 */
export class PeekMut<T> implements Ref<T> {
  /** A guard lent mutably is a `Ref` place to the greatest value. */
  readonly [REF_BRAND] = true;
  /** The heap's whole array, set aside while the greatest is lent mutably. */
  setAside: T[] | undefined = undefined;

  constructor(readonly heap: BinaryHeap<T>) {}

  /** `Deref`: the greatest value. */
  get v(): T {
    return at(this.heap, 0);
  }

  set v(value: T) {
    this.heap.values[0] = value;
  }
}

/** `DerefMut`: the guard as the place of the greatest, the rest set aside the first time there is a rest. */
export function place<T>(self: PeekMut<T>): PeekMut<T> {
  if (self.setAside === undefined && self.heap.values.length > 1) {
    self.setAside = self.heap.values;
    self.heap.values = [at(self.heap, 0)];
  }
  return self;
}

/** Puts back what a mutable borrow set aside: whether there was any. */
function restore<T>(self: PeekMut<T>): boolean {
  const whole = self.setAside;
  if (whole === undefined) return false;
  self.setAside = undefined;
  whole[0] = at(self.heap, 0);
  self.heap.values = whole;
  return true;
}

/** The drop of the guard: the greatest sifted down where it was lent mutably. */
export function dropPeekMut<T>(self: PeekMut<T>): undefined {
  if (restore(self)) siftDownRange(self.heap, 0, self.heap.values.length);
}

/** `PeekMut::refresh`: the greatest sifted down where it was lent mutably, and whether another took its place. */
export function refresh<T>(self: PeekMut<T>): boolean {
  if (!restore(self)) return false;
  return siftDownRange(self.heap, 0, self.heap.values.length) !== 0;
}

/** `PeekMut::pop`: the greatest, taken out as `pop` takes it, which a comparison that panics drops. */
export function popPeekMut<T>(self: PeekMut<T>, dropValue?: (value: T) => void): T {
  restore(self);
  return unwrapSome<T>(pop(self.heap, dropValue));
}

/** `PeekMut(greatest)`. */
export function DebugPeekMut<T>(element: Debug<T>): Debug<PeekMut<T>> {
  return {
    fmt: (guard, formatter: Formatter) => {
      const builder = debugTupleFormatter(formatter, "PeekMut");
      fieldDebugTuple(builder, guard.v, element);
      finishDebugTuple(builder);
    },
  };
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
  withCleanup(() => extendVec(self.values, values), () => rebuildTail(self, start));
}

/** `append`: the shorter heap's values added to the longer one's, which the result keeps. */
export function append<T>(self: BinaryHeap<T>, other: BinaryHeap<T>): undefined {
  if (self.values.length < other.values.length) [self.values, other.values] = [other.values, self.values];
  const start = self.values.length;
  reserved(self.values, other.values.length);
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
  return bufferTaken(self.values);
}

/** What `values` holds, given up in the buffer it lies in. */
function bufferTaken<T>(values: T[]): T[] {
  const taken = moved(values, values.splice(0));
  moveElements(values, taken);
  return taken;
}

/** `into_vec`: its vector, in its buffer. */
export function intoVec<T>(self: BinaryHeap<T>): T[] {
  return bufferTaken(self.values);
}

/** `Clone`: the vector cloned as it is, in the heap's order, as a vector's clone is. */
export function CloneBinaryHeap<T>(element: Clone<T>, dropElement?: (value: T) => void): Clone<BinaryHeap<T>> {
  return {
    clone: (source) => {
      const heap = newBinaryHeap(source.order);
      heap.values = made(cloneEach(source.values, (value) => element.clone(value, stdAt(VEC_CLONE_ELEMENT)), dropElement), layoutOf(source.values));
      return heap;
    },
    /**
     * Rust's, its vector's `clone_from`: the elements both hold each cloned from the source's in place, those past the
     * source's dropped, and a clone of each of the rest pushed.
     */
    cloneFrom: (target: BinaryHeap<T>, source: BinaryHeap<T>) => {
      const common = Math.min(target.values.length, source.values.length);
      for (let index = 0; index < common; index += 1) {
        const from = indexUnchecked(source.values, index);
        const cloneFrom = element.cloneFrom;
        if (cloneFrom !== undefined) {
          cloneFrom(indexRef(target.values, index), from, stdAt(SLICE_CLONE_INTO_ELEMENT));
        } else {
          const replaced = indexUnchecked(target.values, index);
          target.values[index] = element.clone(from, stdAt(CLONE_FROM_CLONE));
          dropElement?.(replaced);
        }
      }
      if (target.values.length > common && dropElement !== undefined) {
        dropEach(target.values.splice(common), dropElement);
      } else {
        target.values.splice(common);
      }
      for (const value of source.values.slice(common)) {
        grownByOne(target.values);
        target.values.push(element.clone(value, stdAt(VEC_CLONE_ELEMENT)));
      }
      return undefined;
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

export function DefaultBinaryHeap<T>(order: PartialOrd<T>, layout?: SortLayout): Default<BinaryHeap<T>> {
  return { default: () => newBinaryHeap(order, layout) };
}

/** `extend_reserve`: `reserve`, of a heap that keeps its elements' layout. */
export function extendReserve<T>(heap: BinaryHeap<T>, additional: Count): undefined {
  return reserve(heap, additional, undefined);
}
