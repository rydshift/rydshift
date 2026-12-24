// A set's elements where the program reads the addresses of references to them: each lies in its
// entry of the map the set is, as Rust's `HashSet<T>` is a `HashMap<T, ()>`.
import type { Ref } from "../../lang/ref.ts";
import type { Hash, PartialEq } from "../../lang/traits.ts";
import type { BuildHasher } from "../../hash/build.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import type { Option } from "../../option/option.ts";
import type { Borrow } from "../hash-map/borrowed.ts";
import { getKeyValuePlaced, keysGiven, keysPlaced, laidOutEntries } from "../hash-map/placed.ts";
import { type ElementPart, keptPart, valuePart } from "../../ptr/parts.ts";
import { HashSet } from "./hash-set.ts";

/** `set`, whose elements are `size` bytes each at `align`. */
export function laidOutElements<T, S>(set: HashSet<T, S>, size: bigint, align: bigint): HashSet<T, S> {
  laidOutEntries(set.map, size, align, 0n, size);
  return set;
}

/** `get`, giving the place of the element. */
export function getPlaced<T, S, Q>(
  self: HashSet<T, S>, value: Q, borrowing: Borrow<T, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<Ref<T>> {
  const found = getKeyValuePlaced(self.map, value, borrowing, hashing, comparing, building, keptPart, valuePart);
  return found === null ? null : found[0];
}

/** `iter`, giving the place of each element. */
export function iterPlaced<T, S>(self: HashSet<T, S>): ArrayIter<Ref<T>> {
  return keysPlaced(self.map);
}

/**
 * `self` as an operation on two sets walks it where it lends each element's place: a set of the
 * same entries that holds what `part` gives of each, and hashes and compares the elements as
 * `self` does.
 */
export function elementsPlaced<T, S, P>(self: HashSet<T, S>, part: ElementPart<T, P>): HashSet<P, S> {
  return new HashSet(keysGiven(self.map, part));
}
