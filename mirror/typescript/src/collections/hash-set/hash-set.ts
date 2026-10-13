import type { Clone, Debug, Default, Hash, PartialEq } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import type { Option } from "../../option/index.ts";
import { unwrapSome } from "../../option/option.ts";
import { Iter } from "../../iter/iter.ts";
import {
	HashMap,
	clear as clearHashMap,
	containsKey as containsKeyHashMap,
	insertUndropped as insertUndroppedHashMap,
	isEmpty as isEmptyHashMap,
	keys as keysHashMap,
	len as lenHashMap,
	newHashMap,
	remove as removeHashMap,
	retain as retainHashMap,
	storedKeyHashMap,
} from "../hash-map/hash-map.ts";
import { chain, filter } from "../../iter/adapters.ts";
import { all } from "../../iter/consumers.ts";
import { of } from "../../iter/sources.ts";
import { debugSet as debugSetFormatter, entriesDebugList, finishDebugList } from "../../fmt/fmt.ts";

type KeyHash<T> = Hash<T>;

export class HashSet<T> implements Iterable<T> {
  constructor(
    public readonly map: HashMap<T, true>,
    public readonly keyHash: KeyHash<T>,
    public readonly keyEq: PartialEq<T>,
  ) {}
  [Symbol.iterator](): Iterator<T> {
    return keysHashMap(this.map)[Symbol.iterator]();
  }
}

export function newHashSet<T>(hash: KeyHash<T>, eq: PartialEq<T>): HashSet<T> {
  return new HashSet(newHashMap(hash, eq), hash, eq);
}

export function withCapacity<T>(_capacity: number, hash: KeyHash<T>, eq: PartialEq<T>): HashSet<T> {
  return newHashSet(hash, eq);
}

export function from<T>(values: Iterable<T>, hash: KeyHash<T>, eq: PartialEq<T>, dropValue?: (value: T) => void): HashSet<T> {
  const set = newHashSet(hash, eq);
  extend(set, values, dropValue);
  return set;
}

export function insert<T>(set: HashSet<T>, value: T, dropValue?: (value: T) => void): boolean {
  const inserted = insertUndropped(set, value);
  if (!inserted) dropValue?.(value);
  return inserted;
}

export function insertUndropped<T>(self: HashSet<T>, value: T): boolean {
  return insertUndroppedHashMap(self.map, value, true) === null;
}

export function get<T>(self: HashSet<T>, value: T): Option<T> {
  return storedKeyHashMap(self.map, value);
}

export function getOrInsertWith<T>(self: HashSet<T>, value: T, producer: (value: T) => T): T {
  const stored = get(self, value);
  if (stored !== null) return unwrapSome<T>(stored);
  const inserted = producer(value);
  insertUndropped(self, inserted);
  return inserted;
}

export function remove<T>(self: HashSet<T>, value: T): boolean {
  return removeHashMap(self.map, value) !== null;
}

export function contains<T>(self: HashSet<T>, value: T): boolean {
  return containsKeyHashMap(self.map, value);
}

export function len<T>(self: HashSet<T>): number {
  return lenHashMap(self.map);
}

export function isEmpty<T>(self: HashSet<T>): boolean {
  return isEmptyHashMap(self.map);
}

export function clear<T>(self: HashSet<T>, dropValue?: (value: T) => void): undefined {
  clearHashMap(self.map, dropValue === undefined ? undefined : { key: dropValue });
}

export function iter<T>(self: HashSet<T>): Iter<T> {
  return keysHashMap(self.map);
}

export function drain<T>(self: HashSet<T>, dropValue?: (value: T) => void): Iter<T> {
  const values = Array.from(self);
  clearHashMap(self.map);
  return of(values, dropValue);
}

export function retain<T>(self: HashSet<T>, predicate: (value: T) => boolean, dropValue?: (value: T) => void): undefined {
  retainHashMap(self.map,
    (key) => predicate(key),
    dropValue === undefined ? undefined : { key: dropValue },
  );
}

export function extend<T>(self: HashSet<T>, values: Iterable<T>, dropValue?: (value: T) => void): undefined {
  for (const value of values) {
    if (!insertUndropped(self, value)) dropValue?.(value);
  }
}

export function union<T>(self: HashSet<T>, other: HashSet<T>): Iter<T> {
  return chain(iter(self),
    filter(iter(other), (value) => !contains(self, value)),
  );
}

export function intersection<T>(self: HashSet<T>, other: HashSet<T>): Iter<T> {
  return filter(iter(self), (value) => contains(other, value));
}

export function difference<T>(self: HashSet<T>, other: HashSet<T>): Iter<T> {
  return filter(iter(self), (value) => !contains(other, value));
}

export function symmetricDifference<T>(self: HashSet<T>, other: HashSet<T>): Iter<T> {
  return chain(difference(self, other), difference(other, self));
}

export function isSubset<T>(self: HashSet<T>, other: HashSet<T>): boolean {
  return all(iter(self), (value) => contains(other, value));
}

export function isSuperset<T>(self: HashSet<T>, other: HashSet<T>): boolean {
  return isSubset(other, self);
}

export function isDisjoint<T>(self: HashSet<T>, other: HashSet<T>): boolean {
  return all(iter(self), (value) => !contains(other, value));
}

export function PartialEqHashSet<T>(_element: PartialEq<T>): PartialEq<HashSet<T>> {
  return {
    eq: (left, right) => len(left) === len(right) && isSubset(left, right),
  };
}

export function CloneHashSet<T>(element: Clone<T>): Clone<HashSet<T>> {
  return {
    clone: (source) => {
      const result = newHashSet(source.keyHash, source.keyEq);
      for (const value of source) insertUndropped(result, element.clone(value));
      return result;
    },
  };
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

export function DefaultHashSet<T>(hash: KeyHash<T>, eq: PartialEq<T>): Default<HashSet<T>> {
  return { default: () => newHashSet(hash, eq) };
}
