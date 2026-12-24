// A set's elements where the program reads the addresses of references to them: each lies among
// its node's keys of the map the set is, as Rust's `BTreeSet<T>` is a `BTreeMap<T, SetValZST>`.
import type { Ref } from "../../lang/ref.ts";
import type { Ord, PartialEq, PartialOrd } from "../../lang/traits.ts";
import type { ArrayIter, UncountedIter } from "../../iter/iter.ts";
import type { RangeBounds } from "../../ops/range.ts";
import type { Option } from "../../option/option.ts";
import type { Borrow } from "../btree-map/btree-map.ts";
import {
  firstKeyValuePlaced, getKeyValuePlaced, keysGiven, keysPlaced, lastKeyValuePlaced, laidOutNodes, type NodeLayout, rangeKeysPlaced,
} from "../btree-map/placed.ts";
import { type ElementPart, keptPart, valuePart } from "../../ptr/parts.ts";
import { BTreeSet } from "./btree-set.ts";

/** `set`, whose nodes are laid out as `layout` says. */
export function laidOutElements<T>(set: BTreeSet<T>, layout: NodeLayout): BTreeSet<T> {
  laidOutNodes(set.map, layout);
  return set;
}

/** `get`, giving the place of the element. */
export function getPlaced<T, Q>(self: BTreeSet<T>, value: Q, borrowing: Borrow<T, Q>, ordered: Ord<Q>): Option<Ref<T>> {
  const found = getKeyValuePlaced(self.map, value, borrowing, ordered, keptPart, valuePart);
  return found === null ? null : found[0];
}

/** `first`, giving the place of the element. */
export function firstPlaced<T>(self: BTreeSet<T>): Option<Ref<T>> {
  const found = firstKeyValuePlaced(self.map, keptPart, valuePart);
  return found === null ? null : found[0];
}

/** `last`, giving the place of the element. */
export function lastPlaced<T>(self: BTreeSet<T>): Option<Ref<T>> {
  const found = lastKeyValuePlaced(self.map, keptPart, valuePart);
  return found === null ? null : found[0];
}

/** `iter`, giving the place of each element. */
export function iterPlaced<T>(self: BTreeSet<T>): ArrayIter<Ref<T>> {
  return keysPlaced(self.map);
}

/** `range`, giving the place of each element. */
export function rangePlaced<T>(self: BTreeSet<T>, bounds: RangeBounds<T>, order: PartialOrd<T>, equal: PartialEq<T>): UncountedIter<Ref<T>> {
  return rangeKeysPlaced(self.map, bounds, order, equal);
}

/**
 * `self` as an operation on two sets walks it where it lends each element's place: a set of the
 * same shape that holds what `part` gives of each, and compares the elements as `self` does.
 */
export function elementsPlaced<T, P>(self: BTreeSet<T>, part: ElementPart<T, P>): BTreeSet<P> {
  const ord: Ord<P> = { cmp: (left, right) => self.elementOrd.cmp(part.read(left), part.read(right)) };
  return new BTreeSet(keysGiven(self.map, ord, part.give), ord);
}
