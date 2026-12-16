// `BTreeSet`: a `BTreeMap` of its elements to nothing, as Rust's is, so it compares elements
// exactly as the map compares keys.

import type { Clone, Debug, Default, Hash, Ord, PartialEq, PartialOrd } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import { lessThan, notEqual } from "../../cmp/cmp.ts";
import { built, sortedDistinct } from "../btree-map/building.ts";
import { type BTreeExtractIf, extractIfKeys } from "../btree-map/extract-if.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import type { Hasher } from "../../hash/hash.ts";
import type { Option } from "../../option/option.ts";
import { some, unwrapSome } from "../../option/option.ts";
import type { ArrayIter, DoubleEndedIter, Iter, UncountedIter } from "../../iter/iter.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { panic, unwinding, withCleanup } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import {
	BTREE_MAP_PARTIAL_CMP_KEY,
	BTREE_SET_EXTEND_FOR_EACH,
	BTREE_SET_FROM_ITER_LT,
	BTREE_SET_GET_OR_INSERT_WITH_EQ,
} from "../../lang/std-locations.ts";
import {
  BTreeMap,
  type Borrow,
  clear as clearBTreeMap,
  containsKey as containsKeyBTreeMap,
  containsKeyBorrowed,
  dropOrder as dropOrderBTreeMap,
  firstKeyValue as firstKeyValueBTreeMap,
  insert as insertBTreeMap,
  insertAtEdge,
  keys as keysBTreeMap,
  lastKeyValue as lastKeyValueBTreeMap,
  len as lenBTreeMap,
  newBTreeMap,
  popFirst as popFirstBTreeMap,
  popLast as popLastBTreeMap,
  remove as removeBTreeMap,
  removeBorrowed as removeBTreeMapBorrowed,
  retainValue as retainValueBTreeMap,
  search,
  splitOff as splitOffBTreeMap,
  storedKey as storedKeyBTreeMap,
  storedKeyBorrowed,
} from "../btree-map/btree-map.ts";
import { rangeIn } from "../btree-map/range.ts";
import { append as appendBTreeMap } from "../btree-map/append.ts";
import { CloneBTreeMap, PartialEqBTreeMap } from "../btree-map/records.ts";
import { keyAt } from "../btree-map/tree/node.ts";
import { map } from "../../iter/adapters.ts";
import { of, uncounted } from "../../iter/sources.ts";
import { debugSet as debugSetFormatter, entriesDebugSet, finishDebugList } from "../../fmt/builders.ts";
import { writeLengthPrefix as writeLengthPrefixHasher } from "../../hash/hash.ts";
import { consumeForEach } from "../../iter/consume.ts";

export class BTreeSet<T> implements Iterable<T> {
  constructor(
    public readonly map: BTreeMap<T, true>,
    public readonly elementOrd: Ord<T>,
  ) {}
  [Symbol.iterator](): Iterator<T> {
    return keysBTreeMap(this.map)[Symbol.iterator]();
  }
}

export function newBTreeSet<T>(ord: Ord<T>): BTreeSet<T> {
  return new BTreeSet(newBTreeMap(ord), ord);
}

/**
 * `FromIterator` and `From<[T; N]>`: the values sorted stably by `PartialOrd::lt`, then of each
 * run of equal ones the last, pushed into a tree as a map's entries are (`from` of `BTreeMap`).
 */
export function from<T>(
  values: Iterable<T>,
  ord: Ord<T>,
  order: PartialOrd<T>,
  eq: PartialEq<T>,
  layout: SortLayout,
  dropValue?: (value: T) => void,
): BTreeSet<T> {
  const kept = sortedDistinct(
    Array.from(values),
    (left, right) => lessThan(order, left, right, stdAt(BTREE_SET_FROM_ITER_LT)),
    (left, right) => notEqual(eq, left, right),
    layout,
    dropValue,
  );
  return new BTreeSet(built(ord, kept.map((value): [T, true] => [value, true])), ord);
}

/** Inserts `value`; one equal to an element is dropped, and the element stays. */
export function insert<T>(set: BTreeSet<T>, value: T, dropValue?: (value: T) => void): boolean {
  return insertBTreeMap(set.map, value, true, dropValue === undefined ? undefined : { key: dropValue }) === null;
}

export function get<T>(self: BTreeSet<T>, value: T): Option<T> {
  return storedKeyBTreeMap(self.map, value);
}

export function getBorrowed<T, Q>(
  self: BTreeSet<T>, value: Q, borrowing: Borrow<T, Q>, ordered: Ord<Q>,
): Option<T> {
  return storedKeyBorrowed(self.map, value, borrowing, ordered);
}

/**
 * The element equal to `value`, or `producer`'s, inserted where `value` would go. One the
 * producer makes that is not equal to `value` panics, and is dropped, as one whose comparison
 * panics is.
 */
export function getOrInsertWith<T>(
  self: BTreeSet<T>,
  value: T,
  producer: (value: T) => T,
  eq: PartialEq<T>,
  dropValue?: (value: T) => void,
): T {
  const result = search(self.map, value);
  if (result.found) return keyAt(result.kv);
  const made = producer(value);
  let equal: boolean;
  try {
    equal = eq.eq(made, value, stdAt(BTREE_SET_GET_OR_INSERT_WITH_EQ));
  } catch (error) {
    unwinding(error, () => dropValue?.(made));
    throw error;
  }
  if (!equal) withCleanup(() => panic("new value is not equal"), () => dropValue?.(made));
  insertAtEdge(self.map, result.edge, made, true);
  return made;
}

/** Removes the element equal to `value`, and drops it. */
export function remove<T>(self: BTreeSet<T>, value: T, dropValue?: (value: T) => void): boolean {
  return removeBTreeMap(self.map, value, dropValue === undefined ? undefined : { key: dropValue }) !== null;
}

export function removeBorrowed<T, Q>(
  self: BTreeSet<T>, value: Q, borrowing: Borrow<T, Q>, ordered: Ord<Q>,
  dropValue?: (value: T) => void,
): boolean {
  return removeBTreeMapBorrowed(
    self.map, value, borrowing, ordered,
    dropValue === undefined ? undefined : { key: dropValue },
  ) !== null;
}

export function contains<T>(self: BTreeSet<T>, value: T): boolean {
  return containsKeyBTreeMap(self.map, value);
}

export function containsBorrowed<T, Q>(
  self: BTreeSet<T>, value: Q, borrowing: Borrow<T, Q>, ordered: Ord<Q>,
): boolean {
  return containsKeyBorrowed(self.map, value, borrowing, ordered);
}

export function len<T>(self: BTreeSet<T>): number {
  return lenBTreeMap(self.map);
}

export function isEmpty<T>(self: BTreeSet<T>): boolean {
  return len(self) === 0;
}

export function clear<T>(self: BTreeSet<T>, dropValue?: (value: T) => void): undefined {
  clearBTreeMap(self.map, dropValue === undefined ? undefined : { key: dropValue });
}

/** The set's values in the order dropping it drops them. */
export function dropOrder<T>(self: BTreeSet<T>): T[] {
  return dropOrderBTreeMap(self.map).map(([value]) => value);
}

export function iter<T>(self: BTreeSet<T>): ArrayIter<T> {
  return of(Array.from(self));
}

export function drain<T>(self: BTreeSet<T>, dropValue?: (value: T) => void): ArrayIter<T> {
  const values = Array.from(self);
  clearBTreeMap(self.map);
  return of(values, dropValue);
}

export function retain<T>(self: BTreeSet<T>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  retainValueBTreeMap(self.map, (key) => predicate(key), dropValue === undefined ? undefined : { key: dropValue });
}

/** `extract_if`, of the map that holds the set's elements as its keys. */
export function extractIf<T>(
  self: BTreeSet<T>,
  bounds: RangeBounds<T>,
  picks: (value: T) => boolean,
  order: PartialOrd<T>,
  dropRange?: (bounds: RangeBounds<T>) => void,
): BTreeExtractIf<T, true, T> {
  return extractIfKeys(self.map, bounds, picks, order, dropRange);
}

export function extend<T>(self: BTreeSet<T>, values: Iterable<T>, dropValue?: (value: T) => void): undefined {
  return consumeForEach(values, (value) => {
    insert(self, value, dropValue);
  }, BTREE_SET_EXTEND_FOR_EACH);
}

export function range<T>(self: BTreeSet<T>, bounds: RangeBounds<T>, order: PartialOrd<T>, equal: PartialEq<T>): UncountedIter<T> {
  return uncounted(Array.from(rangeIn(self.map, bounds, "BTreeSet", order, equal), (pair) => pair[0]));
}

export function first<T>(self: BTreeSet<T>): Option<T> {
  const pair = firstKeyValueBTreeMap(self.map);
  return pair === null ? null : some(unwrapSome<[T, true]>(pair)[0]);
}

export function last<T>(self: BTreeSet<T>): Option<T> {
  const pair = lastKeyValueBTreeMap(self.map);
  return pair === null ? null : some(unwrapSome<[T, true]>(pair)[0]);
}

export function splitOff<T>(self: BTreeSet<T>, value: T): BTreeSet<T> {
  return new BTreeSet(splitOffBTreeMap(self.map, value), self.elementOrd);
}

export function append<T>(self: BTreeSet<T>, other: BTreeSet<T>, dropValue?: (value: T) => void): undefined {
  appendBTreeMap(self.map, other.map, dropValue === undefined ? undefined : { key: dropValue });
}

export function popFirst<T>(self: BTreeSet<T>): Option<T> {
  const pair = popFirstBTreeMap(self.map);
  return pair === null ? null : some(unwrapSome<[T, true]>(pair)[0]);
}

export function popLast<T>(self: BTreeSet<T>): Option<T> {
  const pair = popLastBTreeMap(self.map);
  return pair === null ? null : some(unwrapSome<[T, true]>(pair)[0]);
}

const unit: PartialEq<true> = { eq: () => true };

/** Equal lengths, then each element equal to the other's in its place, as the map's `eq` is. */
export function PartialEqBTreeSet<T>(element: PartialEq<T>): PartialEq<BTreeSet<T>> {
  const maps = PartialEqBTreeMap(element, unit);
  return { eq: (left, right) => maps.eq(left.map, right.map) };
}

export function PartialOrdBTreeSet<T>(element: PartialOrd<T>): PartialOrd<BTreeSet<T>> {
  return {
    partialCmp: (left, right) => {
      const leftIter = iter(left);
      const rightIter = iter(right);
      for (;;) {
        const leftValue = leftIter.next();
        const rightValue = rightIter.next();
        if (leftValue === null) return rightValue === null ? "Equal" : "Less";
        if (rightValue === null) return "Greater";
        const ordering = element.partialCmp(
          unwrapSome<T>(leftValue),
          unwrapSome<T>(rightValue),
          stdAt(BTREE_MAP_PARTIAL_CMP_KEY),
        );
        if (ordering === null || ordering !== "Equal") return ordering;
      }
    },
  };
}

export function OrdBTreeSet<T>(element: Ord<T>): Ord<BTreeSet<T>> {
  return {
    cmp: (left, right) => PartialOrdBTreeSet({ partialCmp: element.cmp }).partialCmp(left, right) ?? "Equal",
  };
}

export function HashBTreeSet<T>(element: Hash<T>): Hash<BTreeSet<T>> {
  return {
    hash: (set, state: Hasher) => {
      writeLengthPrefixHasher(state, len(set));
      for (const value of set) element.hash(value, state);
      return undefined;
    },
  };
}

/** A set of the same shape, its elements cloned in order; a clone that panics drops those made. */
export function CloneBTreeSet<T>(element: Clone<T>, dropElement?: (value: T) => void): Clone<BTreeSet<T>> {
  const maps = CloneBTreeMap<T, true>(element, { clone: (value) => value }, dropElement === undefined ? undefined : { key: dropElement });
  return { clone: (source) => new BTreeSet(maps.clone(source.map), source.elementOrd) };
}

export function DebugBTreeSet<T>(element: Debug<T>): Debug<BTreeSet<T>> {
  return {
    fmt: (set, formatter: Formatter) => {
      const builder = debugSetFormatter(formatter);
      entriesDebugSet(builder, set, element);
      finishDebugList(builder);
    },
  };
}

export function DefaultBTreeSet<T>(ord: Ord<T>): Default<BTreeSet<T>> {
  return { default: () => newBTreeSet(ord) };
}
