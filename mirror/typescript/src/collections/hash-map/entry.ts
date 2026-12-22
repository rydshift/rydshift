// `hash_map::Entry`: made by one hash of its key and one search, which every operation on the
// entry builds on, as Rust's does. A vacant entry has made room for itself when it was made.

import type { Default } from "../../lang/traits.ts";
import type { Ref } from "../../lang/ref.ts";
import { panic } from "../../lang/panic.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { type HashMap, type Pair, guarded, locate, placeOf, reserveFor } from "./hash-map.ts";
import type { Located, Store } from "./store/store.ts";
import { stdAt } from "../../lang/std-site.ts";
import { HASH_MAP_EQUIVALENT_KEY } from "../../lang/std-locations.ts";

/** An entry holds what Rust's holds: where the map keeps its entries, not the map. */
export class Entry<K, V> {
  constructor(
    public readonly store: Store<K, V>,
    public readonly entryKey: K,
    /** The hash of the key, which a vacant entry inserts with. */
    public readonly hash: bigint,
    /** The entry an occupied one is, and where it is. */
    public found: Located<K, V> | null,
    /** What drops the key of a vacant entry dropped as a panic unwinds out of what it inserts. */
    public readonly dropKey?: (key: K) => void,
  ) {}

  /** Where it lends the value of an entry from, where the program reads that (`placed.ts`). */
  placing?: (located: Located<K, V>) => Ref<V>;
}

/** The place of the value of `located`, which `self` lends. */
function lent<K, V>(self: Entry<K, V>, located: Located<K, V>): Ref<V> {
  return self.placing === undefined ? placeOf(located.pair) : self.placing(located);
}

/**
 * The entry of `key`: the key is hashed and searched for, each stored key asked whether it is
 * `key` (`rustc_entry`), and a vacant entry makes room for one more, hashing every key again when
 * entries move. An occupied entry drops `key`, as does a panic.
 */
export function entryHashMap<K, V, S>(self: HashMap<K, V, S>, key: K, drops?: EntryDrops<K, V>): Entry<K, V> {
  const { hash, found } = guarded(() => {
    const located = locate(self, key, (stored) => self.keyEq.eq(stored, key, stdAt(HASH_MAP_EQUIVALENT_KEY)));
    if (located.found === null) reserveFor(self, 1, drops);
    return located;
  }, () => drops?.key?.(key));
  if (found !== null) drops?.key?.(key);
  return new Entry(self.store, key, hash, found, drops?.key);
}

export function keyEntry<K, V>(self: Entry<K, V>): K {
  return self.found === null ? self.entryKey : self.found.pair.key;
}

function inserted<K, V>(self: Entry<K, V>, value: V): Ref<V> {
  self.found = self.store.insertNoGrow(self.hash, { key: self.entryKey, value, hash: self.hash });
  return lent(self, self.found);
}

export function andModify<K, V>(self: Entry<K, V>, modifier: (value: Ref<V>) => void): Entry<K, V> {
  if (self.found !== null) modifier(lent(self, self.found));
  return self;
}

export function andModifyValue<K, V>(self: Entry<K, V>, modifier: (value: V) => void): Entry<K, V> {
  if (self.found !== null) modifier(lent(self, self.found).v);
  return self;
}

/** The entry's value, or `value` inserted; an occupied entry drops `value`. */
export function orInsert<K, V>(self: Entry<K, V>, value: V, dropValue?: (value: V) => void): Ref<V> {
  if (self.found === null) return inserted(self, value);
  dropValue?.(value);
  return lent(self, self.found);
}

/** The value a vacant entry is given by `producer`: a panic in it drops the entry, and its key with it. */
function produced<K, V>(self: Entry<K, V>, producer: () => V): V {
  return guarded(producer, () => self.dropKey?.(self.entryKey));
}

export function orInsertWith<K, V>(self: Entry<K, V>, producer: () => V): Ref<V> {
  return self.found === null ? inserted(self, produced(self, producer)) : lent(self, self.found);
}

export function orInsertWithKey<K, V>(self: Entry<K, V>, producer: (key: K) => V): Ref<V> {
  return self.found === null ? inserted(self, produced(self, () => producer(self.entryKey))) : lent(self, self.found);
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
  if (self.found === null) {
    inserted(self, value);
    return self;
  }
  const previous = self.found.pair.value;
  self.found.pair.value = value;
  dropValue?.(previous);
  return self;
}

/** A value for `key`: the one there, or `producer`'s, inserted. */
export function getOrInsertWith<K, V, S>(map: HashMap<K, V, S>, key: K, producer: () => V): Ref<V> {
  return orInsertWith(entryHashMap(map, key), producer);
}

export function getOrInsertWithValue<K, V, S>(map: HashMap<K, V, S>, key: K, producer: () => V): V {
  return orInsertWithValue(entryHashMap(map, key), producer);
}

/** Drops an entry: a vacant one holds the key it was made with. */
export function dropVacant<K, V>(self: Entry<K, V>, dropKey: (key: K) => void): undefined {
  if (self.found === null) dropKey(self.entryKey);
  return undefined;
}

/** `Entry::Occupied`: whether the entry holds a pair, which a vacant one does not. */
export function isOccupied<K, V>(self: Entry<K, V>): boolean {
  return self.found !== null;
}

/** Where the pair of an `OccupiedEntry` is, which only a pattern that saw it occupied makes. */
function occupied<K, V>(self: Entry<K, V>): Located<K, V> {
  if (self.found === null) panic("internal error: an occupied entry holds no pair");
  return self.found;
}

function occupiedPair<K, V>(self: Entry<K, V>): Pair<K, V> {
  return occupied(self).pair;
}

export function occupiedGet<K, V>(self: Entry<K, V>): V {
  return lent(self, occupied(self)).v;
}

export function occupiedGetMut<K, V>(self: Entry<K, V>): Ref<V> {
  return lent(self, occupied(self));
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
  const [key, value] = occupiedRemoveEntry(self);
  dropKey?.(key);
  return value;
}

export function occupiedRemoveEntry<K, V>(self: Entry<K, V>): [K, V] {
  const found = occupied(self);
  self.store.remove(found);
  return [found.pair.key, found.pair.value];
}

/** The key a vacant entry was made with, given back with the entry. */
export function vacantIntoKey<K, V>(self: Entry<K, V>): K {
  return self.entryKey;
}
