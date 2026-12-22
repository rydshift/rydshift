// The entries of a map whose hasher a program sees, in the buckets of Rust's table, so the map
// iterates in its order and compares keys in the order its probes meet them.

import {
  type RawTable,
  capacity,
  clearNoDrop,
  cloneTable,
  erase,
  find,
  forsake,
  findOrInsertIndex,
  findInsertIndex,
  fullIndices,
  insertAt,
  insertNoGrow,
  reserve,
  shrinkTo,
  tryReserve,
} from "../raw/table.ts";
import type { Count } from "../../../vec/capacity.ts";
import { EMPTY } from "../raw/group.ts";
import type { Bucket, Located, Pair, Rehash, Store } from "./store.ts";

export class ProbedStore<K, V> implements Store<K, V> {
  readonly hashed = true;

  constructor(readonly table: RawTable<Pair<K, V>>) {}

  len(): number {
    return this.table.items;
  }

  capacity(): number {
    return capacity(this.table);
  }

  find<Q>(hash: bigint, _key: Q, matches: (stored: K) => boolean): Located<K, V> | null {
    const index = find(this.table, hash, (pair) => matches(pair.key));
    return this.located(index);
  }

  findBorrowed(hash: bigint, matches: (stored: K) => boolean): Located<K, V> | null {
    const index = find(this.table, hash, (pair) => matches(pair.key));
    return this.located(index);
  }

  findOrPlace(hash: bigint, _key: K, matches: (stored: K) => boolean): Located<K, V> | number {
    const placed = findOrInsertIndex(this.table, hash, (pair) => matches(pair.key));
    return placed.found ? this.held(placed.index) : placed.index;
  }

  insertAt(hash: bigint, index: number, pair: Pair<K, V>): Located<K, V> {
    insertAt(this.table, hash, index, pair);
    return { pair, index };
  }

  insertNoGrow(hash: bigint, pair: Pair<K, V>): Located<K, V> {
    return { pair, index: insertNoGrow(this.table, hash, pair) };
  }

  insert(hash: bigint, pair: Pair<K, V>, rehash: Rehash<K, V>, drop?: (pair: Pair<K, V>) => void): Located<K, V> {
    let index = findInsertIndex(this.table, hash);
    if (this.table.growthLeft === 0 && this.table.ctrl[index] === EMPTY) {
      reserve(this.table, 1, rehash, drop);
      index = findInsertIndex(this.table, hash);
    }
    return this.insertAt(hash, index, pair);
  }

  remove(entry: Located<K, V>): undefined {
    erase(this.table, entry.index);
  }

  entries(): Located<K, V>[] {
    return fullIndices(this.table).map((index) => this.held(index));
  }

  bucket(entry: Located<K, V>): Bucket {
    return { slots: this.table.slots, index: entry.index };
  }

  tryReserve(additional: Count, rehash: Rehash<K, V>, drop?: (pair: Pair<K, V>) => void): boolean {
    return tryReserve(this.table, additional, rehash, drop);
  }

  shrinkTo(minimum: number, rehash: Rehash<K, V>): undefined {
    shrinkTo(this.table, minimum, rehash);
  }

  clearNoDrop(): undefined {
    clearNoDrop(this.table);
  }

  forsake(): undefined {
    forsake(this.table);
  }

  clone(copy: (pair: Pair<K, V>) => Pair<K, V>, drop?: (pair: Pair<K, V>) => void): Store<K, V> {
    return new ProbedStore(cloneTable(this.table, copy, drop));
  }

  /** The entry in bucket `index`, or null for -1. */
  private located(index: number): Located<K, V> | null {
    return index === -1 ? null : this.held(index);
  }

  /** The entry in bucket `index`, which is full. */
  private held(index: number): Located<K, V> {
    const pair = this.table.slots[index];
    if (pair === undefined) throw new Error("a full bucket of a hash map holds no entry");
    return { pair, index };
  }
}
