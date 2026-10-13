import type { Default, Ord } from "../../lang/traits.ts";
import type { Option } from "../../option/index.ts";
import { some, unwrapSome } from "../../option/option.ts";
import type { Ref } from "../../lang/ref.ts";
import { ref } from "../../lang/ref.ts";
import { Iter } from "../../iter/iter.ts";
import type { RangeBounds } from "../../ops/range.ts";
import { panic } from "../../lang/panic.ts";
import { filter, map } from "../../iter/adapters.ts";
import { of } from "../../iter/sources.ts";

type EntryDrops<K, V> = {
  readonly key?: (key: K) => void;
  readonly value?: (value: V) => void;
};

type Node<K, V> = { key: K; value: V };

export class BTreeEntry<K, V> {
  constructor(
    public readonly map: BTreeMap<K, V>,
    public readonly entryKey: K,
  ) {}
}

export function keyBTreeEntry<K, V>(self: BTreeEntry<K, V>): K {
  const stored = storedKey(self.map, self.entryKey);
  return stored === null ? self.entryKey : unwrapSome<K>(stored);
}

export function andModifyBTreeEntry<K, V>(self: BTreeEntry<K, V>, modifier: (value: Ref<V>) => void): BTreeEntry<K, V> {
  const place = getMut(self.map, self.entryKey);
  if (place !== null) modifier(unwrapSome<Ref<V>>(place));
  return self;
}

export function andModifyValueBTreeEntry<K, V>(self: BTreeEntry<K, V>, modifier: (value: V) => void): BTreeEntry<K, V> {
  const value = get(self.map, self.entryKey);
  if (value !== null) modifier(unwrapSome<V>(value));
  return self;
}

export function orInsertBTreeEntry<K, V>(self: BTreeEntry<K, V>, value: V): Ref<V> {
  const place = getMut(self.map, self.entryKey);
  return place === null
    ? insertPlace(self.map, self.entryKey, value)
    : unwrapSome(place);
}

export function orInsertWithBTreeEntry<K, V>(self: BTreeEntry<K, V>, producer: () => V): Ref<V> {
  const place = getMut(self.map, self.entryKey);
  return place === null
    ? insertPlace(self.map, self.entryKey, producer())
    : unwrapSome(place);
}

export function orInsertWithKeyBTreeEntry<K, V>(self: BTreeEntry<K, V>, producer: (key: K) => V): Ref<V> {
  const place = getMut(self.map, self.entryKey);
  return place === null
    ? insertPlace(self.map, self.entryKey, producer(self.entryKey))
    : unwrapSome(place);
}

export function orDefaultBTreeEntry<K, V>(self: BTreeEntry<K, V>, defaultRecord: Default<V>): Ref<V> {
  return orInsertWithBTreeEntry(self, defaultRecord.default);
}

export function orInsertValueBTreeEntry<K, V>(self: BTreeEntry<K, V>, value: V): V {
  return orInsertBTreeEntry(self, value).v;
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

export function insertEntryBTreeEntry<K, V>(self: BTreeEntry<K, V>, value: V): BTreeEntry<K, V> {
  insertUndropped(self.map, self.entryKey, value);
  return self;
}

export class BTreeMap<K, V> implements Iterable<[K, V]> {
  readonly entries: Node<K, V>[] = [];
  constructor(public readonly keyOrd: Ord<K>) {}
  [Symbol.iterator](): Iterator<[K, V]> {
    return this.entries.map((node): [K, V] => [node.key, node.value])
      [Symbol.iterator]();
  }
}

export function newBTreeMap<K, V>(keyOrd: Ord<K>): BTreeMap<K, V> {
  return new BTreeMap(keyOrd);
}

export function from<K, V>(entries: Iterable<[K, V]>, keyOrd: Ord<K>, drops?: EntryDrops<K, V>): BTreeMap<K, V> {
  const map = newBTreeMap<K, V>(keyOrd);
  // Rust sorts the entries by key and keeps the last of each run of equal keys.
  const sorted = Array.from(entries).sort((left, right) => {
    const ordering = keyOrd.cmp(left[0], right[0]);
    return ordering === "Less" ? -1 : ordering === "Greater" ? 1 : 0;
  });
  let pending: [K, V] | undefined;
  for (const entry of sorted) {
    if (pending !== undefined) {
      if (keyOrd.cmp(pending[0], entry[0]) === "Equal") {
        drops?.key?.(pending[0]);
        drops?.value?.(pending[1]);
      } else insertUndropped(map, pending[0], pending[1]);
    }
    pending = entry;
  }
  if (pending !== undefined) insertUndropped(map, pending[0], pending[1]);
  return map;
}

export function insert<K, V>(map: BTreeMap<K, V>, key: K, value: V, dropKey?: (key: K) => void): Option<V> {
  const existing = containsKey(map, key);
  const previous = insertUndropped(map, key, value);
  if (existing) dropKey?.(key);
  return previous;
}

export function getOrInsertWith<K, V>(map: BTreeMap<K, V>, key: K, producer: () => V): Ref<V> {
  return orInsertWithBTreeEntry(entryBTreeMap(map, key), producer);
}

export function getOrInsertWithValue<K, V>(map: BTreeMap<K, V>, key: K, producer: () => V): V {
  return orInsertWithValueBTreeEntry(entryBTreeMap(map, key), producer);
}

export function valuesMutValue<K, V>(map: BTreeMap<K, V>): Iter<V> {
  return valuesBTreeMap(map);
}

export function iterMutValue<K, V>(map: BTreeMap<K, V>): Iter<[K, V]> {
  return iter(map);
}

export function entryKeyBTreeMap<K, V>(entry: BTreeEntry<K, V>): K {
  return keyBTreeEntry(entry);
}

export function andModifyBTreeMap<K, V>(entry: BTreeEntry<K, V>, modifier: (value: Ref<V>) => void): BTreeEntry<K, V> {
  return andModifyBTreeEntry(entry, modifier);
}

export function andModifyValueBTreeMap<K, V>(entry: BTreeEntry<K, V>, modifier: (value: V) => void): BTreeEntry<K, V> {
  return andModifyValueBTreeEntry(entry, modifier);
}

export function orInsertBTreeMap<K, V>(entry: BTreeEntry<K, V>, value: V): Ref<V> {
  return orInsertBTreeEntry(entry, value);
}

export function orInsertValueBTreeMap<K, V>(entry: BTreeEntry<K, V>, value: V): V {
  return orInsertValueBTreeEntry(entry, value);
}

export function orInsertWithBTreeMap<K, V>(entry: BTreeEntry<K, V>, producer: () => V): Ref<V> {
  return orInsertWithBTreeEntry(entry, producer);
}

export function orInsertWithValueBTreeMap<K, V>(entry: BTreeEntry<K, V>, producer: () => V): V {
  return orInsertWithValueBTreeEntry(entry, producer);
}

export function orInsertWithKeyBTreeMap<K, V>(entry: BTreeEntry<K, V>, producer: (key: K) => V): Ref<V> {
  return orInsertWithKeyBTreeEntry(entry, producer);
}

export function orInsertWithKeyValueBTreeMap<K, V>(entry: BTreeEntry<K, V>, producer: (key: K) => V): V {
  return orInsertWithKeyValueBTreeEntry(entry, producer);
}

export function orDefaultBTreeMap<K, V>(entry: BTreeEntry<K, V>, defaultRecord: Default<V>): Ref<V> {
  return orDefaultBTreeEntry(entry, defaultRecord);
}

export function orDefaultValueBTreeMap<K, V>(entry: BTreeEntry<K, V>, defaultRecord: Default<V>): V {
  return orDefaultValueBTreeEntry(entry, defaultRecord);
}

export function insertEntryBTreeMap<K, V>(entry: BTreeEntry<K, V>, value: V): BTreeEntry<K, V> {
  return insertEntryBTreeEntry(entry, value);
}

export function search<K, V>(self: BTreeMap<K, V>, key: K): { found: boolean; index: number } {
  let low = 0;
  let high = self.entries.length;
  while (low < high) {
    const middle = low + Math.floor((high - low) / 2);
    const node = self.entries[middle];
    if (node === undefined) throw new Error("invalid BTreeMap storage");
    if (self.keyOrd.cmp(node.key, key) === "Less") low = middle + 1;
    else high = middle;
  }
  const node = self.entries[low];
  return {
    found: node !== undefined && self.keyOrd.cmp(node.key, key) === "Equal",
    index: low,
  };
}

export function storedKey<K, V>(self: BTreeMap<K, V>, key: K): Option<K> {
  const position = search(self, key);
  const node = self.entries[position.index];
  return position.found && node !== undefined ? some(node.key) : null;
}

export function insertUndropped<K, V>(self: BTreeMap<K, V>, key: K, value: V): Option<V> {
  const position = search(self, key);
  if (position.found) {
    const node = self.entries[position.index];
    if (node === undefined) throw new Error("invalid BTreeMap storage");
    const previous = node.value;
    node.value = value;
    return some(previous);
  }
  self.entries.splice(position.index, 0, { key, value });
  return null;
}

export function insertPlace<K, V>(self: BTreeMap<K, V>, key: K, value: V): Ref<V> {
  insertUndropped(self, key, value);
  const place = getMut(self, key);
  if (place === null) throw new Error("inserted BTreeMap entry is missing");
  return unwrapSome(place);
}

export function get<K, V>(self: BTreeMap<K, V>, key: K): Option<V> {
  const position = search(self, key);
  const node = self.entries[position.index];
  return position.found && node !== undefined ? some(node.value) : null;
}

export function getMut<K, V>(self: BTreeMap<K, V>, key: K): Option<Ref<V>> {
  const position = search(self, key);
  const node = self.entries[position.index];
  return position.found && node !== undefined
    ? some(ref(() => node.value, (value) => {
      node.value = value;
    }))
    : null;
}

export function remove<K, V>(self: BTreeMap<K, V>, key: K): Option<V> {
  const position = search(self, key);
  if (!position.found) return null;
  const node = self.entries.splice(position.index, 1)[0];
  return node === undefined ? null : some(node.value);
}

export function removeEntry<K, V>(self: BTreeMap<K, V>, key: K): Option<[K, V]> {
  const position = search(self, key);
  if (!position.found) return null;
  const node = self.entries.splice(position.index, 1)[0];
  return node === undefined ? null : some([node.key, node.value]);
}

export function indexBTreeMap<K, V>(self: BTreeMap<K, V>, key: K): V {
  const value = get(self, key);
  if (value === null) panic("no entry found for key");
  return unwrapSome<V>(value);
}

export function containsKey<K, V>(self: BTreeMap<K, V>, key: K): boolean {
  return search(self, key).found;
}

export function len<K, V>(self: BTreeMap<K, V>): number {
  return self.entries.length;
}

export function isEmpty<K, V>(self: BTreeMap<K, V>): boolean {
  return self.entries.length === 0;
}

export function clear<K, V>(self: BTreeMap<K, V>, drops?: EntryDrops<K, V>): undefined {
  if (drops !== undefined) {
    for (const node of self.entries) {
      drops.key?.(node.key);
      drops.value?.(node.value);
    }
  }
  self.entries.length = 0;
}

export function keys<K, V>(self: BTreeMap<K, V>): Iter<K> {
  return map(iter(self), (pair) => pair[0]);
}

export function valuesBTreeMap<K, V>(self: BTreeMap<K, V>): Iter<V> {
  return map(iter(self), (pair) => pair[1]);
}

export function valuesMut<K, V>(self: BTreeMap<K, V>): Iter<Ref<V>> {
  return of(self.entries.map((node) =>
    ref(() => node.value, (value) => {
      node.value = value;
    })
  ));
}

export function iter<K, V>(self: BTreeMap<K, V>): Iter<[K, V]> {
  return of(Array.from(self));
}

export function iterMut<K, V>(self: BTreeMap<K, V>): Iter<[K, Ref<V>]> {
  return of(
    self.entries.map((node): [K, Ref<V>] => [
      node.key,
      ref(() => node.value, (value) => {
        node.value = value;
      }),
    ]),
  );
}

export function drain<K, V>(self: BTreeMap<K, V>, dropEntry?: (entry: [K, V]) => void): Iter<[K, V]> {
  const values = Array.from(self);
  self.entries.length = 0;
  return of(values, dropEntry);
}

export function retain<K, V>(self: BTreeMap<K, V>, predicate: (key: K, value: Ref<V>) => boolean, drops?: EntryDrops<K, V>): undefined {
  let index = 0;
  while (index < self.entries.length) {
    const node = self.entries[index];
    if (node === undefined) throw new Error("invalid BTreeMap storage");
    if (
      predicate(
        node.key,
        ref(() => node.value, (value) => {
          node.value = value;
        }),
      )
    ) index += 1;
    else {
      const removed = self.entries.splice(index, 1)[0];
      if (removed !== undefined) {
        drops?.key?.(removed.key);
        drops?.value?.(removed.value);
      }
    }
  }
}

export function retainValue<K, V>(self: BTreeMap<K, V>, predicate: (key: K, value: V) => boolean, drops?: EntryDrops<K, V>): undefined {
  let index = 0;
  while (index < self.entries.length) {
    const node = self.entries[index];
    if (node === undefined) throw new Error("invalid BTreeMap storage");
    if (predicate(node.key, node.value)) index += 1;
    else {
      const removed = self.entries.splice(index, 1)[0];
      if (removed !== undefined) {
        drops?.key?.(removed.key);
        drops?.value?.(removed.value);
      }
    }
  }
}

export function extend<K, V>(self: BTreeMap<K, V>, entries: Iterable<[K, V]>, drops?: EntryDrops<K, V>): undefined {
  for (const [key, value] of entries) {
    const existing = containsKey(self, key);
    const previous = insertUndropped(self, key, value);
    if (existing) drops?.key?.(key);
    if (previous !== null) drops?.value?.(unwrapSome<V>(previous));
  }
}

export function entryBTreeMap<K, V>(self: BTreeMap<K, V>, key: K): BTreeEntry<K, V> {
  return new BTreeEntry(self, key);
}

export function range<K, V>(self: BTreeMap<K, V>, bounds: RangeBounds<K>, collectionName: "BTreeMap" | "BTreeSet" = "BTreeMap"): Iter<[K, V]> {
  if (
    bounds.start !== null && bounds.end !== null &&
    self.keyOrd.cmp(bounds.start, bounds.end) === "Greater"
  ) {
    panic(`range start is greater than range end in ${collectionName}`);
  }
  return filter(iter(self), ([key]) =>
    (bounds.start === null ||
      self.keyOrd.cmp(key, bounds.start) !== "Less") &&
    (bounds.end === null ||
      (bounds.inclusive
        ? self.keyOrd.cmp(key, bounds.end) !== "Greater"
        : self.keyOrd.cmp(key, bounds.end) === "Less"))
  );
}

export function firstKeyValue<K, V>(self: BTreeMap<K, V>): Option<[K, V]> {
  const node = self.entries[0];
  return node === undefined ? null : some([node.key, node.value]);
}

export function lastKeyValue<K, V>(self: BTreeMap<K, V>): Option<[K, V]> {
  const node = self.entries[self.entries.length - 1];
  return node === undefined ? null : some([node.key, node.value]);
}

export function popFirst<K, V>(self: BTreeMap<K, V>): Option<[K, V]> {
  const node = self.entries.shift();
  return node === undefined ? null : some([node.key, node.value]);
}

export function popLast<K, V>(self: BTreeMap<K, V>): Option<[K, V]> {
  const node = self.entries.pop();
  return node === undefined ? null : some([node.key, node.value]);
}

/** Moves every entry whose key is at or after `key` into a new map. */
export function splitOff<K, V>(self: BTreeMap<K, V>, key: K): BTreeMap<K, V> {
  const upper = new BTreeMap<K, V>(self.keyOrd);
  upper.entries.push(...self.entries.splice(search(self, key).index));
  return upper;
}

/** Moves every entry of `other` into this map; an entry of `other` replaces one with an equal key. */
export function append<K, V>(self: BTreeMap<K, V>, other: BTreeMap<K, V>, drops?: EntryDrops<K, V>): undefined {
  for (const node of other.entries.splice(0)) {
    const position = search(self, node.key);
    if (position.found) {
      const existing = self.entries[position.index];
      if (existing === undefined) throw new Error("invalid BTreeMap storage");
      const previous = existing.value;
      existing.value = node.value;
      drops?.value?.(previous);
      drops?.key?.(node.key);
    } else {
      self.entries.splice(position.index, 0, node);
    }
  }
  return undefined;
}
