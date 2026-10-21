// `HashMap`: each operation hashes the key it is given once, as Rust's does, and compares it
// with the stored keys of the same hash; the table grows when Rust's grows, hashing every key
// again (`table.ts`). A map of keys whose hash nothing can see is a JavaScript `Map`.

import type { Default, Hash, PartialEq } from "../../lang/traits.ts";
import { Hasher, finish as finishHasher } from "../../hash/hash.ts";
import type { Option } from "../../option/index.ts";
import { some, unwrapSome } from "../../option/option.ts";
import type { Ref } from "../../lang/ref.ts";
import { ref } from "../../lang/ref.ts";
import { type ArrayIter, Iter } from "../../iter/iter.ts";
import { panic, unwinding, withCleanup } from "../../lang/panic.ts";
import { of } from "../../iter/sources.ts";
import { dropEach } from "../../vec/element.ts";
import type { SortLayout } from "../../slice/sort/layout.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { Table, cleared, erased, extendReserve, inserted, reserve, withCapacity as tableWithCapacity } from "./table.ts";
import { consume } from "../../iter/consume.ts";

export interface PrimitiveKeyRecord {
  readonly primitiveKey?: boolean;
}
declare module "../../lang/traits.ts" {
  interface Hash<T> extends PrimitiveKeyRecord {}
}

/** An entry of a map whose keys are hashed by records. */
export type Pair<K, V> = { key: K; value: V; readonly hash: bigint };

export class HashMap<K, V> implements Iterable<[K, V]> {
  /**
   * The entries of a map of primitive keys, which hashing cannot show and JavaScript compares
   * as Rust does, by their keys.
   */
  readonly native: Map<K, Pair<K, V>> | null;
  readonly buckets = new Map<bigint, Pair<K, V>[]>();
  /** The entries in the order they were inserted, which is one order a random hasher gives. */
  readonly pairs = new Set<Pair<K, V>>();

  constructor(
    public readonly keyHash: Hash<K>,
    public readonly keyEq: PartialEq<K>,
    public table: Table,
  ) {
    this.native = keyHash.primitiveKey === true ? new Map<K, Pair<K, V>>() : null;
  }

  [Symbol.iterator](): Iterator<[K, V]> {
    return Array.from(this.pairs, (pair): [K, V] => [pair.key, pair.value])[Symbol.iterator]();
  }
}

/** The size of an entry, when the code that made the map knows it. */
function entrySize(layout: SortLayout | undefined): number | undefined {
  return layout?.size;
}

export function newHashMap<K, V>(keyHash: Hash<K>, keyEq: PartialEq<K>, layout?: SortLayout): HashMap<K, V> {
  return new HashMap(keyHash, keyEq, new Table(0, 0, 0, entrySize(layout)));
}

export function withCapacity<K, V>(capacity: number, keyHash: Hash<K>, keyEq: PartialEq<K>, layout?: SortLayout): HashMap<K, V> {
  return new HashMap(keyHash, keyEq, tableWithCapacity(capacity, entrySize(layout)));
}

/** The hash of `key`: for a map of primitive keys, none, which nothing can see. */
export function hashOf<K, V>(self: HashMap<K, V>, key: K): bigint {
  if (self.native !== null) return 0n;
  const hasher = new Hasher();
  self.keyHash.hash(key, hasher);
  return finishHasher(hasher);
}

/** The entry of `key` among those of `hash`, comparing it with each in turn. */
function find<K, V>(self: HashMap<K, V>, hash: bigint, key: K): Pair<K, V> | null {
  if (self.native !== null) return self.native.get(key) ?? null;
  const bucket = self.buckets.get(hash);
  if (bucket === undefined) return null;
  for (const pair of bucket) if (self.keyEq.eq(key, pair.key)) return pair;
  return null;
}

/** Makes room for `additional` entries, hashing every key again when the table grows. */
export function reserveFor<K, V>(self: HashMap<K, V>, additional: number): undefined {
  reserve(self.table, additional, () => {
    for (const pair of self.pairs) hashOf(self, pair.key);
  });
}

function store<K, V>(self: HashMap<K, V>, hash: bigint, key: K, value: V): Pair<K, V> {
  const pair = { key, value, hash };
  const bucket = self.buckets.get(hash);
  if (self.native !== null) self.native.set(key, pair);
  else if (bucket === undefined) self.buckets.set(hash, [pair]);
  else bucket.push(pair);
  self.pairs.add(pair);
  inserted(self.table);
  return pair;
}

export function unstore<K, V>(self: HashMap<K, V>, pair: Pair<K, V>): undefined {
  self.native?.delete(pair.key);
  const bucket = self.buckets.get(pair.hash);
  if (bucket !== undefined) {
    bucket.splice(bucket.indexOf(pair), 1);
    if (bucket.length === 0) self.buckets.delete(pair.hash);
  }
  self.pairs.delete(pair);
  erased(self.table);
}

/** Runs `step`; a panic in it, a hash or a comparison, runs `unwound` as it unwinds. */
export function guarded<R>(step: () => R, unwound: () => void): R {
  try {
    return step();
  } catch (error) {
    unwinding(error, unwound);
    throw error;
  }
}

/**
 * Inserts the pair, or replaces the value of an equal key, which keeps its key and drops the
 * one given. The key is hashed, the table makes room, and then the key is compared; a panic in
 * any of them drops the value, then the key, the parameters of the frame it unwinds.
 */
export function insert<K, V>(self: HashMap<K, V>, key: K, value: V, drops?: EntryDrops<K, V>): Option<V> {
  const dropBoth = () => withCleanup(() => drops?.value?.(value), () => drops?.key?.(key));
  const pair = guarded(() => {
    const hash = hashOf(self, key);
    reserveFor(self, 1);
    return { hash, found: find(self, hash, key) };
  }, dropBoth);
  if (pair.found !== null) {
    const previous = pair.found.value;
    pair.found.value = value;
    drops?.key?.(key);
    return some(previous);
  }
  store(self, pair.hash, key, value);
  return null;
}

export function insertUndropped<K, V>(self: HashMap<K, V>, key: K, value: V): Option<V> {
  return insert(self, key, value);
}

export function insertPlace<K, V>(self: HashMap<K, V>, key: K, value: V): Ref<V> {
  insert(self, key, value);
  const place = getMut(self, key);
  if (place === null) throw new Error("an inserted hash map entry is missing");
  return unwrapSome<Ref<V>>(place);
}

/** The entry of `key`, hashed once, or null. */
export function located<K, V>(self: HashMap<K, V>, key: K): Pair<K, V> | null {
  return find(self, hashOf(self, key), key);
}

/** The hash of `key` and its entry, or null. */
export function locate<K, V>(self: HashMap<K, V>, key: K): { hash: bigint; pair: Pair<K, V> | null } {
  const hash = hashOf(self, key);
  return { hash, pair: find(self, hash, key) };
}

/** Inserts an entry the table has made room for (`insert_no_grow`). */
export function insertNoGrow<K, V>(self: HashMap<K, V>, hash: bigint, key: K, value: V): Pair<K, V> {
  return store(self, hash, key, value);
}

export function storedKeyHashMap<K, V>(self: HashMap<K, V>, key: K): Option<K> {
  const pair = located(self, key);
  return pair === null ? null : some(pair.key);
}

export function get<K, V>(self: HashMap<K, V>, key: K): Option<V> {
  const pair = located(self, key);
  return pair === null ? null : some(pair.value);
}

export function placeOf<K, V>(pair: Pair<K, V>): Ref<V> {
  return ref(() => pair.value, (value) => {
    pair.value = value;
  });
}

export function getMut<K, V>(self: HashMap<K, V>, key: K): Option<Ref<V>> {
  const pair = located(self, key);
  return pair === null ? null : some(placeOf(pair));
}

/** Removes the entry of `key`, dropping its key, and gives back its value. */
export function remove<K, V>(self: HashMap<K, V>, key: K, drops?: EntryDrops<K, V>): Option<V> {
  const removed = removeEntry(self, key);
  if (removed === null) return null;
  const [stored, value] = unwrapSome<[K, V]>(removed);
  drops?.key?.(stored);
  return some(value);
}

export function removeEntry<K, V>(self: HashMap<K, V>, key: K): Option<[K, V]> {
  const pair = located(self, key);
  if (pair === null) return null;
  unstore(self, pair);
  return some([pair.key, pair.value]);
}

export function indexHashMap<K, V>(self: HashMap<K, V>, key: K): V {
  const pair = located(self, key);
  if (pair === null) panic("no entry found for key");
  return pair.value;
}

export function containsKey<K, V>(self: HashMap<K, V>, key: K): boolean {
  return located(self, key) !== null;
}

export function len<K, V>(self: HashMap<K, V>): number {
  return self.pairs.size;
}

export function isEmpty<K, V>(self: HashMap<K, V>): boolean {
  return len(self) === 0;
}

/** Drops a pair as Rust drops a tuple: its value goes even when its key's destructor panics. */
export function dropPair<K, V>(drops: EntryDrops<K, V> | undefined): ((pair: [K, V]) => void) | undefined {
  if (drops === undefined) return undefined;
  return ([key, value]) => withCleanup(() => drops.key?.(key), () => drops.value?.(value));
}

/** Empties the map, which keeps its table, dropping each entry, the rest after one panics. */
export function clear<K, V>(self: HashMap<K, V>, drops?: EntryDrops<K, V>): undefined {
  const taken = Array.from(self);
  self.native?.clear();
  self.buckets.clear();
  self.pairs.clear();
  cleared(self.table);
  const dropped = dropPair(drops);
  if (dropped !== undefined) dropEach(taken, dropped);
}

function entries<K, V>(self: HashMap<K, V>): Pair<K, V>[] {
  return Array.from(self.pairs);
}

export function keys<K, V>(self: HashMap<K, V>): ArrayIter<K> {
  return of(Array.from(self, ([key]) => key));
}

export function values<K, V>(self: HashMap<K, V>): ArrayIter<V> {
  return of(Array.from(self, ([, value]) => value));
}

export function valuesMut<K, V>(self: HashMap<K, V>): ArrayIter<Ref<V>> {
  return of(entries(self).map(placeOf));
}

export function iter<K, V>(self: HashMap<K, V>): ArrayIter<[K, V]> {
  return of(Array.from(self));
}

export function iterMut<K, V>(self: HashMap<K, V>): ArrayIter<[K, Ref<V>]> {
  return of(entries(self).map((pair): [K, Ref<V>] => [pair.key, placeOf(pair)]));
}

export function valuesMutValue<K, V>(self: HashMap<K, V>): ArrayIter<V> {
  return values(self);
}

export function iterMutValue<K, V>(self: HashMap<K, V>): ArrayIter<[K, V]> {
  return iter(self);
}

export function drain<K, V>(self: HashMap<K, V>, dropEntry?: (entry: [K, V]) => void): ArrayIter<[K, V]> {
  const taken = Array.from(self);
  clear(self);
  return of(taken, dropEntry);
}

/**
 * Removes the entries `keep` says not to keep, dropping each as it goes; a panic of `keep` or of
 * a destructor stops it there.
 */
function retaining<K, V>(self: HashMap<K, V>, keep: (pair: Pair<K, V>) => boolean, drops?: EntryDrops<K, V>): undefined {
  const dropped = dropPair(drops);
  for (const pair of entries(self)) {
    if (keep(pair)) continue;
    unstore(self, pair);
    dropped?.([pair.key, pair.value]);
  }
}

export function retain<K, V>(self: HashMap<K, V>, predicate: (key: K, value: Ref<V>) => boolean, drops?: EntryDrops<K, V>): undefined {
  retaining(self, (pair) => predicate(pair.key, placeOf(pair)), drops);
}

export function retainValue<K, V>(self: HashMap<K, V>, predicate: (key: K, value: V) => boolean, drops?: EntryDrops<K, V>): undefined {
  retaining(self, (pair) => predicate(pair.key, pair.value), drops);
}

/** The lower bound of what `entries` holds, as its `size_hint` says. */
export function lowerBound<T>(entries: Iterable<T>): number {
  if (entries instanceof Iter) return entries.sizeHint()[0];
  if (Array.isArray(entries)) return entries.length;
  return 0;
}

/**
 * Reserves for what `items` holds, as `extend` does, then inserts the entry of each; an equal
 * key keeps its key and drops the value it held. A panic drops the pair being inserted, then
 * the rest of `items`.
 */
export function extendFrom<K, V, T>(
  self: HashMap<K, V>,
  items: Iterable<T>,
  entryOf: (item: T) => [K, V],
  drops?: EntryDrops<K, V>,
): undefined {
  return consume(
    items,
    (item) => {
      const [key, value] = entryOf(item);
      const previous = insert(self, key, value, drops);
      if (previous !== null) drops?.value?.(unwrapSome<V>(previous));
    },
    () => reserveFor(self, extendReserve(self.table, lowerBound(items))),
  );
}

export function extend<K, V>(self: HashMap<K, V>, entries: Iterable<[K, V]>, drops?: EntryDrops<K, V>): undefined {
  extendFrom(self, entries, (entry) => entry, drops);
}

export function from<K, V>(
  entries: Iterable<[K, V]>,
  keyHash: Hash<K>,
  keyEq: PartialEq<K>,
  layout: SortLayout | undefined,
  drops?: EntryDrops<K, V>,
): HashMap<K, V> {
  const map = newHashMap<K, V>(keyHash, keyEq, layout);
  extend(map, entries, drops);
  return map;
}

export function DefaultHashMap<K, V>(keyHash: Hash<K>, keyEq: PartialEq<K>, layout?: SortLayout): Default<HashMap<K, V>> {
  return { default: () => newHashMap(keyHash, keyEq, layout) };
}
