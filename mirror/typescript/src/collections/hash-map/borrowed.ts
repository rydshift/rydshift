// Queries through `Borrow`: the query's own hash and equality find a stored key borrowed as it.

import type { Hash, PartialEq } from "../../lang/traits.ts";
import type { Option } from "../../option/option.ts";
import { some, unwrapSome } from "../../option/option.ts";
import type { Ref } from "../../lang/ref.ts";
import { type BuildHasher, hashOne } from "../../hash/build.ts";
import { stdAt } from "../../lang/std-site.ts";
import { HASH_MAP_EQUIVALENT_KEY } from "../../lang/std-locations.ts";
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
