// `VecDeque<T>`: Rust's ring. Its buffer is the deque's capacity of slots, its elements from `head`
// on, wrapping round, and each operation moves them where Rust's moves them, so the two slices
// `as_slices` shows, and what reads them, are Rust's. Where nothing handed the elements' layout the
// capacity is unknown and nothing can read where the elements are: the ring then grows as the
// runtime likes. Zero-sized elements take no room: they are held in order, and the head is kept as
// Rust keeps it in a capacity of `usize::MAX`, which the slices read. A slot no element is in is a
// hole of the array.
import { hasElement } from "../../vec/element.ts";
import type { Option } from "../../option/option.ts";
import { some } from "../../option/option.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import type { Location } from "../../lang/location.ts";
import { moveElements } from "../../lang/address.ts";
import { stdAt } from "../../lang/std-site.ts";
import { VEC_DEQUE_RESERVE, VEC_DEQUE_RESERVE_EXACT, VEC_DEQUE_SLICE_RANGES } from "../../lang/std-locations.ts";
import { ref, type Ref } from "../../lang/ref.ts";
import { ArrayIter, Iter } from "../../iter/iter.ts";
import { collectVec } from "../../iter/collect.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { sliceRange } from "../../slice/range.ts";
import { SliceMut } from "../../vec/slice-mut.ts";
import { of } from "../../iter/sources.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import { fits, reserveRing } from "../../vec/room.ts";
import { reservation, type TryReserveError } from "../try-reserve-error/try-reserve-error.ts";
import type { Result } from "../../result/result.ts";
import { DequeIter } from "./iter.ts";
import {
  type Buffer, bufferOf, capacity as bufferCapacity, type Count, exactCount, growBufferByOne, layoutOf, madeBuffer,
  made, moved, reserveBuffer, reserveBufferExactly, shrinkBuffer, triedBuffer, zeroSizedBuffer,
} from "../../vec/capacity.ts";

const USIZE_MAX = (1n << 64n) - 1n;

export class VecDeque<T> implements Iterable<T> {
  constructor(
    /** The ring of slots; a deque of zero-sized elements holds them in order here. */
    public ring: T[],
    public head: number,
    public len: number,
    /** What it grows by, and its cap, where the code that made it handed its elements' layout. */
    public buffer: Buffer | undefined,
    /** Where a deque of zero-sized elements begins, in Rust's capacity of `usize::MAX`. */
    public zeroHead: bigint = 0n,
  ) {}

  *[Symbol.iterator](): Generator<T, undefined, undefined> {
    for (let index = 0; index < this.len; index += 1) yield element(this, index);
    return undefined;
  }
}

/** `elements` from `head` on, in a buffer of `buffer`'s cap, as a vector's buffer or a deque's own
 * becomes a deque's: a ring the size of the capacity where it is known. */
export function ringOf<T>(elements: readonly T[], head: number, buffer: Buffer | undefined): VecDeque<T> {
  if (buffer !== undefined && zeroSizedBuffer(buffer)) return new VecDeque([...elements], 0, elements.length, buffer);
  const size = buffer === undefined ? head + elements.length : buffer.cap;
  const ring: T[] = [];
  ring.length = size;
  elements.forEach((value, offset) => {
    const position = head + offset;
    ring[position < size ? position : position - size] = value;
  });
  return new VecDeque(ring, head, elements.length, buffer);
}

/** `deque`, made of the buffer whose elements `origin` holds or gave up, which lie where they did. */
function inBuffer<T>(deque: VecDeque<T>, origin: readonly T[] | SliceMut<T> | undefined): VecDeque<T> {
  if (Array.isArray(origin)) moveElements(origin, deque.ring);
  return deque;
}

/** Whether the deque's elements take no room. */
export function zeroSized<T>(deque: VecDeque<T>): boolean {
  return deque.buffer !== undefined && zeroSizedBuffer(deque.buffer);
}

/** `index`, at most twice round the ring, brought into it. */
export function wrap<T>(deque: VecDeque<T>, index: number): number {
  return index >= deque.ring.length ? index - deque.ring.length : index;
}

/** `wrap_sub`: `index` moved back `amount` round the ring. */
export function wrapSub<T>(deque: VecDeque<T>, index: number, amount: number): number {
  const moved = index - amount;
  return moved < 0 ? moved + deque.ring.length : moved;
}

/** Where the element `index` from the front is in the ring. */
export function slot<T>(deque: VecDeque<T>, index: number): number {
  return zeroSized(deque) ? index : wrap(deque, deque.head + index);
}

/** The element in the slot `position`, which holds one. */
export function held<T>(deque: VecDeque<T>, position: number): T {
  const value = deque.ring[position];
  if (hasElement(deque.ring, position, value)) return value;
  throw new Error("rydshift: a deque's element is missing");
}

/** The element `index` from the front, which there is. */
export function element<T>(deque: VecDeque<T>, index: number): T {
  return held(deque, slot(deque, index));
}

/** The elements, front to back. */
export function elements<T>(deque: VecDeque<T>): T[] {
  return Array.from({ length: deque.len }, (_slot, index) => element(deque, index));
}

/** `wrap_copy`: `length` elements from the slot `source` on to the slot `destination` on, both
 * wrapping round the ring, as a move of overlapping places moves them. */
export function wrapCopy<T>(deque: VecDeque<T>, source: number, destination: number, length: number): undefined {
  if (zeroSized(deque) || source === destination || length === 0) return undefined;
  const taken = Array.from({ length }, (_slot, offset) => held(deque, wrap(deque, source + offset)));
  taken.forEach((value, offset) => {
    deque.ring[wrap(deque, destination + offset)] = value;
  });
  return undefined;
}

/** `copy`: `length` slots from `source` on to `destination` on, none wrapping. */
export function copySlots<T>(deque: VecDeque<T>, source: number, destination: number, length: number): undefined {
  if (source === destination || length === 0) return undefined;
  const taken = Array.from({ length }, (_slot, offset) => held(deque, source + offset));
  taken.forEach((value, offset) => {
    deque.ring[destination + offset] = value;
  });
  return undefined;
}

/** The ring brought to the deque's capacity, where it is known, or to `needed` slots at least where
 * it is not, then its elements moved as Rust's `handle_capacity_increase` moves them. */
function capacityIncreased<T>(deque: VecDeque<T>, oldCapacity: number, needed: number): undefined {
  if (zeroSized(deque)) return undefined;
  const size = deque.buffer === undefined ? Math.max(needed, deque.ring.length * 2, 4) : deque.buffer.cap;
  if (size <= deque.ring.length) return undefined;
  deque.ring.length = size;
  if (deque.head <= oldCapacity - deque.len) return undefined;
  const headLength = oldCapacity - deque.head;
  const tailLength = deque.len - headLength;
  if (headLength > tailLength && size - oldCapacity >= tailLength) {
    copySlots(deque, 0, oldCapacity, tailLength);
  } else {
    const newHead = size - headLength;
    copySlots(deque, deque.head, newHead, headLength);
    deque.head = newHead;
  }
  return undefined;
}

/** Whether the deque holds as many elements as it has room for. */
function isFull<T>(deque: VecDeque<T>): boolean {
  return zeroSized(deque) ? BigInt(deque.len) === USIZE_MAX : deque.len === deque.ring.length;
}

/** `grow`: the buffer grown as `RawVec::grow_one` grows a full one. */
export function grow<T>(deque: VecDeque<T>): undefined {
  const oldCapacity = deque.ring.length;
  if (deque.buffer !== undefined) growBufferByOne(deque.buffer, deque.len);
  return capacityIncreased(deque, oldCapacity, deque.len + 1);
}

/** `VecDeque::new`, which grows by `layout`, where the code that made it handed one. */
export function newVecDeque<T>(layout?: SortLayout): VecDeque<T> {
  return ringOf<T>([], 0, layout === undefined ? undefined : madeBuffer(layout, 0));
}

/** `with_capacity`: room as a vector's, laid out as `layout` says. */
export function withCapacity<T>(capacity: Count, layout: SortLayout | undefined): VecDeque<T> {
  return ringOf<T>([], 0, layout === undefined ? undefined : madeBuffer(layout, capacity));
}

/** Room for `additional` more by `grown`, where the deque has less: zero-sized elements always
 * have it. */
function reserved<T>(deque: VecDeque<T>, additional: Count, grown: (buffer: Buffer) => undefined): undefined {
  if (zeroSized(deque) || BigInt(deque.len) + exactCount(additional) <= BigInt(deque.ring.length)) return undefined;
  const oldCapacity = deque.ring.length;
  if (deque.buffer !== undefined) grown(deque.buffer);
  return capacityIncreased(deque, oldCapacity, deque.len + Number(exactCount(additional)));
}

/** `reserve`: its length and what is asked for must fit a `usize`, then room as a vector's. */
export function reserve<T>(deque: VecDeque<T>, additional: Count, layout: SortLayout | undefined): undefined {
  reserveRing(deque.len, additional, layout, stdAt(VEC_DEQUE_RESERVE));
  return reserved(deque, additional, (buffer) => reserveBuffer(buffer, deque.len, additional));
}

/** `reserve_exact`: as `reserve`, grown to exactly the room asked for. */
export function reserveExact<T>(deque: VecDeque<T>, additional: Count, layout: SortLayout | undefined): undefined {
  reserveRing(deque.len, additional, layout, stdAt(VEC_DEQUE_RESERVE_EXACT));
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
 * the deque in the buffer they hold, from where what they have left begins, and any other
 * iterator is gathered as a vector is.
 */
export function from<T>(values: Iterable<T>, layout?: SortLayout, dropValue?: (value: T) => void): VecDeque<T> {
  if (Array.isArray(values)) {
    return inBuffer(ringOf(values, 0, bufferOf(layoutOf(values) === undefined ? made(values, layout) : values)), values);
  }
  if (values instanceof ArrayIter) {
    if (values.direct && values.buffer !== undefined) {
      const head = values.front;
      return inBuffer(ringOf(values.takeRest(), head, values.buffer), values.origin);
    }
    if (values.dequeBuffer !== undefined) {
      const consumed = values.front;
      const buffer = values.dequeBuffer;
      const deque = ringOf(values.takeRest(), 0, buffer);
      if (zeroSized(deque)) {
        // Each element consumed was a `pop_front`, which moves the head one along the ring of
        // `usize::MAX` slots: one `wrap_add` of them all would wrap at `2 ** 64` instead.
        deque.zeroHead = (values.dequeHead + BigInt(consumed)) % USIZE_MAX;
        return deque;
      }
      const size = deque.ring.length;
      return inBuffer(ringOf(elements(deque), size === 0 ? 0 : (Number(values.dequeHead) + consumed) % size, buffer), values.origin);
    }
  }
  if (values instanceof Iter) {
    const vector = collectVec(values, dropValue, layout);
    return inBuffer(ringOf(vector, 0, bufferOf(vector)), vector);
  }
  const gathered = made(Array.from(values), layout);
  return ringOf(gathered, 0, bufferOf(gathered));
}

/** `into_iter`: an iterator that holds the deque's buffer and where its elements begin, which a
 * deque collected from it keeps. */
export function intoIter<T>(deque: VecDeque<T>, dropValue?: (value: T) => void): ArrayIter<T> {
  const iterator = of(elements(deque), dropValue);
  iterator.dequeBuffer = deque.buffer === undefined ? undefined : { layout: deque.buffer.layout, cap: deque.buffer.cap };
  iterator.dequeHead = zeroSized(deque) ? deque.zeroHead : BigInt(deque.head);
  iterator.origin = deque.ring;
  forget(deque);
  return iterator;
}

/** `Vec::from` of the deque: its elements, made contiguous, in its buffer. */
export function intoVec<T>(deque: VecDeque<T>): T[] {
  const vector = elements(deque);
  if (deque.buffer !== undefined) made(vector, deque.buffer.layout, deque.buffer.cap);
  moveElements(deque.ring, vector);
  forget(deque);
  return vector;
}

/** Forgets every element without dropping one, for what moved them elsewhere; the buffer stays. */
export function forget<T>(deque: VecDeque<T>): undefined {
  const size = zeroSized(deque) ? 0 : deque.ring.length;
  deque.ring = [];
  deque.ring.length = size;
  deque.head = 0;
  deque.zeroHead = 0n;
  deque.len = 0;
  return undefined;
}

/** `capacity`: its buffer's, `usize::MAX` for zero-sized elements. */
export function capacityVecDeque<T>(deque: VecDeque<T>): number {
  if (deque.buffer === undefined) return bufferCapacity([]);
  return zeroSized(deque) ? 2 ** 64 : deque.buffer.cap;
}

/** `wrap_add` and `wrap_sub` of zero-sized elements, in Rust's capacity of `usize::MAX`. */
export function zeroWrapAdd(index: bigint, amount: bigint): bigint {
  const moved = BigInt.asUintN(64, index + amount);
  return moved >= USIZE_MAX ? moved - USIZE_MAX : moved;
}

export function zeroWrapSub(index: bigint, amount: bigint): bigint {
  return zeroWrapAdd(BigInt.asUintN(64, index - amount), USIZE_MAX);
}

export function pushBack<T>(self: VecDeque<T>, value: T): undefined {
  if (isFull(self)) grow(self);
  if (zeroSized(self)) self.ring.push(value);
  else self.ring[slot(self, self.len)] = value;
  self.len += 1;
  return undefined;
}

export function pushFront<T>(self: VecDeque<T>, value: T): undefined {
  if (isFull(self)) grow(self);
  if (zeroSized(self)) {
    self.zeroHead = zeroWrapSub(self.zeroHead, 1n);
    self.ring.unshift(value);
  } else {
    self.head = wrapSub(self, self.head, 1);
    self.ring[self.head] = value;
  }
  self.len += 1;
  return undefined;
}

export function popBack<T>(self: VecDeque<T>): Option<T> {
  if (self.len === 0) return null;
  self.len -= 1;
  if (zeroSized(self)) {
    const value = held(self, self.ring.length - 1);
    self.ring.pop();
    return some(value);
  }
  const position = slot(self, self.len);
  const value = held(self, position);
  delete self.ring[position];
  return some(value);
}

export function popFront<T>(self: VecDeque<T>): Option<T> {
  if (self.len === 0) return null;
  self.len -= 1;
  if (zeroSized(self)) {
    self.zeroHead = zeroWrapAdd(self.zeroHead, 1n);
    const value = held(self, 0);
    self.ring.shift();
    return some(value);
  }
  const value = held(self, self.head);
  delete self.ring[self.head];
  self.head = wrap(self, self.head + 1);
  return some(value);
}

export function front<T>(self: VecDeque<T>): Option<T> {
  return get(self, 0);
}

export function back<T>(self: VecDeque<T>): Option<T> {
  return self.len === 0 ? null : get(self, self.len - 1);
}

export function get<T>(self: VecDeque<T>, index: number): Option<T> {
  return index < 0 || index >= self.len ? null : some(element(self, index));
}

/** The place of the element `index` from the front, which there is. */
export function place<T>(self: VecDeque<T>, index: number): Ref<T> {
  return ref(() => element(self, index), (value: T) => {
    self.ring[slot(self, index)] = value;
  });
}

export function getMut<T>(self: VecDeque<T>, index: number): Option<Ref<T>> {
  return index < 0 || index >= self.len ? null : some(place(self, index));
}

export function frontMut<T>(self: VecDeque<T>): Option<Ref<T>> {
  return getMut(self, 0);
}

export function backMut<T>(self: VecDeque<T>): Option<Ref<T>> {
  return self.len === 0 ? null : getMut(self, self.len - 1);
}

/** The element at `index`, an exact `usize` the program may hold past 2^53, which no deque reaches. */
export function indexVecDeque<T>(self: VecDeque<T>, index: number | bigint, at?: Location): T {
  const position = Number(index);
  if (position >= 0 && position < self.len) return element(self, position);
  return panic("out of bounds access", LITERAL, "report", at);
}

/** The element at `index` as a place to write, which panics where there is none. */
export function indexMutVecDeque<T>(self: VecDeque<T>, index: number | bigint, at?: Location): Ref<T> {
  indexVecDeque(self, index, at);
  return place(self, Number(index));
}

export function len<T>(self: VecDeque<T>): number {
  return self.len;
}

export function isEmpty<T>(self: VecDeque<T>): boolean {
  return self.len === 0;
}

export function iter<T>(self: VecDeque<T>): ArrayIter<T> {
  return new DequeIter(elements(self), firstLength(self, 0, self.len), "Iter");
}

export function iterMut<T>(self: VecDeque<T>): ArrayIter<Ref<T>> {
  const places = Array.from({ length: self.len }, (_slot, index) => place(self, index));
  return new DequeIter(places, firstLength(self, 0, self.len), "IterMut");
}

/** `iter_mut` of a deque of objects, which are changed where they are. */
export function iterMutValue<T>(deque: VecDeque<T>): ArrayIter<T> {
  return new DequeIter(elements(deque), firstLength(deque, 0, deque.len), "IterMut");
}

/** `slice_ranges`: where the elements `start..end` are in the ring, before its end and from its
 * start. */
function sliceRanges<T>(deque: VecDeque<T>, start: number, end: number): [[number, number], [number, number]] {
  const length = end - start;
  if (length === 0) return [[0, 0], [0, 0]];
  if (zeroSized(deque)) {
    const headLength = USIZE_MAX - zeroWrapAdd(deque.zeroHead, BigInt(start));
    if (BigInt(length) <= headLength) return [[start, end], [0, 0]];
    const split = start + Number(headLength);
    return [[start, split], [split, end]];
  }
  const wrappedStart = slot(deque, start);
  const headLength = deque.ring.length - wrappedStart;
  if (headLength >= length) return [[wrappedStart, wrappedStart + length], [0, 0]];
  return [[wrappedStart, deque.ring.length], [0, length - headLength]];
}

/** How many of the elements `start..end` are before the ring's end: where a deque's iterator of
 * them splits. */
export function firstLength<T>(deque: VecDeque<T>, start: number, end: number): number {
  const [front] = sliceRanges(deque, start, end);
  return front[1] - front[0];
}

/** `as_slices`: the elements before the ring's end, then those from its start. */
export function asSlices<T>(self: VecDeque<T>): [SliceMut<T>, SliceMut<T>] {
  const [front, back] = sliceRanges(self, 0, self.len);
  return [new SliceMut(self.ring, front[0], front[1]), new SliceMut(self.ring, back[0], back[1])];
}

/** `as_mut_slices`: the same slices, written where they are. */
export function asMutSlices<T>(self: VecDeque<T>): [SliceMut<T>, SliceMut<T>] {
  return asSlices(self);
}

/** `range` and `range_mut`: the elements at the positions `bounds` names, which must be in it. */
export function range<T>(self: VecDeque<T>, bounds: RangeBounds<number>): ArrayIter<T> {
  const [start, end] = sliceRange(bounds, self.len, stdAt(VEC_DEQUE_SLICE_RANGES));
  const elementsIn = Array.from({ length: end - start }, (_slot, offset) => element(self, start + offset));
  return new DequeIter(elementsIn, firstLength(self, start, end), "Iter");
}

export function rangeMut<T>(self: VecDeque<T>, bounds: RangeBounds<number>): ArrayIter<Ref<T>> {
  const [start, end] = sliceRange(bounds, self.len, stdAt(VEC_DEQUE_SLICE_RANGES));
  const places = Array.from({ length: end - start }, (_slot, offset) => place(self, start + offset));
  return new DequeIter(places, firstLength(self, start, end), "IterMut");
}

/** `extend_reserve`: `reserve`, of a deque that keeps its elements' layout. */
export function extendReserve<T>(deque: VecDeque<T>, additional: Count): undefined {
  return reserve(deque, additional, undefined);
}
