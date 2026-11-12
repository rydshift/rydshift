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
import { fits, reserveRing } from "../../vec/room.ts";
import { reservation, type TryReserveError } from "../try-reserve-error/try-reserve-error.ts";
import type { Result } from "../../result/index.ts";
import { DequeIter } from "./iter.ts";
import {
  type Buffer, bufferOf, capacity as bufferCapacity, type Count, exactCount, growBufferByOne, layoutOf, madeBuffer,
  made, moved, reserveBuffer, reserveBufferExactly, shrinkBuffer, triedBuffer, zeroSizedBuffer,
} from "../../vec/capacity.ts";

const USIZE_MAX = (1n << 64n) - 1n;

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
  reserveRing(deque.len, additional, layout, stdLocations().collections.vecDequeReserveExact);
  return reserved(deque, additional, (buffer) => reserveBufferExactly(buffer, deque.len, additional));
}

/**
 * `try_reserve` and `try_reserve_exact`: room as `reserve` makes it, or, where its length and
 * what is asked for overflow or cannot be laid out, a `TryReserveError` and the deque as it was.
 */
export function tryReserve<T>(deque: VecDeque<T>, additional: Count, layout: SortLayout | undefined): Result<undefined, TryReserveError> {
  return reservation(triedRing(deque, additional, layout, false));
}

export function tryReserveExact<T>(deque: VecDeque<T>, additional: Count, layout: SortLayout | undefined): Result<undefined, TryReserveError> {
  return reservation(triedRing(deque, additional, layout, true));
}

function triedRing<T>(deque: VecDeque<T>, additional: Count, layout: SortLayout | undefined, exactly: boolean): boolean {
  const wanted = BigInt(deque.len) + exactCount(additional);
  if (wanted > USIZE_MAX) return false;
  if (zeroSized(deque) || wanted <= BigInt(deque.ring.length)) return true;
  if (deque.buffer === undefined ? layout !== undefined && !fits(wanted, layout.size) : !triedBuffer(deque.buffer, deque.len, additional, exactly)) {
    return false;
  }
  const oldCapacity = deque.ring.length;
  capacityIncreased(deque, oldCapacity, deque.len + Number(exactCount(additional)));
  return true;
}

/** `shrink_to_fit` and `shrink_to`: what is past the new capacity moved into it first, as Rust
 * moves it. */
export function shrinkToFit<T>(deque: VecDeque<T>): undefined {
  return shrinkTo(deque, 0);
}

export function shrinkTo<T>(deque: VecDeque<T>, minimum: number): undefined {
  const buffer = deque.buffer;
  if (buffer === undefined || zeroSized(deque)) return undefined;
  const target = Math.max(minimum, deque.len);
  if (buffer.cap <= target) return undefined;
  const end = deque.head + deque.len;
  const tailOutside = end > target && end <= deque.ring.length;
  if (deque.len === 0) {
    deque.head = 0;
  } else if (deque.head >= target && tailOutside) {
    copySlots(deque, deque.head, 0, deque.len);
    deque.head = 0;
  } else if (deque.head < target && tailOutside) {
    copySlots(deque, target, 0, end - target);
  } else if (deque.head > deque.ring.length - deque.len) {
    const headLength = deque.ring.length - deque.head;
    const newHead = target - headLength;
    copySlots(deque, deque.head, newHead, headLength);
    deque.head = newHead;
  }
  deque.ring.length = target;
  return shrinkBuffer(buffer, deque.len, minimum);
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
