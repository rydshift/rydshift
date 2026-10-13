import type { Clone, Debug, Default, Hash, PartialEq } from "../../lang/traits.ts";
import type { Formatter } from "../../fmt/fmt.ts";
import { Hasher, finish as finishHasher } from "../../hash/hash.ts";
import type { Option } from "../../option/index.ts";
import { some, unwrapSome } from "../../option/option.ts";
import type { Ref } from "../../lang/ref.ts";
import { ref } from "../../lang/ref.ts";
import { Iter } from "../../iter/iter.ts";
import {
	Entry,
	andModify as andModifyEntry,
	andModifyValue as andModifyValueEntry,
	insertEntry as insertEntryEntry,
	keyEntry,
	orDefault as orDefaultEntry,
	orDefaultValue as orDefaultValueEntry,
	orInsert as orInsertEntry,
	orInsertValue as orInsertValueEntry,
	orInsertWith as orInsertWithEntry,
	orInsertWithKey as orInsertWithKeyEntry,
	orInsertWithKeyValue as orInsertWithKeyValueEntry,
	orInsertWithValue as orInsertWithValueEntry,
} from "./entry.ts";
import { panic } from "../../lang/panic.ts";
import { map } from "../../iter/adapters.ts";
import { of } from "../../iter/sources.ts";
import { debugMap as debugMapFormatter, entryDebugMap, finishDebugMap } from "../../fmt/fmt.ts";

export interface PrimitiveKeyRecord {
  readonly primitiveKey?: boolean;
}
declare module "../../lang/traits.ts" {
  interface Hash<T> extends PrimitiveKeyRecord {}
}
type KeyHash<K> = Hash<K>;
type Pair<K, V> = { key: K; value: V; hash: bigint };
type EntryDrops<K, V> = {
  readonly key?: (key: K) => void;
  readonly value?: (value: V) => void;
};

export class HashMap<K, V> implements Iterable<[K, V]> {
  readonly native: Map<K, V> | null;
  readonly buckets = new Map<bigint, Pair<K, V>[]>();
  readonly order: Pair<K, V>[] = [];

  constructor(
    public readonly keyHash: KeyHash<K>,
    public readonly keyEq: PartialEq<K>,
  ) {
    this.native = keyHash.primitiveKey === true ? new Map<K, V>() : null;
  }
  [Symbol.iterator](): Iterator<[K, V]> {
    if (this.native !== null) return this.native.entries();
    return this.order.map((pair): [K, V] => [pair.key, pair.value])
      [Symbol.iterator]();
  }
}

export function newHashMap<K, V>(keyHash: KeyHash<K>, keyEq: PartialEq<K>): HashMap<K, V> {
  return new HashMap(keyHash, keyEq);
}

export function withCapacity<K, V>(_capacity: number, keyHash: KeyHash<K>, keyEq: PartialEq<K>): HashMap<K, V> {
  return new HashMap(keyHash, keyEq);
}

export function from<K, V>(entries: Iterable<[K, V]>, keyHash: KeyHash<K>, keyEq: PartialEq<K>, drops?: EntryDrops<K, V>): HashMap<K, V> {
  const map = newHashMap<K, V>(keyHash, keyEq);
  extend(map, entries, drops);
  return map;
}

export function insert<K, V>(map: HashMap<K, V>, key: K, value: V, dropKey?: (key: K) => void): Option<V> {
  const existing = containsKey(map, key);
  const previous = insertUndropped(map, key, value);
  if (existing) dropKey?.(key);
  return previous;
}

export function getOrInsertWith<K, V>(map: HashMap<K, V>, key: K, producer: () => V): Ref<V> {
  return orInsertWithEntry(entryHashMap(map, key), producer);
}

export function getOrInsertWithValue<K, V>(map: HashMap<K, V>, key: K, producer: () => V): V {
  return orInsertWithValueEntry(entryHashMap(map, key), producer);
}

export function valuesMutValue<K, V>(map: HashMap<K, V>): Iter<V> {
  return values(map);
}

export function iterMutValue<K, V>(map: HashMap<K, V>): Iter<[K, V]> {
  return iter(map);
}

export function entryKey<K, V>(entry: Entry<K, V>): K {
  return keyEntry(entry);
}

export function andModify<K, V>(entry: Entry<K, V>, modifier: (value: Ref<V>) => void): Entry<K, V> {
  return andModifyEntry(entry, modifier);
}

export function andModifyValue<K, V>(entry: Entry<K, V>, modifier: (value: V) => void): Entry<K, V> {
  return andModifyValueEntry(entry, modifier);
}

export function orInsert<K, V>(entry: Entry<K, V>, value: V): Ref<V> {
  return orInsertEntry(entry, value);
}

export function orInsertValue<K, V>(entry: Entry<K, V>, value: V): V {
  return orInsertValueEntry(entry, value);
}

export function orInsertWith<K, V>(entry: Entry<K, V>, producer: () => V): Ref<V> {
  return orInsertWithEntry(entry, producer);
}

export function orInsertWithValue<K, V>(entry: Entry<K, V>, producer: () => V): V {
  return orInsertWithValueEntry(entry, producer);
}

export function orInsertWithKey<K, V>(entry: Entry<K, V>, producer: (key: K) => V): Ref<V> {
  return orInsertWithKeyEntry(entry, producer);
}

export function orInsertWithKeyValue<K, V>(entry: Entry<K, V>, producer: (key: K) => V): V {
  return orInsertWithKeyValueEntry(entry, producer);
}

export function orDefault<K, V>(entry: Entry<K, V>, defaultRecord: Default<V>): Ref<V> {
  return orDefaultEntry(entry, defaultRecord);
}

export function orDefaultValue<K, V>(entry: Entry<K, V>, defaultRecord: Default<V>): V {
  return orDefaultValueEntry(entry, defaultRecord);
}

export function insertEntry<K, V>(entry: Entry<K, V>, value: V): Entry<K, V> {
  return insertEntryEntry(entry, value);
}

export function hashHashMap<K, V>(self: HashMap<K, V>, key: K): bigint {
  const hasher = new Hasher();
  self.keyHash.hash(key, hasher);
  return finishHasher(hasher);
}

export function nativeEntry<K, V>(self: HashMap<K, V>, key: K): [K, V] | null {
  if (self.native === null || !self.native.has(key)) return null;
  for (const entry of self.native) {
    if (Object.is(entry[0], key) || entry[0] === key) return entry;
  }
  return null;
}

export function pairHashMap<K, V>(self: HashMap<K, V>, key: K): Pair<K, V> | null {
  const bucket = self.buckets.get(hashHashMap(self, key));
  if (bucket === undefined) return null;
  return bucket.find((candidate) => self.keyEq.eq(candidate.key, key)) ??
    null;
}

export function storedKeyHashMap<K, V>(self: HashMap<K, V>, key: K): Option<K> {
  if (self.native !== null) {
    for (const stored of self.native.keys()) {
      if (self.keyEq.eq(stored, key)) return some(stored);
    }
    return null;
  }
  const pair = pairHashMap(self, key);
  return pair === null ? null : some(pair.key);
}

export function insertUndropped<K, V>(self: HashMap<K, V>, key: K, value: V): Option<V> {
  if (self.native !== null) {
    const previous = nativeEntry(self, key);
    self.native.set(key, value);
    return previous === null ? null : some(previous[1]);
  }
  const hash = hashHashMap(self, key);
  const bucket = self.buckets.get(hash);
  if (bucket !== undefined) {
    const existing = bucket.find((candidate) =>
      self.keyEq.eq(candidate.key, key)
    );
    if (existing !== undefined) {
      const previous = existing.value;
      existing.value = value;
      return some(previous);
    }
  }
  const pair = { key, value, hash };
  if (bucket === undefined) self.buckets.set(hash, [pair]);
  else bucket.push(pair);
  self.order.push(pair);
  return null;
}

export function insertPlace<K, V>(self: HashMap<K, V>, key: K, value: V): Ref<V> {
  insertUndropped(self, key, value);
  const place = getMut(self, key);
  if (place === null) throw new Error("inserted hash map entry is missing");
  return unwrapSome(place);
}

export function get<K, V>(self: HashMap<K, V>, key: K): Option<V> {
  if (self.native !== null) {
    const entry = nativeEntry(self, key);
    return entry === null ? null : some(entry[1]);
  }
  const pair = pairHashMap(self, key);
  return pair === null ? null : some(pair.value);
}

export function getMut<K, V>(self: HashMap<K, V>, key: K): Option<Ref<V>> {
  if (self.native !== null) {
    if (!self.native.has(key)) return null;
    return some(ref(() => {
      const entry = nativeEntry(self, key);
      if (entry === null) throw new Error("hash map entry was removed");
      return entry[1];
    }, (value) => {
      self.native?.set(key, value);
    }));
  }
  const pair = pairHashMap(self, key);
  return pair === null ? null : some(ref(() => pair.value, (value) => {
    pair.value = value;
  }));
}

export function remove<K, V>(self: HashMap<K, V>, key: K): Option<V> {
  if (self.native !== null) {
    const entry = nativeEntry(self, key);
    if (entry === null) return null;
    self.native.delete(key);
    return some(entry[1]);
  }
  const pair = pairHashMap(self, key);
  if (pair === null) return null;
  const bucket = self.buckets.get(pair.hash);
  if (bucket !== undefined) {
    const index = bucket.indexOf(pair);
    if (index >= 0) bucket.splice(index, 1);
    if (bucket.length === 0) self.buckets.delete(pair.hash);
  }
  const orderIndex = self.order.indexOf(pair);
  if (orderIndex >= 0) self.order.splice(orderIndex, 1);
  return some(pair.value);
}

export function removeEntry<K, V>(self: HashMap<K, V>, key: K): Option<[K, V]> {
  const storedKey = storedKeyHashMap(self, key);
  if (storedKey === null) return null;
  const value = remove(self, key);
  return value === null
    ? null
    : some([unwrapSome<K>(storedKey), unwrapSome<V>(value)]);
}

export function indexHashMap<K, V>(self: HashMap<K, V>, key: K): V {
  const value = get(self, key);
  if (value === null) panic("no entry found for key");
  return unwrapSome<V>(value);
}

export function containsKey<K, V>(self: HashMap<K, V>, key: K): boolean {
  return self.native !== null
    ? self.native.has(key)
    : pairHashMap(self, key) !== null;
}

export function len<K, V>(self: HashMap<K, V>): number {
  return self.native?.size ?? self.order.length;
}

export function isEmpty<K, V>(self: HashMap<K, V>): boolean {
  return len(self) === 0;
}

export function clear<K, V>(self: HashMap<K, V>, drops?: EntryDrops<K, V>): undefined {
  if (drops !== undefined) {
    for (const [key, value] of self) {
      drops.key?.(key);
      drops.value?.(value);
    }
  }
  self.native?.clear();
  self.buckets.clear();
  self.order.length = 0;
}

export function keys<K, V>(self: HashMap<K, V>): Iter<K> {
  return map(iter(self), (pair) => pair[0]);
}

export function values<K, V>(self: HashMap<K, V>): Iter<V> {
  return map(iter(self), (pair) => pair[1]);
}

export function valuesMut<K, V>(self: HashMap<K, V>): Iter<Ref<V>> {
  return map(iterMut(self), (pair) => pair[1]);
}

export function iter<K, V>(self: HashMap<K, V>): Iter<[K, V]> {
  return of(Array.from(self));
}

export function iterMut<K, V>(self: HashMap<K, V>): Iter<[K, Ref<V>]> {
  return of(
    Array.from(self).map(([key]): [K, Ref<V>] => {
      const place = getMut(self, key);
      if (place === null) throw new Error("hash map entry is missing");
      return [key, unwrapSome<Ref<V>>(place)];
    }),
  );
}

export function drain<K, V>(self: HashMap<K, V>, dropEntry?: (entry: [K, V]) => void): Iter<[K, V]> {
  const entries = Array.from(self);
  clear(self);
  return of(entries, dropEntry);
}

export function retain<K, V>(self: HashMap<K, V>, predicate: (key: K, value: Ref<V>) => boolean, drops?: EntryDrops<K, V>): undefined {
  for (const [key] of Array.from(self)) {
    const value = getMut(self, key);
    if (value !== null && !predicate(key, unwrapSome<Ref<V>>(value))) {
      const removed = removeEntry(self, key);
      if (removed !== null) {
        const [removedKey, removedValue] = unwrapSome(removed);
        drops?.key?.(removedKey);
        drops?.value?.(removedValue);
      }
    }
  }
}

export function retainValue<K, V>(self: HashMap<K, V>, predicate: (key: K, value: V) => boolean, drops?: EntryDrops<K, V>): undefined {
  for (const [key, value] of Array.from(self)) {
    if (!predicate(key, value)) {
      const removed = removeEntry(self, key);
      if (removed !== null) {
        const [removedKey, removedValue] = unwrapSome(removed);
        drops?.key?.(removedKey);
        drops?.value?.(removedValue);
      }
    }
  }
}

export function extend<K, V>(self: HashMap<K, V>, entries: Iterable<[K, V]>, drops?: EntryDrops<K, V>): undefined {
  for (const [key, value] of entries) {
    const existing = containsKey(self, key);
    const previous = insertUndropped(self, key, value);
    if (existing) drops?.key?.(key);
    if (previous !== null) drops?.value?.(unwrapSome<V>(previous));
  }
}

export function entryHashMap<K, V>(self: HashMap<K, V>, key: K): Entry<K, V> {
  return new Entry(self, key);
}

export function PartialEqHashMap<K, V>(_keyEq: PartialEq<K>, valueEq: PartialEq<V>): PartialEq<HashMap<K, V>> {
  return {
    eq: (left, right) =>
      len(left) === len(right) && Array.from(left).every(([key, value]) => {
        const other = get(right, key);
        return other !== null && valueEq.eq(value, unwrapSome<V>(other));
      }),
  };
}

export function CloneHashMap<K, V>(keyClone: Clone<K>, valueClone: Clone<V>): Clone<HashMap<K, V>> {
  return {
    clone: (source) => {
      const result = newHashMap<K, V>(source.keyHash, source.keyEq);
      for (const [key, value] of source) {
        insertUndropped(result, keyClone.clone(key), valueClone.clone(value));
      }
      return result;
    },
  };
}

export function DebugHashMap<K, V>(keyDebug: Debug<K>, valueDebug: Debug<V>): Debug<HashMap<K, V>> {
  return {
    fmt: (map, formatter: Formatter) => {
      const builder = debugMapFormatter(formatter);
      for (const [key, value] of map) {
        entryDebugMap(builder,
          key,
          value,
          keyDebug,
          valueDebug,
        );
      }
      finishDebugMap(builder);
    },
  };
}

export function DefaultHashMap<K, V>(keyHash: KeyHash<K>, keyEq: PartialEq<K>): Default<HashMap<K, V>> {
  return { default: () => newHashMap(keyHash, keyEq) };
}
