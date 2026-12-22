// `btree_map::Entry`: made by one search, which every operation on the entry builds on, so an
// entry compares its key with the map's keys once, as Rust's does.

import type { Default } from "../../lang/traits.ts";
import type { Ref } from "../../lang/ref.ts";
import { panic } from "../../lang/panic.ts";
import { type BTreeMap, insertAtEdge, place, removeAt, searching } from "./btree-map.ts";
import { type Handle, keyAt, valueAt } from "./tree/node.ts";

export class BTreeEntry<K, V> {
  constructor(
    public readonly map: BTreeMap<K, V>,
    public readonly entryKey: K,
    /** The pair of an occupied entry. */
    public readonly kv: Handle<K, V> | null,
    /** Where a vacant entry inserts; null where the map has no tree yet. */
    public readonly edge: Handle<K, V> | null,
  ) {}

  /** Where it lends the value of a pair from, where the program reads that (`placed.ts`). */
  placing?: (kv: Handle<K, V>) => Ref<V>;
}

/** The place of the value of `kv`, which `self` lends. */
function lent<K, V>(self: BTreeEntry<K, V>, kv: Handle<K, V>): Ref<V> {
  return self.placing === undefined ? place(kv) : self.placing(kv);
}

/** The entry of `key`: an occupied one drops `key`, as does a comparison that panics. */
export function entryBTreeMap<K, V>(self: BTreeMap<K, V>, key: K, dropKey?: (key: K) => void): BTreeEntry<K, V> {
  const result = searching(self, key, () => dropKey?.(key));
  if (!result.found) return new BTreeEntry(self, key, null, result.edge);
  dropKey?.(key);
  return new BTreeEntry(self, key, result.kv, null);
}

export function keyBTreeEntry<K, V>(self: BTreeEntry<K, V>): K {
  return self.kv === null ? self.entryKey : keyAt(self.kv);
}

function inserted<K, V>(self: BTreeEntry<K, V>, value: V): Ref<V> {
  return lent(self, insertAtEdge(self.map, self.edge, self.entryKey, value));
}

export function andModifyBTreeEntry<K, V>(self: BTreeEntry<K, V>, modifier: (value: Ref<V>) => void): BTreeEntry<K, V> {
  if (self.kv !== null) modifier(lent(self, self.kv));
  return self;
}

export function andModifyValueBTreeEntry<K, V>(self: BTreeEntry<K, V>, modifier: (value: V) => void): BTreeEntry<K, V> {
  if (self.kv !== null) modifier(lent(self, self.kv).v);
  return self;
}

/** The entry's value, or `value` inserted; an occupied entry drops `value`. */
export function orInsertBTreeEntry<K, V>(self: BTreeEntry<K, V>, value: V, dropValue?: (value: V) => void): Ref<V> {
  if (self.kv === null) return inserted(self, value);
  dropValue?.(value);
  return lent(self, self.kv);
}

export function orInsertWithBTreeEntry<K, V>(self: BTreeEntry<K, V>, producer: () => V): Ref<V> {
  return self.kv === null ? inserted(self, producer()) : lent(self, self.kv);
}

export function orInsertWithKeyBTreeEntry<K, V>(self: BTreeEntry<K, V>, producer: (key: K) => V): Ref<V> {
  return self.kv === null ? inserted(self, producer(self.entryKey)) : lent(self, self.kv);
}

export function orDefaultBTreeEntry<K, V>(self: BTreeEntry<K, V>, defaultRecord: Default<V>): Ref<V> {
  return orInsertWithBTreeEntry(self, defaultRecord.default);
}

export function orInsertValueBTreeEntry<K, V>(self: BTreeEntry<K, V>, value: V, dropValue?: (value: V) => void): V {
  return orInsertBTreeEntry(self, value, dropValue).v;
}

export function orInsertWithValueBTreeEntry<K, V>(self: BTreeEntry<K, V>, producer: () => V): V {
  return orInsertWithBTreeEntry(self, producer).v;
}

export function orInsertWithKeyValueBTreeEntry<K, V>(self: BTreeEntry<K, V>, producer: (key: K) => V): V {
  return orInsertWithKeyBTreeEntry(self, producer).v;
}

export function orDefaultValueBTreeEntry<K, V>(self: BTreeEntry<K, V>, defaultRecord: Default<V>): V {
  return orDefaultBTreeEntry(self, defaultRecord).v;
}

/** Sets the entry's value, inserting it when the entry is vacant; the entry is then occupied. */
export function insertEntryBTreeEntry<K, V>(
  self: BTreeEntry<K, V>,
  value: V,
  dropValue?: (value: V) => void,
): BTreeEntry<K, V> {
  if (self.kv === null) {
    const kv = insertAtEdge(self.map, self.edge, self.entryKey, value);
    return new BTreeEntry(self.map, self.entryKey, kv, null);
  }
  const previous = valueAt(self.kv);
  self.kv.node.values[self.kv.index] = value;
  dropValue?.(previous);
  return self;
}

/** A value for `key`: the one there, or `producer`'s, inserted. */
export function getOrInsertWith<K, V>(map: BTreeMap<K, V>, key: K, producer: () => V): Ref<V> {
  return orInsertWithBTreeEntry(entryBTreeMap(map, key), producer);
}

export function getOrInsertWithValue<K, V>(map: BTreeMap<K, V>, key: K, producer: () => V): V {
  return orInsertWithValueBTreeEntry(entryBTreeMap(map, key), producer);
}

/** Drops an entry: a vacant one holds the key it was made with. */
export function dropVacant<K, V>(self: BTreeEntry<K, V>, dropKey: (key: K) => void): undefined {
  if (self.kv === null) dropKey(self.entryKey);
  return undefined;
}

/** `Entry::Occupied`: whether the entry holds a pair, which a vacant one does not. */
export function isOccupiedBTreeEntry<K, V>(self: BTreeEntry<K, V>): boolean {
  return self.kv !== null;
}

/** The pair of an `OccupiedEntry`, which only a pattern that saw it occupied makes. */
function occupiedKv<K, V>(self: BTreeEntry<K, V>): Handle<K, V> {
  if (self.kv === null) panic("internal error: an occupied entry holds no pair");
  return self.kv;
}

export function occupiedGetBTreeEntry<K, V>(self: BTreeEntry<K, V>): V {
  return lent(self, occupiedKv(self)).v;
}

export function occupiedGetMutBTreeEntry<K, V>(self: BTreeEntry<K, V>): Ref<V> {
  return lent(self, occupiedKv(self));
}

/** Sets the value, and gives back the one it held, which is not dropped. */
export function occupiedInsertBTreeEntry<K, V>(self: BTreeEntry<K, V>, value: V): V {
  const kv = occupiedKv(self);
  const previous = valueAt(kv);
  kv.node.values[kv.index] = value;
  return previous;
}

/** Takes the pair out of the tree where the entry found it, and drops its key. */
export function occupiedRemoveBTreeEntry<K, V>(self: BTreeEntry<K, V>, dropKey?: (key: K) => void): V {
  const removed = removeAt(self.map, occupiedKv(self));
  dropKey?.(removed.key);
  return removed.value;
}

export function occupiedRemoveEntryBTreeEntry<K, V>(self: BTreeEntry<K, V>): [K, V] {
  const removed = removeAt(self.map, occupiedKv(self));
  return [removed.key, removed.value];
}

/** The key a vacant entry was made with, given back with the entry. */
export function vacantIntoKeyBTreeEntry<K, V>(self: BTreeEntry<K, V>): K {
  return self.entryKey;
}
