// `HashSet`: a `HashMap` of its elements to nothing, as Rust's is, so it hashes and compares
// elements exactly as the map does keys. Its operations of two sets walk the set std walks for
// their lengths, and look each element up in the other.

import type { Clone, Debug, Default, Hash, PartialEq } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Option } from "../../option/index.ts";
import type { ArrayIter, ChainIter, FilterIter, Iter } from "../../iter/iter.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import { panic } from "../../lang/panic.ts";
import {
  HashMap,
  clear as clearHashMap,
  containsKey as containsKeyHashMap,
  extendFrom,
  guarded,
  insert as insertHashMap,
  insertNoGrow,
  keys as keysHashMap,
  len as lenHashMap,
  locate,
  newHashMap,
  remove as removeHashMap,
  reserveFor,
  retainValue as retainHashMap,
  storedKeyHashMap,
  withCapacity as withCapacityHashMap,
} from "../hash-map/hash-map.ts";
import { CloneHashMap } from "../hash-map/records.ts";
import { chain, filter } from "../../iter/adapters.ts";
import { all } from "../../iter/consumers.ts";
import { of } from "../../iter/sources.ts";
import { cloneArray, cloneChain, cloneFilter } from "../../iter/clone.ts";
import { cloneShared } from "../../lang/closure.ts";
import { debugSet as debugSetFormatter, entriesDebugList, finishDebugList } from "../../fmt/fmt.ts";

export class HashSet<T> implements Iterable<T> {
  constructor(public readonly map: HashMap<T, true>) {}
  [Symbol.iterator](): Iterator<T> {
    return keysHashMap(this.map)[Symbol.iterator]();
  }
}

export function newHashSet<T>(hash: Hash<T>, eq: PartialEq<T>, layout?: SortLayout): HashSet<T> {
  return new HashSet(newHashMap(hash, eq, layout));
}

export function withCapacity<T>(capacity: number, hash: Hash<T>, eq: PartialEq<T>, layout?: SortLayout): HashSet<T> {
  return new HashSet(withCapacityHashMap(capacity, hash, eq, layout));
}

export function from<T>(
  values: Iterable<T>,
  hash: Hash<T>,
  eq: PartialEq<T>,
  layout: SortLayout | undefined,
  dropValue?: (value: T) => void,
): HashSet<T> {
  const set = newHashSet(hash, eq, layout);
  extend(set, values, dropValue);
  return set;
}

/** Inserts `value`; one equal to an element is dropped, and the element stays. */
export function insert<T>(set: HashSet<T>, value: T, dropValue?: (value: T) => void): boolean {
  return insertHashMap(set.map, value, true, dropValue === undefined ? undefined : { key: dropValue }) === null;
}

export function get<T>(self: HashSet<T>, value: T): Option<T> {
  return storedKeyHashMap(self.map, value);
}

/**
 * The element equal to `value`, or `producer`'s, inserted with the hash of `value`. One the
 * producer makes that is not equal to `value` panics, and is dropped.
 */
export function getOrInsertWith<T>(
  self: HashSet<T>,
  value: T,
  producer: (value: T) => T,
  dropValue?: (value: T) => void,
): T {
  const { hash, pair } = locate(self.map, value);
  if (pair !== null) return pair.key;
  const made = producer(value);
  guarded(() => {
    if (!self.map.keyEq.eq(value, made)) {
      panic("key used for Entry creation is not equivalent to the one used for insertion");
    }
    reserveFor(self.map, 1);
  }, () => dropValue?.(made));
  insertNoGrow(self.map, hash, made, true);
  return made;
}

/** Removes the element equal to `value`, and drops it. */
export function remove<T>(self: HashSet<T>, value: T, dropValue?: (value: T) => void): boolean {
  return removeHashMap(self.map, value, dropValue === undefined ? undefined : { key: dropValue }) !== null;
}

export function contains<T>(self: HashSet<T>, value: T): boolean {
  return containsKeyHashMap(self.map, value);
}

export function len<T>(self: HashSet<T>): number {
  return lenHashMap(self.map);
}

export function isEmpty<T>(self: HashSet<T>): boolean {
  return len(self) === 0;
}

export function clear<T>(self: HashSet<T>, dropValue?: (value: T) => void): undefined {
  clearHashMap(self.map, dropValue === undefined ? undefined : { key: dropValue });
}

export function iter<T>(self: HashSet<T>): ArrayIter<T> {
  return keysHashMap(self.map);
}

export function drain<T>(self: HashSet<T>, dropValue?: (value: T) => void): ArrayIter<T> {
  const values = Array.from(self);
  clearHashMap(self.map);
  return of(values, dropValue);
}

export function retain<T>(self: HashSet<T>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  retainHashMap(self.map, (key) => predicate(key), dropValue === undefined ? undefined : { key: dropValue });
}

export function extend<T>(self: HashSet<T>, values: Iterable<T>, dropValue?: (value: T) => void): undefined {
  extendFrom(self.map, values, (value): [T, true] => [value, true], dropValue === undefined ? undefined : { key: dropValue });
}

/** The larger set's elements, then those of the smaller it does not have. */
export function union<T>(self: HashSet<T>, other: HashSet<T>): ChainIter<T> {
  const [larger, smaller] = len(self) >= len(other) ? [self, other] : [other, self];
  return chain(iter(larger), difference(smaller, larger));
}

/** The smaller set's elements the larger has. */
export function intersection<T>(self: HashSet<T>, other: HashSet<T>): FilterIter<T> {
  const [smaller, larger] = len(self) <= len(other) ? [self, other] : [other, self];
  return filter(iter(smaller), (value) => contains(larger, value));
}

export function difference<T>(self: HashSet<T>, other: HashSet<T>): FilterIter<T> {
  return filter(iter(self), (value) => !contains(other, value));
}

export function symmetricDifference<T>(self: HashSet<T>, other: HashSet<T>): ChainIter<T> {
  return chain(difference(self, other), difference(other, self));
}

export function isSubset<T>(self: HashSet<T>, other: HashSet<T>): boolean {
  return len(self) <= len(other) && all(iter(self), (value) => contains(other, value));
}

export function isSuperset<T>(self: HashSet<T>, other: HashSet<T>): boolean {
  return isSubset(other, self);
}

export function isDisjoint<T>(self: HashSet<T>, other: HashSet<T>): boolean {
  return len(self) <= len(other)
    ? all(iter(self), (value) => !contains(other, value))
    : all(iter(other), (value) => !contains(self, value));
}

export function PartialEqHashSet<T>(_element: PartialEq<T>): PartialEq<HashSet<T>> {
  return { eq: (left, right) => len(left) === len(right) && all(iter(left), (value) => contains(right, value)) };
}

/** A set of the same table, its elements cloned; a clone that panics drops those made. */
export function CloneHashSet<T>(element: Clone<T>, dropElement?: (value: T) => void): Clone<HashSet<T>> {
  const maps = CloneHashMap<T, true>(element, { clone: (value) => value }, dropElement === undefined ? undefined : { key: dropElement });
  return { clone: (source) => new HashSet(maps.clone(source.map)) };
}

export function DebugHashSet<T>(element: Debug<T>): Debug<HashSet<T>> {
  return {
    fmt: (set, formatter: Formatter) => {
      const builder = debugSetFormatter(formatter);
      entriesDebugList(builder, set, element);
      finishDebugList(builder);
    },
  };
}

export function DefaultHashSet<T>(hash: Hash<T>, eq: PartialEq<T>, layout?: SortLayout): Default<HashSet<T>> {
  return { default: () => newHashSet(hash, eq, layout) };
}

/** `hash_set::Difference` and `Intersection`, which borrow: their `Clone` asks for nothing. */
export function cloneDifference<T>(): Clone<FilterIter<T>> {
  return cloneFilter(cloneArray<T>(), cloneShared<(value: T) => boolean>());
}

/** `hash_set::Union`, which borrows: the larger set's elements, then a difference. */
export function cloneUnion<T>(): Clone<ChainIter<T>> {
  return cloneChain(cloneArray<T>(), cloneDifference<T>());
}

/** `hash_set::SymmetricDifference`, which borrows: two differences. */
export function cloneSymmetricDifference<T>(): Clone<ChainIter<T>> {
  return cloneChain(cloneDifference<T>(), cloneDifference<T>());
}
