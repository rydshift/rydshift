// A map's keys and values where the program reads the addresses of references to them: each lies
// in its entry, the entries in the buckets of Rust's table, the last bucket first, as hashbrown
// keeps them below its control bytes. A map whose hasher no program sees keeps no buckets, and
// its entries lie apart, each where it was first read.
import { layElements, PlaceAddress, elementPlace, reserved } from "../../lang/address.ts";
import { fieldRef, type Ref } from "../../lang/ref.ts";
import type { ArrayIter } from "../../iter/iter.ts";
import { of } from "../../iter/sources.ts";
import { type Option, some } from "../../option/option.ts";
import { placed } from "../../ptr/ptr.ts";
import type { Hash, PartialEq } from "../../lang/traits.ts";
import type { BuildHasher } from "../../hash/build.ts";
import { type Borrow, locateBorrowed } from "./borrowed.ts";
import type { HashMap } from "./hash-map.ts";
import { ProbedStore } from "./store/probed.ts";
import type { Located } from "./store/store.ts";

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

/** The place of the key, or the value, of the entry `located` of `map`. */
function entryPart<K, V, S, P extends "key" | "value">(map: HashMap<K, V, S>, located: Located<K, V>, part: P): Ref<Located<K, V>["pair"][P]> {
  const reference = fieldRef(located.pair, part);
  const layout = entryLayouts.get(map);
  if (layout === undefined) return reference;
  const offset = part === "key" ? layout.key : layout.value;
  const store = map.store;
  if (store instanceof ProbedStore) {
    const slots = store.table.slots;
    layElements(slots, layout.size, layout.align, undefined);
    const lying = elementPlace(slots, slots.length - 1 - located.index);
    return lying === undefined ? reference : placed(reference, lying.at(offset));
  }
  reserved(located.pair, layout.size);
  return placed(reference, new PlaceAddress(located.pair, offset));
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
