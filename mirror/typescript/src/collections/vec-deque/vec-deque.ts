import type {
  Clone,
  Debug,
  Default,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
} from "../../lang/traits.ts";
import { cloneEach, hasElement } from "../../vec/element.ts";
import { checked } from "../../vec/indexing.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Option } from "../../option/index.ts";
import { some, unwrapSome } from "../../option/option.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import type { Location } from "../../lang/location.ts";
import { stdLocations } from "../../lang/std-locations.ts";
import type { Ref } from "../../lang/ref.ts";
import { ref } from "../../lang/ref.ts";
import { ArrayIter, Iter, isPresent } from "../../iter/iter.ts";
import { collectVec } from "../../iter/collect.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { Ord as ordVec, PartialOrd as partialOrdVec } from "../../vec/records.ts";
import { writeLengthPrefix as writeLengthPrefixHasher } from "../../hash/hash.ts";
import { sliceRange } from "../../slice/range.ts";
import { SliceMut } from "../../vec/slice-mut.ts";
import { of } from "../../iter/sources.ts";
import { debugList as debugListFormatter, entriesDebugList, finishDebugList } from "../../fmt/builders.ts";
import { consume } from "../../iter/consume.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import { reserveRing, room } from "../../vec/room.ts";
import { bufferOf, capacity, capacityOverflow, type Count, exactCount, full, grownByOne, layoutOf, made, moved, reserved, reservedExactly, shrunk } from "../../vec/capacity.ts";

export class VecDeque<T> implements Iterable<T> {
  values: T[];
  constructor(values: T[]) {
    this.values = values;
  }
  [Symbol.iterator](): Iterator<T> {
    return this.values[Symbol.iterator]();
  }
}

/** `VecDeque::new`, which grows by `layout`, where the code that made it handed one. */
export function newVecDeque<T>(layout?: SortLayout): VecDeque<T> {
  return new VecDeque(made([], layout, 0));
}

/** `with_capacity`: room as a vector's, laid out as `layout` says. */
export function withCapacity<T>(capacity: Count, layout: SortLayout | undefined): VecDeque<T> {
  if (layout !== undefined) room(exactCount(capacity), layout.size);
  return new VecDeque(made([], layout, capacity));
}

/** `reserve`: its length and what is asked for must fit a `usize`, then room as a vector's. */
export function reserve<T>(deque: VecDeque<T>, additional: Count, layout: SortLayout | undefined): undefined {
  reserveRing(deque.values.length, additional, layout, stdLocations().collections.vecDequeReserve);
  return reserved(deque.values, additional);
}

/** `reserve_exact`: as `reserve`, grown to exactly the room asked for. */
export function reserveExact<T>(deque: VecDeque<T>, additional: Count, layout: SortLayout | undefined): undefined {
  reserveRing(deque.values.length, additional, layout, stdLocations().collections.vecDequeReserveExact);
  return reservedExactly(deque.values, additional);
}

/**
 * `From` of a vector, whose buffer the deque takes, of an array, which has room for exactly what
 * it holds, and `FromIterator` of anything else: a vector's own `IntoIter` and a deque's become
 * the deque in the buffer they hold, and any other iterator is gathered as a vector is.
 */
export function from<T>(values: Iterable<T>, layout?: SortLayout, dropValue?: (value: T) => void): VecDeque<T> {
  if (Array.isArray(values)) return new VecDeque(layoutOf(values) === undefined ? made(values, layout) : values);
  if (values instanceof ArrayIter) {
    const buffer = values.direct ? values.buffer : values.dequeBuffer;
    if (buffer !== undefined) return new VecDeque(made(values.takeRest(), buffer.layout, buffer.cap));
  }
  if (values instanceof Iter) return new VecDeque(collectVec(values, dropValue, layout));
  return new VecDeque(made(Array.from(values), layout));
}

/** `into_iter`: an iterator that holds the deque's buffer, which a deque collected from it keeps. */
export function intoIter<T>(deque: VecDeque<T>, dropValue?: (value: T) => void): ArrayIter<T> {
  const iterator = of(deque.values.splice(0), dropValue);
  iterator.dequeBuffer = bufferOf(deque.values);
  return iterator;
}

/** `Vec::from` of the deque: its elements, in its buffer. */
export function intoVec<T>(deque: VecDeque<T>): T[] {
  return moved(deque.values, deque.values.splice(0));
}

/** `capacity`: its buffer's, `usize::MAX` for zero-sized elements. */
export function capacityVecDeque<T>(deque: VecDeque<T>): number {
  return capacity(deque.values);
}

export function shrinkToFit<T>(deque: VecDeque<T>): undefined {
  return shrunk(deque.values, 0);
}

export function shrinkTo<T>(deque: VecDeque<T>, minimum: number): undefined {
  return shrunk(deque.values, minimum);
}

export function iterMutValue<T>(deque: VecDeque<T>): ArrayIter<T> {
  return iter(deque);
}

export function at<T>(self: VecDeque<T>, index: number): T | null {
  const value = self.values[index];
  return hasElement(self.values, index, value) ? value : null;
}

export function pushBack<T>(self: VecDeque<T>, value: T): undefined {
  grownByOne(self.values);
  self.values.push(value);
}

export function pushFront<T>(self: VecDeque<T>, value: T): undefined {
  grownByOne(self.values);
  self.values.unshift(value);
}

export function popBack<T>(self: VecDeque<T>): Option<T> {
  if (self.values.length === 0) return null;
  const value = indexVecDeque(self, self.values.length - 1);
  self.values.length -= 1;
  return some(value);
}

export function popFront<T>(self: VecDeque<T>): Option<T> {
  if (self.values.length === 0) return null;
  const value = indexVecDeque(self, 0);
  self.values.splice(0, 1);
  return some(value);
}

export function front<T>(self: VecDeque<T>): Option<T> {
  return get(self, 0);
}

export function back<T>(self: VecDeque<T>): Option<T> {
  return get(self, self.values.length - 1);
}

export function get<T>(self: VecDeque<T>, index: number): Option<T> {
  return index < 0 || index >= self.values.length
    ? null
    : some(indexVecDeque(self, index));
}

/** The element at `index`, an exact `usize` the program may hold past 2^53, which no deque reaches. */
export function indexVecDeque<T>(self: VecDeque<T>, index: number | bigint, at?: Location): T {
  const position = Number(index);
  const value = self.values[position];
  if (hasElement(self.values, position, value)) return value;
  return panic("out of bounds access", LITERAL, "report", at);
}

/** The element at `index` as a place to write, which panics where there is none. */
export function indexMutVecDeque<T>(self: VecDeque<T>, index: number | bigint, at?: Location): Ref<T> {
  indexVecDeque(self, index, at);
  const position = Number(index);
  return ref(
    () => indexVecDeque(self, position),
    (value: T) => {
      self.values[position] = value;
    },
  );
}

export function len<T>(self: VecDeque<T>): number {
  return self.values.length;
}

export function isEmpty<T>(self: VecDeque<T>): boolean {
  return self.values.length === 0;
}

export function iter<T>(self: VecDeque<T>): ArrayIter<T> {
  return of(self.values);
}

export function iterMut<T>(self: VecDeque<T>): ArrayIter<Ref<T>> {
  return of(
    self.values.map((_value, index) =>
      ref(() => indexVecDeque(self, index), (value) => {
        self.values[index] = value;
      })
    ),
  );
}

export function rotateLeft<T>(self: VecDeque<T>, middle: number): undefined {
  if (middle > self.values.length) {
    panic(`assertion failed: n <= self.len()`, LITERAL, "report", stdLocations().collections.vecDequeRotateLeft);
  }
  self.values.push(...self.values.splice(0, middle));
}

export function rotateRight<T>(self: VecDeque<T>, middle: number): undefined {
  if (middle > self.values.length) {
    panic(`assertion failed: n <= self.len()`, LITERAL, "report", stdLocations().collections.vecDequeRotateRight);
  }
  rotateLeft(self, self.values.length - middle);
}

export function makeContiguous<T>(self: VecDeque<T>): SliceMut<T> {
  return new SliceMut(self.values, 0, self.values.length);
}

export function contains<T>(self: VecDeque<T>, value: T, eq: PartialEq<T>): boolean {
  return self.values.some((candidate) => eq.eq(candidate, value, stdLocations().collections.vecDequeContainsElement));
}

export function clear<T>(self: VecDeque<T>, dropValue?: (value: T) => void): undefined {
  truncate(self, 0, dropValue);
}

export function truncate<T>(self: VecDeque<T>, length: number, dropValue?: (value: T) => void): undefined {
  if (length >= self.values.length) return undefined;
  const removed = self.values.splice(Math.max(0, length));
  if (dropValue !== undefined) for (const value of removed) dropValue(value);
}

/**
 * Rust's: the values kept are swapped toward the front past the first one rejected, and the
 * rejected ones are dropped together once every value is tested. A panic of `predicate` leaves
 * the deque as the swaps have left it.
 */
export function retain<T>(self: VecDeque<T>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  const values = self.values;
  let kept = 0;
  let current = 0;
  while (current < values.length) {
    const keep = predicate(checked(values, current));
    current += 1;
    if (!keep) break;
    kept += 1;
  }
  for (; current < values.length; current += 1) {
    if (!predicate(checked(values, current))) continue;
    const moved = checked(values, current);
    values[current] = checked(values, kept);
    values[kept] = moved;
    kept += 1;
  }
  for (const rejected of values.splice(kept)) dropValue?.(rejected);
}

/**
 * `extend`: a vector's own `IntoIter` reserved for by what it holds, a `TrustedLen` iterator by
 * its upper bound, and any other by its hint's lower bound and one more, each time the deque
 * fills, as Rust's `SpecExtend` reserves.
 */
export function extend<T>(self: VecDeque<T>, values: Iterable<T>): undefined {
  if (!(values instanceof Iter)) return consume(values, (value) => pushBack(self, value));
  if (values instanceof ArrayIter && values.direct && values.buffer !== undefined) {
    reserved(self.values, values.len());
  } else if (values.trustedLen) {
    const upper = values.sizeHint()[1];
    if (!isPresent(upper)) capacityOverflow();
    reserved(self.values, unwrapSome(upper));
  } else {
    return consume(values, (value) => {
      if (full(self.values)) reserved(self.values, values.sizeHint()[0] + 1);
      self.values.push(value);
    });
  }
  return consume(values, (value) => pushBack(self, value));
}

export function drain<T>(self: VecDeque<T>, bounds: RangeBounds<number>, dropValue?: (value: T) => void): ArrayIter<T> {
  const [start, end] = sliceRange(bounds, self.values.length, stdLocations().collections.vecDequeDrainRange);
  return of(self.values.splice(start, end - start), dropValue);
}

/** The elements from `at` on, moved into a deque of their own. */
export function splitOff<T>(self: VecDeque<T>, at: number): VecDeque<T> {
  if (at > self.values.length) panic("`at` out of bounds", LITERAL, "report", stdLocations().collections.vecDequeSplitOff);
  return new VecDeque(made(self.values.splice(at), layoutOf(self.values)));
}

/** Moves every element of `other` to the back of `self`, leaving `other` empty. */
export function append<T>(self: VecDeque<T>, other: VecDeque<T>): undefined {
  reserved(self.values, other.values.length);
  for (const value of other.values.splice(0)) self.values.push(value);
  return undefined;
}

export function PartialEqVecDeque<T>(element: PartialEq<T>): PartialEq<VecDeque<T>> {
  return {
    eq: (left, right) =>
      left.values.length === right.values.length &&
      left.values.every((value, index) =>
        element.eq(value, indexVecDeque(right, index), stdLocations().collections.vecDequeEqSlice)
      ),
  };
}

export function PartialOrdVecDeque<T>(element: PartialOrd<T>): PartialOrd<VecDeque<T>> {
  return {
    partialCmp: (left, right) =>
      partialOrdVec(element).partialCmp(left.values, right.values),
  };
}

export function OrdVecDeque<T>(element: Ord<T>): Ord<VecDeque<T>> {
  return {
    cmp: (left, right) => ordVec(element).cmp(left.values, right.values),
  };
}

/** Its length, then each element by itself: a deque's halves can split equal deques differently, so it hashes no slice at once. */
export function HashVecDeque<T>(element: Hash<T>): Hash<VecDeque<T>> {
  return {
    hash: (deque, state) => {
      writeLengthPrefixHasher(state, deque.values.length);
      for (const value of deque.values) element.hash(value, state);
      return undefined;
    },
  };
}

/** Each element cloned in order; a clone that panics drops the clones already made. */
export function CloneVecDeque<T>(element: Clone<T>, dropElement?: (value: T) => void): Clone<VecDeque<T>> {
  const cloned = (value: T) => element.clone(value, stdLocations().collections.clonedIteratorElement);
  return {
    clone: (source) => new VecDeque(made(cloneEach(source.values, cloned, dropElement), layoutOf(source.values))),
    /** Rust's: the deque cleared, then extended by a clone of each of the source's, its buffer kept. */
    cloneFrom: (target: VecDeque<T>, source: VecDeque<T>) => {
      clear(target, dropElement);
      for (const value of source.values) pushBack(target, cloned(value));
      return undefined;
    },
  };
}

export function DebugVecDeque<T>(element: Debug<T>): Debug<VecDeque<T>> {
  return {
    fmt: (deque, formatter: Formatter) => {
      const builder = debugListFormatter(formatter);
      entriesDebugList(builder, deque, element);
      finishDebugList(builder);
    },
  };
}

export function DefaultVecDeque<T>(layout?: SortLayout): Default<VecDeque<T>> {
  return { default: () => newVecDeque(layout) };
}
