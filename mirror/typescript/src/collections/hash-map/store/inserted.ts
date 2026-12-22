// The entries of a map whose hasher no program sees (`RandomState`'s), in the order they were
// inserted, which is one order that hasher gives. The store keeps the shape of Rust's table, how
// many buckets it has and how much room is left, so it grows, and hashes every key again, when
// Rust's does. An entry whose place the program reads takes a free bucket of the table then, and
// keeps it while the table lasts: one placement that hasher gives.

import { unwinding } from "../../../lang/panic.ts";
import type { Group } from "../raw/group.ts";
import { bucketMaskToCapacity } from "../raw/table.ts";
import { bucketsFor, checkedBuckets, hashCapacityOverflow, reservation } from "../raw/capacity.ts";
import { type Count, exactCount } from "../../../vec/capacity.ts";
import type { Bucket, Located, Pair, Rehash, Store } from "./store.ts";

export class InsertedStore<K, V> implements Store<K, V> {
  /** The entries of keys hashing cannot show and JavaScript compares as Rust does, by key. */
  readonly native: Map<unknown, Pair<K, V>> | null;
  readonly buckets = new Map<bigint, Pair<K, V>[]>();
  readonly pairs = new Set<Pair<K, V>>();
  /** The table's buckets, once the program reads the place of an entry, and the entry in each. */
  private laid: (Pair<K, V> | undefined)[] | null = null;
  private readonly bucketOf = new Map<Pair<K, V>, number>();

  constructor(
    readonly group: Group,
    readonly entrySize: number | undefined,
    primitiveKeys: boolean,
    /** One less than the number of buckets of Rust's table; 0 for the table of no buckets. */
    public bucketMask: number,
    public growthLeft: number,
  ) {
    this.native = primitiveKeys ? new Map<unknown, Pair<K, V>>() : null;
  }

  get hashed(): boolean {
    return this.native === null;
  }

  len(): number {
    return this.pairs.size;
  }

  capacity(): number {
    return this.pairs.size + this.growthLeft;
  }

  find<Q>(hash: bigint, key: Q, matches: (stored: K) => boolean): Located<K, V> | null {
    if (this.native !== null) {
      const pair = this.native.get(key);
      return pair === undefined ? null : { pair, index: -1 };
    }
    for (const pair of this.buckets.get(hash) ?? []) {
      if (matches(pair.key)) return { pair, index: -1 };
    }
    return null;
  }

  findBorrowed(hash: bigint, matches: (stored: K) => boolean): Located<K, V> | null {
    const candidates = this.native === null ? this.buckets.get(hash) ?? [] : this.pairs;
    for (const pair of candidates) {
      if (matches(pair.key)) return { pair, index: -1 };
    }
    return null;
  }

  findOrPlace(hash: bigint, key: K, matches: (stored: K) => boolean): Located<K, V> | number {
    return this.find(hash, key, matches) ?? -1;
  }

  insertAt(hash: bigint, _index: number, pair: Pair<K, V>): Located<K, V> {
    return this.insertNoGrow(hash, pair);
  }

  insertNoGrow(hash: bigint, pair: Pair<K, V>): Located<K, V> {
    if (this.native !== null) this.native.set(pair.key, pair);
    else {
      const bucket = this.buckets.get(hash);
      if (bucket === undefined) this.buckets.set(hash, [pair]);
      else bucket.push(pair);
    }
    this.pairs.add(pair);
    this.growthLeft -= 1;
    return { pair, index: -1 };
  }

  insert(hash: bigint, pair: Pair<K, V>, rehash: Rehash<K, V>): Located<K, V> {
    if (this.growthLeft === 0 && !this.tryReserve(1, rehash)) hashCapacityOverflow();
    return this.insertNoGrow(hash, pair);
  }

  remove(entry: Located<K, V>): undefined {
    const { pair } = entry;
    this.native?.delete(pair.key);
    const bucket = this.buckets.get(pair.hash);
    if (bucket !== undefined) {
      bucket.splice(bucket.indexOf(pair), 1);
      if (bucket.length === 0) this.buckets.delete(pair.hash);
    }
    this.pairs.delete(pair);
    this.growthLeft += 1;
    const index = this.bucketOf.get(pair);
    if (this.laid !== null && index !== undefined) this.laid[index] = undefined;
    this.bucketOf.delete(pair);
  }

  entries(): Located<K, V>[] {
    return Array.from(this.pairs, (pair) => ({ pair, index: -1 }));
  }

  bucket(entry: Located<K, V>): Bucket {
    this.laid ??= new Array<Pair<K, V> | undefined>(this.bucketMask + 1).fill(undefined);
    const known = this.bucketOf.get(entry.pair);
    if (known !== undefined) return { slots: this.laid, index: known };
    const index = this.laid.indexOf(undefined);
    if (index === -1) throw new Error("a hash map's table has no bucket free for an entry it holds");
    this.laid[index] = entry.pair;
    this.bucketOf.set(entry.pair, index);
    return { slots: this.laid, index };
  }

  /** The entries move to a table made again, and take their buckets as their places are read. */
  private relay(): undefined {
    this.laid = null;
    this.bucketOf.clear();
  }

  /**
   * Grows as Rust's table grows, hashing every key first: a hash that panics leaves it as it was.
   * Its removals leave no tombstones, so it never rehashes in place.
   */
  tryReserve(additional: Count, rehash: Rehash<K, V>): boolean {
    const reserved = reservation(
      this.pairs.size, this.growthLeft, bucketMaskToCapacity(this.bucketMask), additional, this.group, this.entrySize,
    );
    if (reserved.kind === "overflow") return false;
    if (reserved.kind === "resize") this.resize(reserved.capacity, rehash);
    return true;
  }

  shrinkTo(minimum: number, rehash: Rehash<K, V>): undefined {
    const wanted = Math.max(this.pairs.size, minimum);
    if (wanted === 0) {
      this.relay();
      this.bucketMask = 0;
      this.growthLeft = 0;
      return;
    }
    // A size whose buckets cannot be counted leaves the store as it is, as one it already fits does.
    const buckets = checkedBuckets(exactCount(wanted), this.group, this.entrySize);
    if (buckets === undefined || buckets >= this.bucketMask + 1) return;
    this.resize(wanted, rehash);
  }

  private resize(capacity: number, rehash: Rehash<K, V>): undefined {
    for (const pair of this.pairs) rehash(pair);
    const buckets = bucketsFor(capacity, this.group, this.entrySize);
    this.relay();
    this.bucketMask = buckets - 1;
    this.growthLeft = bucketMaskToCapacity(buckets - 1) - this.pairs.size;
  }

  clearNoDrop(): undefined {
    this.native?.clear();
    this.buckets.clear();
    this.pairs.clear();
    this.laid?.fill(undefined);
    this.bucketOf.clear();
    this.growthLeft = bucketMaskToCapacity(this.bucketMask);
  }

  forsake(): undefined {
    this.clearNoDrop();
    this.relay();
    this.bucketMask = 0;
    this.growthLeft = 0;
  }

  clone(copy: (pair: Pair<K, V>) => Pair<K, V>, drop?: (pair: Pair<K, V>) => void): Store<K, V> {
    const made = new InsertedStore<K, V>(
      this.group,
      this.entrySize,
      this.native !== null,
      this.bucketMask,
      this.growthLeft + this.pairs.size,
    );
    for (const pair of this.pairs) {
      try {
        made.insertNoGrow(pair.hash, copy(pair));
      } catch (error) {
        unwinding(error, () => {
          if (drop !== undefined) for (const copied of made.pairs) drop(copied);
        });
        throw error;
      }
    }
    return made;
  }
}
