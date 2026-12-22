// Where a map keeps its entries. A map whose hasher no program sees keeps them in the order they
// were inserted (`inserted.ts`); any other keeps them where Rust's table would (`probed.ts`). Both
// hash and compare keys, and grow, exactly when Rust's map does.

import type { Count } from "../../../vec/capacity.ts";

/** An entry of a map. */
export type Pair<K, V> = { key: K; value: V; readonly hash: bigint };

/** An entry and the bucket it is in, which a store that has none ignores. */
export interface Located<K, V> {
  readonly pair: Pair<K, V>;
  readonly index: number;
}

/** The buckets of Rust's table, as an array of one slot each, and the one an entry is in. */
export interface Bucket {
  readonly slots: readonly unknown[];
  readonly index: number;
}

/** What hashes an entry's key again when the store moves it. */
export type Rehash<K, V> = (pair: Pair<K, V>) => bigint;

export interface Store<K, V> {
  /** Whether it reads keys' hashes; a store of keys JavaScript compares as Rust does reads none. */
  readonly hashed: boolean;
  len(): number;
  capacity(): number;
  /** The entry of `key` among those of `hash`: the stored key `matches` accepts, asked of each in turn. */
  find<Q>(hash: bigint, key: Q, matches: (stored: K) => boolean): Located<K, V> | null;
  /** The entry whose stored key a possibly different borrowed key accepts. */
  findBorrowed(hash: bigint, matches: (stored: K) => boolean): Located<K, V> | null;
  /**
   * The entry of `key`, or the bucket a new one goes in, in one search
   * (`find_or_find_insert_index`). The store has room for one more.
   */
  findOrPlace(hash: bigint, key: K, matches: (stored: K) => boolean): Located<K, V> | number;
  /** Stores a new entry in the bucket `findOrPlace` gave. */
  insertAt(hash: bigint, index: number, pair: Pair<K, V>): Located<K, V>;
  /** Stores a new entry the store has room for (`insert_no_grow`). */
  insertNoGrow(hash: bigint, pair: Pair<K, V>): Located<K, V>;
  /** Stores a new entry, making room only when its bucket would take room it lacks (`RawTable::insert`). */
  insert(hash: bigint, pair: Pair<K, V>, rehash: Rehash<K, V>, drop?: (pair: Pair<K, V>) => void): Located<K, V>;
  remove(entry: Located<K, V>): undefined;
  /** The entries in the order the map iterates. */
  entries(): Located<K, V>[];
  /** The bucket `entry` is in, where the program reads its place. */
  bucket(entry: Located<K, V>): Bucket;
  /**
   * Makes room for `additional` more entries, hashing each key again when entries move: whether
   * the room can be counted and laid out, the store left as it was where it cannot.
   */
  tryReserve(additional: Count, rehash: Rehash<K, V>, drop?: (pair: Pair<K, V>) => void): boolean;
  shrinkTo(minimum: number, rehash: Rehash<K, V>): undefined;
  /** Forgets every entry and keeps the room. */
  clearNoDrop(): undefined;
  /** Forgets every entry and becomes the table of no buckets. */
  forsake(): undefined;
  /** The same store, each entry made by `copy`, in the order the map iterates. */
  clone(copy: (pair: Pair<K, V>) => Pair<K, V>, drop?: (pair: Pair<K, V>) => void): Store<K, V>;
}
