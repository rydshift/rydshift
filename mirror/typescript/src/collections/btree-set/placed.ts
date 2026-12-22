// A set's elements where the program reads the addresses of references to them: each lies among
// its node's keys of the map the set is, as Rust's `BTreeSet<T>` is a `BTreeMap<T, SetValZST>`.
import type { Ref } from "../../lang/ref.ts";
import type { Ord } from "../../lang/traits.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import type { Option } from "../../option/option.ts";
import type { Borrow } from "../btree-map/btree-map.ts";
import {
  firstKeyValuePlaced, getKeyValuePlaced, keysPlaced, lastKeyValuePlaced, laidOutNodes, type NodeLayout,
} from "../btree-map/placed.ts";
import { keptPart, valuePart } from "../../ptr/parts.ts";
import type { BTreeSet } from "./btree-set.ts";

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
