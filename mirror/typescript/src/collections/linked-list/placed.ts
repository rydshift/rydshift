// A linked list's elements where the program reads the addresses of references to them: each lies in
// its node.
import { PlaceAddress, reserved } from "../../lang/address.ts";
import type { Ref } from "../../lang/ref.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import { type Option, some } from "../../option/option.ts";
import { placed } from "../../ptr/ptr.ts";
import { type LinkedList, type ListNode, place } from "./linked-list.ts";
import { ListIter } from "./records.ts";

/** The size of each laid-out list's nodes, and where the element lies in one. */
const nodeLayouts = new WeakMap<object, { readonly size: bigint; readonly element: bigint }>();

/** `list`, whose nodes are `size` bytes each, the element `element` bytes in. */
export function laidOutElements<T>(list: LinkedList<T>, size: bigint, element: bigint): LinkedList<T> {
  nodeLayouts.set(list, { size, element });
  return list;
}

/** The place of the element of `node`, a node of `list`. */
function elementPlace<T>(list: LinkedList<T>, node: ListNode<T>): Ref<T> {
  const layout = nodeLayouts.get(list);
  if (layout === undefined) return place(node);
  reserved(node, layout.size);
  return placed(place(node), new PlaceAddress(node, layout.element));
}

/** `front` and `front_mut`, giving the place of the element. */
export function frontPlaced<T>(self: LinkedList<T>): Option<Ref<T>> {
  return self.head === null ? null : some(elementPlace(self, self.head));
}

/** `back` and `back_mut`, giving the place of the element. */
export function backPlaced<T>(self: LinkedList<T>): Option<Ref<T>> {
  return self.tail === null ? null : some(elementPlace(self, self.tail));
}

/** The places of the list's elements, front to back. */
function elementPlaces<T>(self: LinkedList<T>): Ref<T>[] {
  const places: Ref<T>[] = [];
  for (let node = self.head; node !== null; node = node.next) places.push(elementPlace(self, node));
  return places;
}

/** `iter`, giving the place of each element. */
export function iterPlaced<T>(self: LinkedList<T>): ArrayIter<Ref<T>> {
  return new ListIter(elementPlaces(self), "Iter");
}

/** `iter_mut`, giving the place of each element. */
export function iterMutPlaced<T>(self: LinkedList<T>): ArrayIter<Ref<T>> {
  return new ListIter(elementPlaces(self), "IterMut");
}
