import type {
  Clone,
  Debug,
  Default,
  Hash,
  Ord,
  PartialEq,
  PartialOrd,
} from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Hasher } from "../../hash/hash.ts";
import type { Option } from "../../option/index.ts";
import { some, unwrapSome } from "../../option/option.ts";
import { Iter } from "../../iter/iter.ts";
import type { RangeBounds } from "../../ops/range.ts";
import {
	BTreeMap,
	append as appendBTreeMap,
	clear as clearBTreeMap,
	containsKey as containsKeyBTreeMap,
	firstKeyValue as firstKeyValueBTreeMap,
	insertUndropped as insertUndroppedBTreeMap,
	isEmpty as isEmptyBTreeMap,
	keys as keysBTreeMap,
	lastKeyValue as lastKeyValueBTreeMap,
	len as lenBTreeMap,
	newBTreeMap,
	popFirst as popFirstBTreeMap,
	popLast as popLastBTreeMap,
	range as rangeBTreeMap,
	remove as removeBTreeMap,
	retain as retainBTreeMap,
	splitOff as splitOffBTreeMap,
	storedKey as storedKeyBTreeMap,
} from "../btree-map/btree-map.ts";
import { filter, map } from "../../iter/adapters.ts";
import { all } from "../../iter/consumers.ts";
import { of } from "../../iter/sources.ts";
import { debugSet as debugSetFormatter, entriesDebugList, finishDebugList } from "../../fmt/fmt.ts";
import { writeUsize as writeUsizeHasher } from "../../hash/hash.ts";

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

export function from<T>(values: Iterable<T>, ord: Ord<T>, dropValue?: (value: T) => void): BTreeSet<T> {
  const set = newBTreeSet(ord);
  // Rust sorts the values and keeps the last of each run of equal ones.
  const sorted = Array.from(values).sort((left, right) => {
    const ordering = ord.cmp(left, right);
    return ordering === "Less" ? -1 : ordering === "Greater" ? 1 : 0;
  });
  let pending: { readonly value: T } | undefined;
  for (const value of sorted) {
    if (pending !== undefined) {
      if (ord.cmp(pending.value, value) === "Equal") dropValue?.(pending.value);
      else insertUndropped(set, pending.value);
    }
    pending = { value };
  }
  if (pending !== undefined) insertUndropped(set, pending.value);
  return set;
}

export function insert<T>(set: BTreeSet<T>, value: T, dropValue?: (value: T) => void): boolean {
  const inserted = insertUndropped(set, value);
  if (!inserted) dropValue?.(value);
  return inserted;
}

export function insertUndropped<T>(self: BTreeSet<T>, value: T): boolean {
  return insertUndroppedBTreeMap(self.map, value, true) === null;
}

export function get<T>(self: BTreeSet<T>, value: T): Option<T> {
  return storedKeyBTreeMap(self.map, value);
}

export function getOrInsertWith<T>(self: BTreeSet<T>, value: T, producer: (value: T) => T): T {
  const stored = get(self, value);
  if (stored !== null) return unwrapSome<T>(stored);
  const inserted = producer(value);
  insertUndropped(self, inserted);
  return inserted;
}

export function remove<T>(self: BTreeSet<T>, value: T): boolean {
  return removeBTreeMap(self.map, value) !== null;
}

export function contains<T>(self: BTreeSet<T>, value: T): boolean {
  return containsKeyBTreeMap(self.map, value);
}

export function len<T>(self: BTreeSet<T>): number {
  return lenBTreeMap(self.map);
}

export function isEmpty<T>(self: BTreeSet<T>): boolean {
  return isEmptyBTreeMap(self.map);
}

export function clear<T>(self: BTreeSet<T>, dropValue?: (value: T) => void): undefined {
  clearBTreeMap(self.map, dropValue === undefined ? undefined : { key: dropValue });
}

export function iter<T>(self: BTreeSet<T>): Iter<T> {
  return keysBTreeMap(self.map);
}

export function drain<T>(self: BTreeSet<T>, dropValue?: (value: T) => void): Iter<T> {
  const values = Array.from(self);
  clearBTreeMap(self.map);
  return of(values, dropValue);
}

export function retain<T>(self: BTreeSet<T>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  retainBTreeMap(self.map,
    (key) => predicate(key),
    dropValue === undefined ? undefined : { key: dropValue },
  );
}

export function extend<T>(self: BTreeSet<T>, values: Iterable<T>, dropValue?: (value: T) => void): undefined {
  for (const value of values) {
    if (!insertUndropped(self, value)) dropValue?.(value);
  }
}

export function range<T>(self: BTreeSet<T>, bounds: RangeBounds<T>): Iter<T> {
  return map(rangeBTreeMap(self.map, bounds, "BTreeSet"), (pair) => pair[0]);
}

export function first<T>(self: BTreeSet<T>): Option<T> {
  const pair = firstKeyValueBTreeMap(self.map);
  return pair === null ? null : some(unwrapSome<[T, boolean]>(pair)[0]);
}

export function last<T>(self: BTreeSet<T>): Option<T> {
  const pair = lastKeyValueBTreeMap(self.map);
  return pair === null ? null : some(unwrapSome<[T, boolean]>(pair)[0]);
}

export function splitOff<T>(self: BTreeSet<T>, value: T): BTreeSet<T> {
  return new BTreeSet(splitOffBTreeMap(self.map, value), self.elementOrd);
}

export function append<T>(self: BTreeSet<T>, other: BTreeSet<T>, dropValue?: (value: T) => void): undefined {
  return appendBTreeMap(self.map,
    other.map,
    dropValue === undefined ? undefined : { key: dropValue },
  );
}

export function popFirst<T>(self: BTreeSet<T>): Option<T> {
  const pair = popFirstBTreeMap(self.map);
  return pair === null ? null : some(unwrapSome<[T, boolean]>(pair)[0]);
}

export function popLast<T>(self: BTreeSet<T>): Option<T> {
  const pair = popLastBTreeMap(self.map);
  return pair === null ? null : some(unwrapSome<[T, boolean]>(pair)[0]);
}

export function union<T>(self: BTreeSet<T>, other: BTreeSet<T>): Iter<T> {
  const combined = newBTreeSet(self.elementOrd);
  extend(combined, self);
  extend(combined, other);
  return iter(combined);
}

export function intersection<T>(self: BTreeSet<T>, other: BTreeSet<T>): Iter<T> {
  return filter(iter(self), (value) => contains(other, value));
}

export function difference<T>(self: BTreeSet<T>, other: BTreeSet<T>): Iter<T> {
  return filter(iter(self), (value) => !contains(other, value));
}

export function symmetricDifference<T>(self: BTreeSet<T>, other: BTreeSet<T>): Iter<T> {
  const combined = newBTreeSet(self.elementOrd);
  extend(combined, difference(self, other));
  extend(combined, difference(other, self));
  return iter(combined);
}

export function isSubset<T>(self: BTreeSet<T>, other: BTreeSet<T>): boolean {
  return all(iter(self), (value) => contains(other, value));
}

export function isSuperset<T>(self: BTreeSet<T>, other: BTreeSet<T>): boolean {
  return isSubset(other, self);
}

export function isDisjoint<T>(self: BTreeSet<T>, other: BTreeSet<T>): boolean {
  return all(iter(self), (value) => !contains(other, value));
}

export function PartialEqBTreeSet<T>(_element: PartialEq<T>): PartialEq<BTreeSet<T>> {
  return {
    eq: (left, right) => len(left) === len(right) && isSubset(left, right),
  };
}

export function PartialOrdBTreeSet<T>(element: PartialOrd<T>): PartialOrd<BTreeSet<T>> {
  return {
    partialCmp: (left, right) => {
      const leftIter = iter(left);
      const rightIter = iter(right);
      while (true) {
        const leftValue = leftIter.next();
        const rightValue = rightIter.next();
        if (leftValue === null) return rightValue === null ? "Equal" : "Less";
        if (rightValue === null) return "Greater";
        const ordering = element.partialCmp(
          unwrapSome<T>(leftValue),
          unwrapSome<T>(rightValue),
        );
        if (ordering === null || ordering !== "Equal") return ordering;
      }
    },
  };
}

export function OrdBTreeSet<T>(element: Ord<T>): Ord<BTreeSet<T>> {
  return {
    cmp: (left, right) =>
      PartialOrdBTreeSet({ partialCmp: element.cmp }).partialCmp(
        left,
        right,
      ) ?? "Equal",
  };
}

export function HashBTreeSet<T>(element: Hash<T>): Hash<BTreeSet<T>> {
  return {
    hash: (set, state: Hasher) => {
      writeUsizeHasher(state, len(set));
      for (const value of set) element.hash(value, state);
	return undefined;
    },
  };
}

export function CloneBTreeSet<T>(element: Clone<T>): Clone<BTreeSet<T>> {
  return {
    clone: (source) => {
      const result = newBTreeSet(source.elementOrd);
      for (const value of source) insertUndropped(result, element.clone(value));
      return result;
    },
  };
}

export function DebugBTreeSet<T>(element: Debug<T>): Debug<BTreeSet<T>> {
  return {
    fmt: (set, formatter: Formatter) => {
      const builder = debugSetFormatter(formatter);
      entriesDebugList(builder, set, element);
      finishDebugList(builder);
    },
  };
}

export function DefaultBTreeSet<T>(ord: Ord<T>): Default<BTreeSet<T>> {
  return { default: () => newBTreeSet(ord) };
}
