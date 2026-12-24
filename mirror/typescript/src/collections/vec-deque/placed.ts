// A deque's elements where the program reads the addresses of references to them: each lies in
// its slot of the ring, as Rust's lies in its slot of the buffer.
import type { Location } from "../../lang/location.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import { layElements } from "../../lang/address.ts";
import { indexRefUnchecked, type Ref } from "../../lang/ref.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import { sliceRange } from "../../slice/range.ts";
import { stdAt } from "../../lang/std-site.ts";
import { VEC_DEQUE_SLICE_RANGES } from "../../lang/std-locations.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { type Option, some } from "../../option/option.ts";
import { DequeIter, type Lending } from "./iter.ts";
import { firstLength, slot, type VecDeque } from "./vec-deque.ts";

/** The size and alignment of each deque's elements, where it was laid out. */
const elementRows = new WeakMap<object, { readonly size: bigint; readonly align: bigint }>();

/** `deque`, whose elements are `size` bytes each at `align`. */
export function laidOutElements<T>(deque: VecDeque<T>, size: bigint, align: bigint): VecDeque<T> {
  elementRows.set(deque, { size, align });
  return deque;
}

/** The place of the element `index` from the front, which there is, in its slot. */
export function slotPlace<T>(deque: VecDeque<T>, index: number): Ref<T> {
  const row = elementRows.get(deque);
  if (row !== undefined) layElements(deque.ring, row.size, row.align, undefined);
  return indexRefUnchecked(deque.ring, slot(deque, index));
}

/** `get`, giving the place of the element. */
export function getPlaced<T>(self: VecDeque<T>, index: number): Option<Ref<T>> {
  return index < 0 || index >= self.len ? null : some(slotPlace(self, index));
}

/** `Index`, giving the place of the element, which there must be. */
export function indexPlaced<T>(self: VecDeque<T>, index: number | bigint, at?: Location): Ref<T> {
  const position = Number(index);
  if (position >= 0 && position < self.len) return slotPlace(self, position);
  return panic("out of bounds access", LITERAL, "report", at);
}

/** `front`, giving the place of the element. */
export function frontPlaced<T>(self: VecDeque<T>): Option<Ref<T>> {
  return getPlaced(self, 0);
}

/** `back`, giving the place of the element. */
export function backPlaced<T>(self: VecDeque<T>): Option<Ref<T>> {
  return getPlaced(self, self.len - 1);
}

/** The places of the elements `start..end`, as the deque's iterator of them, `lending`, steps. */
function placesIn<T>(self: VecDeque<T>, start: number, end: number, lending: Lending): ArrayIter<Ref<T>> {
  const places = Array.from({ length: end - start }, (_slot, offset) => slotPlace(self, start + offset));
  return new DequeIter(places, firstLength(self, start, end), lending);
}

/** `iter`, giving the place of each element. */
export function iterPlaced<T>(self: VecDeque<T>): ArrayIter<Ref<T>> {
  return placesIn(self, 0, self.len, "Iter");
}

/** `iter_mut`, giving the place of each element. */
export function iterMutPlaced<T>(self: VecDeque<T>): ArrayIter<Ref<T>> {
  return placesIn(self, 0, self.len, "IterMut");
}

/** `range`, giving the place of each element. */
export function rangePlaced<T>(self: VecDeque<T>, bounds: RangeBounds<number>): ArrayIter<Ref<T>> {
  const [start, end] = sliceRange(bounds, self.len, stdAt(VEC_DEQUE_SLICE_RANGES));
  return placesIn(self, start, end, "Iter");
}

/** `range_mut`, giving the place of each element. */
export function rangeMutPlaced<T>(self: VecDeque<T>, bounds: RangeBounds<number>): ArrayIter<Ref<T>> {
  const [start, end] = sliceRange(bounds, self.len, stdAt(VEC_DEQUE_SLICE_RANGES));
  return placesIn(self, start, end, "IterMut");
}
