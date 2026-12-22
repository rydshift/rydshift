// A heap's elements where the program reads the addresses of references to them: they lie in a row,
// as the elements of its vector do.
import { layElements } from "../../lang/address.ts";
import { indexRefUnchecked, type Ref } from "../../lang/ref.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import { of } from "../../iter/sources.ts";
import { type Option, some } from "../../option/option.ts";
import { placeElement } from "../../cell/cell-places.ts";
import { type BinaryHeap, PeekMut } from "./binary-heap.ts";

/** `heap`, whose elements are `size` bytes each at `align`. */
export function laidOutElements<T>(heap: BinaryHeap<T>, size: bigint, align: bigint): BinaryHeap<T> {
  layElements(heap.values, size, align, undefined);
  return heap;
}

/** `peek`, giving the place of the greatest. */
export function peekPlaced<T>(self: BinaryHeap<T>): Option<Ref<T>> {
  return self.values.length === 0 ? null : some(indexRefUnchecked(self.values, 0));
}

/** `peek_mut`, whose guard lends the greatest where it lies. */
export function peekMutPlaced<T>(self: BinaryHeap<T>): Option<PeekMut<T>> {
  if (self.values.length === 0) return null;
  const guard = new PeekMut(self);
  placeElement(guard, self.values, 0);
  return guard;
}

/** `iter`, giving the place of each element. */
export function iterPlaced<T>(self: BinaryHeap<T>): ArrayIter<Ref<T>> {
  return of(self.values.map((_value, index) => indexRefUnchecked(self.values, index)));
}
