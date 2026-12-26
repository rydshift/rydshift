// Queries through `Borrow`: the query's own hash and equality find a stored key borrowed as it.

import type { Hash, PartialEq } from "../../lang/traits.ts";
import type { Option } from "../../option/option.ts";
import { some, unwrapSome } from "../../option/option.ts";
import type { Ref } from "../../lang/ref.ts";
import { type BuildHasher, hashOne } from "../../hash/build.ts";
import { stdAt } from "../../lang/std-site.ts";
import { HASH_MAP_DISJOINT_DUPLICATE, HASH_MAP_EQUIVALENT_KEY } from "../../lang/std-locations.ts";
import { panicLiteral } from "../../lang/panic.ts";
import type { EntryDrops } from "../entry-drops.ts";
import { type HashMap, placeOf } from "./hash-map.ts";
import type { Located, Pair } from "./store/store.ts";

export type Borrow<Value, Borrowed> = { borrow(value: Value): Borrowed };

export function locatedBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Pair<K, V> | null {
  if (self.store.len() === 0) return null;
  const hash = self.store.hashed ? hashOne(building, self.state, key, hashing) : 0n;
  return self.store.find(hash, key, (stored) =>
    comparing.eq(key, borrowing.borrow(stored), stdAt(HASH_MAP_EQUIVALENT_KEY))
  )?.pair ?? null;
}

export function locateBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): { hash: bigint; found: Located<K, V> | null } {
  const hash = self.store.hashed ? hashOne(building, self.state, key, hashing) : 0n;
  const found = self.store.find(hash, key, (stored) =>
    comparing.eq(key, borrowing.borrow(stored), stdAt(HASH_MAP_EQUIVALENT_KEY))
  );
  return { hash, found };
}

export function storedKeyBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<K> {
  const pair = locatedBorrowed(self, key, borrowing, hashing, comparing, building);
  return pair === null ? null : some(pair.key);
}

export function getBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<V> {
  const pair = locatedBorrowed(self, key, borrowing, hashing, comparing, building);
  return pair === null ? null : some(pair.value);
}

export function getKeyValueBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<[K, V]> {
  const pair = locatedBorrowed(self, key, borrowing, hashing, comparing, building);
  return pair === null ? null : some([pair.key, pair.value]);
}

export function getMutBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<Ref<V>> {
  const pair = locatedBorrowed(self, key, borrowing, hashing, comparing, building);
  return pair === null ? null : some(placeOf(pair));
}

export function removeEntryBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<[K, V]> {
  const { found } = locateBorrowed(self, key, borrowing, hashing, comparing, building);
  if (found === null) return null;
  self.store.remove(found);
  return some([found.pair.key, found.pair.value]);
}

export function removeBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>, drops?: EntryDrops<K, V>,
): Option<V> {
  const removed = removeEntryBorrowed(self, key, borrowing, hashing, comparing, building);
  if (removed === null) return null;
  const [stored, value] = unwrapSome<[K, V]>(removed);
  drops?.key?.(stored);
  return some(value);
}

export function containsKeyBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, key: Q, borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): boolean {
  return locatedBorrowed(self, key, borrowing, hashing, comparing, building) !== null;
}

/**
 * The entry of each of `keys` (`RawTable::get_disjoint_mut`): every key is hashed, then each is
 * searched for, and no two may find one entry.
 */
export function disjointBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, keys: readonly Q[], borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): (Located<K, V> | null)[] {
  const sought = keys.map((key) => ({
    key,
    hash: self.store.hashed ? hashOne(building, self.state, key, hashing) : 0n,
  }));
  const found = sought.map(({ key, hash }) =>
    self.store.find(hash, key, (stored) =>
      comparing.eq(key, borrowing.borrow(stored), stdAt(HASH_MAP_EQUIVALENT_KEY))
    )
  );
  const pairs = found.map((located) => located?.pair ?? null);
  if (pairs.some((pair, index) => pair !== null && pairs.indexOf(pair) < index)) {
    panicLiteral("duplicate keys found", stdAt(HASH_MAP_DISJOINT_DUPLICATE));
  }
  return found;
}

/** `HashMap::get_disjoint_mut`: the place of each key's value. */
export function getDisjointMutBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, keys: readonly Q[], borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<Ref<V>>[] {
  return disjointBorrowed(self, keys, borrowing, hashing, comparing, building)
    .map((located) => located === null ? null : some(placeOf(located.pair)));
}

/** `HashMap::get_disjoint_mut` of values that are objects, each lent as itself. */
export function getDisjointBorrowed<K, V, S, Q>(
  self: HashMap<K, V, S>, keys: readonly Q[], borrowing: Borrow<K, Q>, hashing: Hash<Q>,
  comparing: PartialEq<Q>, building: BuildHasher<S>,
): Option<V>[] {
  return disjointBorrowed(self, keys, borrowing, hashing, comparing, building)
    .map((located) => located === null ? null : some(located.pair.value));
}
