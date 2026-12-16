// What moves a deque's elements in its ring, each as Rust's moves them: an insertion and a removal
// move the shorter side, a rotation moves the fewer elements round, `make_contiguous` joins the
// two slices by Rust's cases, and what grows the deque reserves as Rust's does first.
import type { Ordering } from "../../cmp/cmp.ts";
import { LITERAL, panic, unwinding } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import {
	DEQUE_BINARY_SEARCH_BY_BACK_CALLED,
	DEQUE_RETAIN_MUT_BACK_CALLED,
	DEQUE_RETAIN_MUT_FRONT_CALLED,
	REPEAT_NNEXT_CLONE,
	VEC_DEQUE_CONTAINS_ELEMENT,
	VEC_DEQUE_EXTEND_HELD_NEXT,
	VEC_DEQUE_EXTEND_NEXT,
	VEC_DEQUE_EXTEND_SIZE_HINT,
	VEC_DEQUE_INSERT,
	VEC_DEQUE_ROTATE_LEFT,
	VEC_DEQUE_ROTATE_RIGHT,
	VEC_DEQUE_SPLIT_OFF,
	VEC_DEQUE_SWAP_FIRST,
	VEC_DEQUE_SWAP_SECOND,
} from "../../lang/std-locations.ts";
import { at, calledAt } from "../../lang/tracked.ts";
import type { Clone, Ord, PartialEq } from "../../lang/traits.ts";
import type { Ref } from "../../lang/ref.ts";
import type { Option } from "../../option/option.ts";
import { ArrayIter, Iter, isPresent, saturatingAdd } from "../../iter/iter.ts";
import { consume } from "../../iter/consume.ts";
import { some, unwrapSome } from "../../option/option.ts";
import { binarySearchBy as sliceBinarySearchBy, partitionPoint as slicePartitionPoint } from "../../vec/algorithms.ts";
import { dropEach } from "../../vec/element.ts";
import { capacityOverflow } from "../../vec/capacity.ts";
import { SliceMut } from "../../vec/slice-mut.ts";
import { length as sliceLength } from "../../vec/indexing.ts";
import {
  asSlices, copySlots, element, elements, forget, frontMut, backMut, grow, held, place, popBack, popFront,
  pushBack, reserve, ringOf, slot, type VecDeque, wrap, wrapCopy, wrapSub, zeroSized, zeroWrapAdd, zeroWrapSub,
} from "./vec-deque.ts";

type Searched = { ok: true; value: number } | { ok: false; error: number };

function swapAt<T>(self: VecDeque<T>, first: number, second: number): undefined {
  const left = slot(self, first);
  const right = slot(self, second);
  const value = held(self, left);
  self.ring[left] = held(self, right);
  self.ring[right] = value;
  return undefined;
}

/** `swap`: the elements at `first` and `second`, which must be in the deque. */
export function swap<T>(self: VecDeque<T>, first: number, second: number): undefined {
  if (first >= self.len) panic("assertion failed: i < self.len()", LITERAL, "report", stdAt(VEC_DEQUE_SWAP_FIRST));
  if (second >= self.len) panic("assertion failed: j < self.len()", LITERAL, "report", stdAt(VEC_DEQUE_SWAP_SECOND));
  return swapAt(self, first, second);
}

export function swapRemoveFront<T>(self: VecDeque<T>, index: number): Option<T> {
  if (index < self.len && index !== 0) swapAt(self, index, 0);
  else if (index >= self.len) return null;
  return popFront(self);
}

export function swapRemoveBack<T>(self: VecDeque<T>, index: number): Option<T> {
  if (self.len > 0 && index < self.len - 1) swapAt(self, index, self.len - 1);
  else if (index >= self.len) return null;
  return popBack(self);
}

/** `insert`: `value` at `index`, which may be the end, the elements on its shorter side moved to
 * make room. */
export function insert<T>(self: VecDeque<T>, index: number, value: T): undefined {
  if (index > self.len) panic("index out of bounds", LITERAL, "report", stdAt(VEC_DEQUE_INSERT));
  if (zeroSized(self) ? false : self.len === self.ring.length) grow(self);
  const after = self.len - index;
  if (zeroSized(self)) {
    if (after >= index) self.zeroHead = zeroWrapSub(self.zeroHead, 1n);
    self.ring.splice(index, 0, value);
    self.len += 1;
    return undefined;
  }
  if (after < index) {
    wrapCopy(self, slot(self, index), slot(self, index + 1), after);
  } else {
    const oldHead = self.head;
    self.head = wrapSub(self, self.head, 1);
    wrapCopy(self, oldHead, self.head, index);
  }
  self.len += 1;
  self.ring[slot(self, index)] = value;
  return undefined;
}

/** `remove`: the element at `index`, where there is one, the elements on its shorter side moved
 * over it. */
export function remove<T>(self: VecDeque<T>, index: number): Option<T> {
  if (index >= self.len) return null;
  const after = self.len - index - 1;
  if (zeroSized(self)) {
    if (after >= index) self.zeroHead = zeroWrapAdd(self.zeroHead, 1n);
    const value = element(self, index);
    self.ring.splice(index, 1);
    self.len -= 1;
    return some(value);
  }
  const position = slot(self, index);
  const value = held(self, position);
  if (after < index) {
    wrapCopy(self, wrap(self, position + 1), position, after);
    delete self.ring[slot(self, self.len - 1)];
  } else {
    const oldHead = self.head;
    self.head = wrap(self, self.head + 1);
    wrapCopy(self, oldHead, self.head, index);
    delete self.ring[oldHead];
  }
  self.len -= 1;
  return some(value);
}

/** `rotate_left` and `rotate_right`: the fewer elements moved round the ring, which turns the head
 * past them. */
export function rotateLeft<T>(self: VecDeque<T>, middle: number): undefined {
  if (middle > self.len) {
    panic("assertion failed: n <= self.len()", LITERAL, "report", stdAt(VEC_DEQUE_ROTATE_LEFT));
  }
  const rest = self.len - middle;
  return middle <= rest ? rotatedLeft(self, middle) : rotatedRight(self, rest);
}

export function rotateRight<T>(self: VecDeque<T>, middle: number): undefined {
  if (middle > self.len) {
    panic("assertion failed: n <= self.len()", LITERAL, "report", stdAt(VEC_DEQUE_ROTATE_RIGHT));
  }
  const rest = self.len - middle;
  return middle <= rest ? rotatedRight(self, middle) : rotatedLeft(self, rest);
}

function rotatedLeft<T>(self: VecDeque<T>, middle: number): undefined {
  if (zeroSized(self)) {
    self.zeroHead = zeroWrapAdd(self.zeroHead, BigInt(middle));
    return undefined;
  }
  wrapCopy(self, self.head, slot(self, self.len), middle);
  self.head = slot(self, middle);
  return undefined;
}

function rotatedRight<T>(self: VecDeque<T>, moved: number): undefined {
  if (zeroSized(self)) {
    self.zeroHead = zeroWrapSub(self.zeroHead, BigInt(moved));
    return undefined;
  }
  self.head = wrapSub(self, self.head, moved);
  wrapCopy(self, slot(self, self.len), self.head, moved);
  return undefined;
}

/** `make_contiguous`: the two slices joined by Rust's cases, then lent mutably as one. */
export function makeContiguous<T>(self: VecDeque<T>): SliceMut<T> {
  if (zeroSized(self)) {
    self.zeroHead = 0n;
    return new SliceMut(self.ring, 0, self.len);
  }
  const capacity = self.ring.length;
  if (self.head <= capacity - self.len) return new SliceMut(self.ring, self.head, self.head + self.len);
  const free = capacity - self.len;
  const headLength = capacity - self.head;
  const tailLength = self.len - headLength;
  if (free >= headLength) {
    copySlots(self, 0, headLength, tailLength);
    copySlots(self, self.head, 0, headLength);
    self.head = 0;
  } else if (free >= tailLength) {
    copySlots(self, self.head, tailLength, headLength);
    copySlots(self, 0, tailLength + headLength, tailLength);
    self.head = tailLength;
  } else if (headLength > tailLength) {
    if (free !== 0) copySlots(self, 0, free, tailLength);
    const rotated = Array.from({ length: capacity - free }, (_slot, offset) => held(self, free + offset));
    [...rotated.slice(tailLength), ...rotated.slice(0, tailLength)].forEach((value, offset) => {
      self.ring[free + offset] = value;
    });
    self.head = free;
  } else {
    if (free !== 0) copySlots(self, self.head, tailLength, headLength);
    const rotated = Array.from({ length: self.len }, (_slot, offset) => held(self, offset));
    const split = self.len - headLength;
    [...rotated.slice(split), ...rotated.slice(0, split)].forEach((value, offset) => {
      self.ring[offset] = value;
    });
    self.head = 0;
  }
  return new SliceMut(self.ring, self.head, self.head + self.len);
}

/** `truncate`: the deque shortened first, then what it cut off dropped front to back; once one
 * panics, the rest are dropped as the panic unwinds. */
export function truncate<T>(self: VecDeque<T>, length: number, dropValue?: (value: T) => void): undefined {
  if (length >= self.len) return undefined;
  const cut = Array.from({ length: self.len - length }, (_slot, offset) => element(self, length + offset));
  if (zeroSized(self)) self.ring.length = length;
  else for (let index = length; index < self.len; index += 1) delete self.ring[slot(self, index)];
  self.len = length;
  if (dropValue !== undefined) dropEach(cut, dropValue);
  return undefined;
}

export function clear<T>(self: VecDeque<T>, dropValue?: (value: T) => void): undefined {
  truncate(self, 0, dropValue);
  self.head = 0;
  self.zeroHead = 0n;
  return undefined;
}

/**
 * `retain` and `retain_mut`: the elements kept swapped toward the front past the first one
 * rejected, and those rejected cut off and dropped once every element is tested. A panic of the
 * predicate leaves the deque as the swaps have left it.
 */
export function retain<T>(self: VecDeque<T>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  return retainMut(self, (lent) => predicate(lent.v), dropValue);
}

export function retainMut<T>(self: VecDeque<T>, predicate: (value: Ref<T>) => boolean, dropValue?: (value: T) => void): undefined {
  const length = self.len;
  let kept = 0;
  let current = 0;
  const retained = at(predicate, DEQUE_RETAIN_MUT_FRONT_CALLED);
  while (current < length) {
    const keep = retained(place(self, current));
    current += 1;
    if (!keep) break;
    kept += 1;
  }
  const swapped = at(predicate, DEQUE_RETAIN_MUT_BACK_CALLED);
  for (; current < length; current += 1) {
    if (!swapped(place(self, current))) continue;
    swapAt(self, kept, current);
    kept += 1;
  }
  if (current !== kept) truncate(self, kept, dropValue);
  return undefined;
}

/**
 * `extend`: a vector's own `IntoIter` reserved for by what it holds, a `TrustedLen` iterator by its
 * upper bound, and any other by its hint's lower bound and one more each time the deque fills, as
 * Rust's `SpecExtend` reserves.
 */
export function extend<T>(self: VecDeque<T>, values: Iterable<T>): undefined {
  if (!(values instanceof Iter)) return consume(values, (value) => pushBack(self, value));
  if (values instanceof ArrayIter && values.direct && values.buffer !== undefined) {
    reserve(self, values.len(), undefined);
  } else if (values.trustedLen) {
    const upper = values.sizeHint()[1];
    if (!isPresent(upper)) capacityOverflow();
    reserve(self, unwrapSome(upper), undefined);
  } else {
    return extendDesugared(self, values);
  }
  return consume(values, (value) => pushBack(self, value));
}

/**
 * Rust's `extend` of any other iterator: each item it takes from the outer loop reserves for the
 * hint the iterator then gives, and the inner loop takes items while the deque has room. The
 * iterator is dropped once it ends, and as a panic unwinds.
 */
function extendDesugared<T>(self: VecDeque<T>, values: Iter<T>): undefined {
  const roomy = () => zeroSized(self) || self.len < self.ring.length;
  try {
    for (let value = values.next(VEC_DEQUE_EXTEND_NEXT); isPresent(value); value = values.next(VEC_DEQUE_EXTEND_NEXT)) {
      reserve(self, saturatingAdd(values.sizeHint(stdAt(VEC_DEQUE_EXTEND_SIZE_HINT))[0], 1), undefined);
      pushBack(self, unwrapSome(value));
      while (roomy()) {
        const held = values.next(VEC_DEQUE_EXTEND_HELD_NEXT);
        if (!isPresent(held)) {
          values.drop();
          return undefined;
        }
        pushBack(self, unwrapSome(held));
      }
    }
  } catch (error) {
    unwinding(error, () => values.drop());
    throw error;
  }
  values.drop();
  return undefined;
}

/** `resize`, as `extend` of `repeat_n(value, extra)`: room reserved at once, clones of `value`
 * pushed in order, then `value`; or the deque cut, then `value` dropped, whatever the cut elements'
 * drops do. A clone that panics drops `value`. */
export function resize<T>(self: VecDeque<T>, length: number, value: T, clone: Clone<T>, dropValue?: (value: T) => void): undefined {
  if (length <= self.len) {
    try {
      truncate(self, length, dropValue);
    } catch (error) {
      unwinding(error, () => dropValue?.(value));
      throw error;
    }
    dropValue?.(value);
    return undefined;
  }
  const extra = length - self.len;
  try {
    reserve(self, extra, undefined);
    for (let count = 1; count < extra; count += 1) pushBack(self, clone.clone(value, stdAt(REPEAT_NNEXT_CLONE)));
  } catch (error) {
    unwinding(error, () => dropValue?.(value));
    throw error;
  }
  return pushBack(self, value);
}

/** `resize_with`: grown by what `make` makes, room reserved for all of it at once, or cut. */
export function resizeWith<T>(self: VecDeque<T>, length: number, make: () => T, dropValue?: (value: T) => void): undefined {
  if (length <= self.len) return truncate(self, length, dropValue);
  const extra = length - self.len;
  reserve(self, extra, undefined);
  for (let count = 0; count < extra; count += 1) pushBack(self, make());
  return undefined;
}

/** The elements from `at` on, moved into a deque of their own with room for them alone. */
export function splitOff<T>(self: VecDeque<T>, at: number): VecDeque<T> {
  if (at > self.len) panic("`at` out of bounds", LITERAL, "report", stdAt(VEC_DEQUE_SPLIT_OFF));
  const moved = Array.from({ length: self.len - at }, (_slot, offset) => element(self, at + offset));
  const buffer = self.buffer === undefined ? undefined : { layout: self.buffer.layout, cap: moved.length };
  if (zeroSized(self)) self.ring.length = at;
  else for (let index = at; index < self.len; index += 1) delete self.ring[slot(self, index)];
  self.len = at;
  return ringOf(moved, 0, buffer);
}

/** Moves every element of `other` to the back, room reserved for them first, leaving `other` empty
 * with the buffer it had. */
export function append<T>(self: VecDeque<T>, other: VecDeque<T>): undefined {
  if (zeroSized(self)) {
    if (BigInt(self.len) + BigInt(other.len) > (1n << 64n) - 1n) capacityOverflow();
  } else {
    reserve(self, other.len, undefined);
  }
  for (const value of elements(other)) {
    if (zeroSized(self)) self.ring.push(value);
    else self.ring[slot(self, self.len)] = value;
    self.len += 1;
  }
  return forget(other);
}

/** `binary_search_by`: the slice after the ring's end searched where its first element is not
 * greater than what is sought, the slice before it otherwise. */
export function binarySearchBy<T>(self: VecDeque<T>, compare: (value: T) => Ordering): Searched {
  const [front, back] = asSlices(self);
  const frontLength = sliceLength(front);
  if (sliceLength(back) > 0) {
    const ordering = calledAt(compare, DEQUE_BINARY_SEARCH_BY_BACK_CALLED, held(self, back.start));
    if (ordering === "Equal") return { ok: true, value: frontLength };
    if (ordering === "Less") {
      const found = sliceBinarySearchBy(back, compare);
      return found.ok ? { ok: true, value: found.value + frontLength } : { ok: false, error: found.error + frontLength };
    }
  }
  return sliceBinarySearchBy(front, compare);
}

export function binarySearch<T>(self: VecDeque<T>, sought: T, ord: Ord<T>): Searched {
  return binarySearchBy(self, (value) => ord.cmp(value, sought));
}

/** `binary_search_by_key`: each key made of an element dropped once compared. */
export function binarySearchByKey<T, K>(
  self: VecDeque<T>,
  sought: K,
  key: (value: T) => K,
  ord: Ord<K>,
  dropKey?: (key: K) => void,
): Searched {
  return binarySearchBy(self, (value) => {
    const made = key(value);
    let ordering: Ordering;
    try {
      ordering = ord.cmp(made, sought);
    } catch (error) {
      unwinding(error, () => dropKey?.(made));
      throw error;
    }
    dropKey?.(made);
    return ordering;
  });
}

/** `partition_point`: the slice after the ring's end where the predicate holds of its first element,
 * the slice before it otherwise. */
export function partitionPoint<T>(self: VecDeque<T>, predicate: (value: T) => boolean): number {
  const [front, back] = asSlices(self);
  if (sliceLength(back) > 0 && predicate(held(self, back.start))) {
    return slicePartitionPoint(back, predicate) + sliceLength(front);
  }
  return slicePartitionPoint(front, predicate);
}

/** `pop_front_if` and `pop_back_if`: the end removed where `predicate` holds of it, lent mutably;
 * of a deque of objects, whose `&mut` of an element is the element, lent as it is. */
export function popFrontIf<T>(self: VecDeque<T>, predicate: (value: Ref<T>) => boolean): Option<T> {
  const first = frontMut(self);
  return first !== null && predicate(unwrapSome(first)) ? popFront(self) : null;
}

export function popBackIf<T>(self: VecDeque<T>, predicate: (value: Ref<T>) => boolean): Option<T> {
  const last = backMut(self);
  return last !== null && predicate(unwrapSome(last)) ? popBack(self) : null;
}

export function popFrontIfHeld<T>(self: VecDeque<T>, predicate: (value: T) => boolean): Option<T> {
  return self.len > 0 && predicate(element(self, 0)) ? popFront(self) : null;
}

export function popBackIfHeld<T>(self: VecDeque<T>, predicate: (value: T) => boolean): Option<T> {
  return self.len > 0 && predicate(element(self, self.len - 1)) ? popBack(self) : null;
}

/** Whether an element is equal to `value`, each asked of the element, front to back. */
export function contains<T>(self: VecDeque<T>, value: T, eq: PartialEq<T>): boolean {
  for (let index = 0; index < self.len; index += 1) {
    if (eq.eq(element(self, index), value, stdAt(VEC_DEQUE_CONTAINS_ELEMENT))) return true;
  }
  return false;
}
