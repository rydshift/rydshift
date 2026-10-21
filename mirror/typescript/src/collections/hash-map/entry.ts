// `hash_map::Entry`: made by one hash of its key and one search, which every operation on the
// entry builds on, as Rust's does. A vacant entry has made room for itself when it was made.

import type { Default } from "../../lang/traits.ts";
import type { Ref } from "../../lang/ref.ts";
import { panic } from "../../lang/panic.ts";
import { type HashMap, type Pair, guarded, insertNoGrow, locate, placeOf, reserveFor, unstore } from "./hash-map.ts";

export class Entry<K, V> {
  constructor(
    public readonly map: HashMap<K, V>,
    public readonly entryKey: K,
    /** The hash of the key, which a vacant entry inserts with. */
    public readonly hash: bigint,
    /** The entry an occupied one is. */
    public pair: Pair<K, V> | null,
  ) {}
}

/**
 * The entry of `key`: the key is hashed and searched for, and a vacant entry makes room for one
 * more, hashing every key again when the table grows. An occupied entry drops `key`, as does a
 * panic.
 */
export function entryHashMap<K, V>(self: HashMap<K, V>, key: K, dropKey?: (key: K) => void): Entry<K, V> {
  const { hash, pair } = guarded(() => {
    const found = locate(self, key);
    if (found.pair === null) reserveFor(self, 1);
    return found;
  }, () => dropKey?.(key));
  if (pair !== null) dropKey?.(key);
  return new Entry(self, key, hash, pair);
}

export function keyEntry<K, V>(self: Entry<K, V>): K {
  return self.pair === null ? self.entryKey : self.pair.key;
}

function inserted<K, V>(self: Entry<K, V>, value: V): Ref<V> {
  const pair = insertNoGrow(self.map, self.hash, self.entryKey, value);
  self.pair = pair;
  return placeOf(pair);
}

export function andModify<K, V>(self: Entry<K, V>, modifier: (value: Ref<V>) => void): Entry<K, V> {
  if (self.pair !== null) modifier(placeOf(self.pair));
  return self;
}

export function andModifyValue<K, V>(self: Entry<K, V>, modifier: (value: V) => void): Entry<K, V> {
  if (self.pair !== null) modifier(self.pair.value);
  return self;
}

/** The entry's value, or `value` inserted; an occupied entry drops `value`. */
export function orInsert<K, V>(self: Entry<K, V>, value: V, dropValue?: (value: V) => void): Ref<V> {
  if (self.pair === null) return inserted(self, value);
  dropValue?.(value);
  return placeOf(self.pair);
}

export function orInsertWith<K, V>(self: Entry<K, V>, producer: () => V): Ref<V> {
  return self.pair === null ? inserted(self, producer()) : placeOf(self.pair);
}

export function orInsertWithKey<K, V>(self: Entry<K, V>, producer: (key: K) => V): Ref<V> {
  return self.pair === null ? inserted(self, producer(self.entryKey)) : placeOf(self.pair);
}

export function orDefault<K, V>(self: Entry<K, V>, defaultRecord: Default<V>): Ref<V> {
  return orInsertWith(self, defaultRecord.default);
}

export function orInsertValue<K, V>(self: Entry<K, V>, value: V, dropValue?: (value: V) => void): V {
  return orInsert(self, value, dropValue).v;
}

export function orInsertWithValue<K, V>(self: Entry<K, V>, producer: () => V): V {
  return orInsertWith(self, producer).v;
}

export function orInsertWithKeyValue<K, V>(self: Entry<K, V>, producer: (key: K) => V): V {
  return orInsertWithKey(self, producer).v;
}

export function orDefaultValue<K, V>(self: Entry<K, V>, defaultRecord: Default<V>): V {
  return orDefault(self, defaultRecord).v;
}

/** Sets the entry's value, inserting it when the entry is vacant, and drops the one it held. */
export function insertEntry<K, V>(self: Entry<K, V>, value: V, dropValue?: (value: V) => void): Entry<K, V> {
  if (self.pair === null) {
    inserted(self, value);
    return self;
  }
  const previous = self.pair.value;
  self.pair.value = value;
  dropValue?.(previous);
  return self;
}

/** A value for `key`: the one there, or `producer`'s, inserted. */
export function getOrInsertWith<K, V>(map: HashMap<K, V>, key: K, producer: () => V): Ref<V> {
  return orInsertWith(entryHashMap(map, key), producer);
}

export function getOrInsertWithValue<K, V>(map: HashMap<K, V>, key: K, producer: () => V): V {
  return orInsertWithValue(entryHashMap(map, key), producer);
}

/** Drops an entry: a vacant one holds the key it was made with. */
export function dropVacant<K, V>(self: Entry<K, V>, dropKey: (key: K) => void): undefined {
  if (self.pair === null) dropKey(self.entryKey);
  return undefined;
}

/** `Entry::Occupied`: whether the entry holds a pair, which a vacant one does not. */
export function isOccupied<K, V>(self: Entry<K, V>): boolean {
  return self.pair !== null;
}

/** The pair of an `OccupiedEntry`, which only a pattern that saw it occupied makes. */
function occupiedPair<K, V>(self: Entry<K, V>): Pair<K, V> {
  if (self.pair === null) panic("internal error: an occupied entry holds no pair");
  return self.pair;
}

export function occupiedGet<K, V>(self: Entry<K, V>): V {
  return occupiedPair(self).value;
}

export function occupiedGetMut<K, V>(self: Entry<K, V>): Ref<V> {
  return placeOf(occupiedPair(self));
}

/** Sets the value, and gives back the one it held, which is not dropped. */
export function occupiedInsert<K, V>(self: Entry<K, V>, value: V): V {
  const pair = occupiedPair(self);
  const previous = pair.value;
  pair.value = value;
  return previous;
}

/** Takes the pair out of the map with no search, as Rust's does, and drops its key. */
export function occupiedRemove<K, V>(self: Entry<K, V>, dropKey?: (key: K) => void): V {
  const pair = occupiedPair(self);
  unstore(self.map, pair);
  dropKey?.(pair.key);
  return pair.value;
}

export function occupiedRemoveEntry<K, V>(self: Entry<K, V>): [K, V] {
  const pair = occupiedPair(self);
  unstore(self.map, pair);
  return [pair.key, pair.value];
}

/** The key a vacant entry was made with, given back with the entry. */
export function vacantIntoKey<K, V>(self: Entry<K, V>): K {
  return self.entryKey;
}
