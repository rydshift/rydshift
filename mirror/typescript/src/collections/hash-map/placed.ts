// A map's keys and values where the program reads the addresses of references to them: each lies
// in its entry, the entries in the buckets of Rust's table, the last bucket first, as hashbrown
// keeps them below its control bytes.
import type { Location } from "../../lang/location.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import { layElements, elementPlace } from "../../lang/address.ts";
import { fieldRef, type Ref } from "../../lang/ref.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import { of } from "../../iter/sources.ts";
import { type Option, some } from "../../option/option.ts";
import { type ElementPart, objectPart } from "../../ptr/parts.ts";
import { placed } from "../../ptr/ptr.ts";
import type { Hash, PartialEq } from "../../lang/traits.ts";
import { type BuildHasher, hashOne } from "../../hash/build.ts";
import { type Borrow, disjointBorrowed, locateBorrowed } from "./borrowed.ts";
import { HashMap } from "./hash-map.ts";
import type { Entry } from "./entry.ts";
import { cloneTable } from "./raw/table.ts";
import { InsertedStore } from "./store/inserted.ts";
import { ProbedStore } from "./store/probed.ts";
import type { Located, Pair, Store } from "./store/store.ts";

/** How each laid-out map's entries are laid out: their size and where the key and value lie in one. */
interface EntryLayout {
  readonly size: bigint;
  readonly align: bigint;
  readonly key: bigint;
  readonly value: bigint;
}

const entryLayouts = new WeakMap<object, EntryLayout>();

/**
 * `map`, whose entries are `size` bytes at `align`, a key `key` bytes into one and a value
 * `value`.
 */
export function laidOutEntries<M extends HashMap<unknown, unknown, unknown>>(
  map: M, size: bigint, align: bigint, key: bigint, value: bigint,
): M {
  entryLayouts.set(map, { size, align, key, value });
  return map;
}

/**
 * `entry`, of a map whose entries are laid out so, which lends its value where it lies in the
 * map's table; `object` says the value is an object, which lies there itself.
 */
export function laidOutEntry<K, V>(
  entry: Entry<K, V>, size: bigint, align: bigint, key: bigint, value: bigint, object: boolean,
): Entry<K, V> {
  entryLayouts.set(entry, { size, align, key, value });
  entry.placing = (located) => {
    const place = entryPart(entry, located, "value");
    if (object) objectPart(place);
    return place;
  };
  return entry;
}

/** What keeps a map's entries: the map, or an entry of it. */
interface Kept<K, V> {
  readonly store: Store<K, V>;
}

/** The place of the key, or the value, of the entry `located` of what `map` keeps. */
function entryPart<K, V, P extends "key" | "value">(map: Kept<K, V>, located: Located<K, V>, part: P): Ref<Located<K, V>["pair"][P]> {
  const reference = fieldRef(located.pair, part);
  const layout = entryLayouts.get(map);
  if (layout === undefined) return reference;
  const offset = part === "key" ? layout.key : layout.value;
  const { slots, index } = map.store.bucket(located);
  layElements(slots, layout.size, layout.align, undefined);
  const lying = elementPlace(slots, slots.length - 1 - index);
  return lying === undefined ? reference : placed(reference, lying.at(offset));
}

/** The entry `key` borrows as, or null: an empty map hashes nothing, as `get` does. */
function entryBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Located<K, V> | null {
  if (self.store.len() === 0) return null;
  return locateBorrowed(self, key, borrowing, hashing, comparing, building).found;
}

/** `get` and `get_mut`, giving the place of the value. */
export function getPlaced<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<Ref<V>> {
  const located = entryBorrowed(self, key, borrowing, hashing, comparing, building);
  return located === null ? null : some(entryPart(self, located, "value"));
}

/** `Index`, giving the place of the value, which there must be. */
export function indexPlaced<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>, at?: Location,
): Ref<V> {
  const located = entryBorrowed(self, key, borrowing, hashing, comparing, building);
  if (located === null) return panic("no entry found for key", LITERAL, "report", at);
  return entryPart(self, located, "value");
}

/** `get_key_value`, its key and value each given as `keyPart` and `valuePart` give its place. */
export function getKeyValuePlaced<K, V, S, Q, KP, VP>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>, keyPart: (place: Ref<K>) => KP, valuePart: (place: Ref<V>) => VP,
): Option<[KP, VP]> {
  const located = entryBorrowed(self, key, borrowing, hashing, comparing, building);
  return located === null ? null : some([keyPart(entryPart(self, located, "key")), valuePart(entryPart(self, located, "value"))]);
}

/** `iter` and `iter_mut`, each key and value given as `keyPart` and `valuePart` give its place. */
export function iterPlaced<K, V, S, KP, VP>(
  self: HashMap<K, V, S>, keyPart: (place: Ref<K>) => KP, valuePart: (place: Ref<V>) => VP,
): ArrayIter<[KP, VP]> {
  return of(self.store.entries().map((located): [KP, VP] => [
    keyPart(entryPart(self, located, "key")),
    valuePart(entryPart(self, located, "value")),
  ]));
}

/** `keys`, giving the place of each key. */
export function keysPlaced<K, V, S>(self: HashMap<K, V, S>): ArrayIter<Ref<K>> {
  return of(self.store.entries().map((located) => entryPart(self, located, "key")));
}

/** `values` and `values_mut`, giving the place of each value. */
export function valuesPlaced<K, V, S>(self: HashMap<K, V, S>): ArrayIter<Ref<V>> {
  return of(self.store.entries().map((located) => entryPart(self, located, "value")));
}

/** `get_disjoint_mut`, each value given as `valuePart` gives its place. */
export function getDisjointPlaced<K, V, S, Q, VP>(
  self: HashMap<K, V, S>, keys: readonly Q[], borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>, valuePart: (place: Ref<V>) => VP,
): Option<VP>[] {
  return disjointBorrowed(self, keys, borrowing, hashing, comparing, building)
    .map((located) => located === null ? null : some(valuePart(entryPart(self, located, "value"))));
}

/**
 * A map of the entries of `self`, in its order, which holds what `part` gives of each key's place,
 * and hashes and compares the keys as `self` does.
 */
export function keysGiven<K, V, S, P>(self: HashMap<K, V, S>, part: ElementPart<K, P>): HashMap<P, V, S> {
  const { keyHash, keyEq, state, build, store } = self;
  const hash: Hash<P> = { hash: (value, hasher) => keyHash.hash(part.read(value), hasher) };
  const equal: PartialEq<P> = {
    isEq: keyEq.isEq,
    eq: (left, right, at) => keyEq.eq(part.read(left), part.read(right), at),
  };
  // A store of keys JavaScript compares hashes none; their places it does not compare as Rust
  // does, so the map of those is by the keys' hashes.
  const given = (located: Located<K, V>): Pair<P, V> => ({
    key: part.give(entryPart(self, located, "key")),
    value: located.pair.value,
    hash: store.hashed ? located.pair.hash : hashOne(build, state, located.pair.key, keyHash),
  });
  if (store instanceof ProbedStore) {
    const table = cloneTable<Pair<K, V>, Pair<P, V>>(store.table, (pair, index) => given({ pair, index }));
    return new HashMap(hash, equal, state, build, new ProbedStore(table));
  }
  if (!(store instanceof InsertedStore)) throw new Error("a hash map keeps its entries in no store the runtime has");
  const made = new InsertedStore<P, V>(store.group, store.entrySize, false, store.bucketMask, store.capacity());
  for (const located of store.entries()) {
    const pair = given(located);
    made.insertNoGrow(pair.hash, pair);
  }
  return new HashMap(hash, equal, state, build, made);
}
