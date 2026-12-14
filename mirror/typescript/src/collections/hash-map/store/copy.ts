// A map's entries written as bytes and read back where they were, as a copy of Rust's table is:
// the size of an entry and how many buckets the table has as `u64`s, its length, and how it
// places its entries: in the order they were inserted, each after its hash where the store keeps
// one, or by the control byte of each bucket, then the entries of the full ones. The copy
// iterates in the same order and grows when the original would, and no key is hashed or compared
// to make it. An island's half of the codec (`wire/hashed.rs`) reads and writes the same.

import {
  type Reader,
  readBytes,
  readU32,
  readU64,
  readU8,
  type Writer,
  writeBytes,
  writeLength,
  writeU64,
  writeU8,
} from "../../../island/wire.ts";
import type { Group } from "../raw/group.ts";
import { bucketMaskToCapacity, tableOfTags } from "../raw/table.ts";
import { InsertedStore } from "./inserted.ts";
import { ProbedStore } from "./probed.ts";
import type { Pair, Store } from "./store.ts";

/** How an entry's key and value are written, and read back. */
export interface EntryCodec<K, V> {
  write(writer: Writer, key: K, value: V): undefined;
  read(reader: Reader): { key: K; value: V };
}

/** The entries come in the order they were inserted, with no hash. */
const INSERTED = 0;
/** The entries come in the order they were inserted, each after its hash. */
const HASHED = 1;
/** The entries are where their hashes put them. */
const PLACED = 2;

/** What stands for the size of an entry where the code that made the table was told none. */
const UNSIZED = 0xffff_ffff_ffff_ffffn;

/** What a table of entries of `size` whose last bucket is `bucketMask` starts with. */
function writeTable(writer: Writer, size: number | undefined, bucketMask: number, length: number): undefined {
  writeU64(writer, size === undefined ? UNSIZED : BigInt(size));
  writeU64(writer, bucketMask === 0 ? 0n : BigInt(bucketMask) + 1n);
  writeLength(writer, length);
}

/** Writes `store` as its table places its entries. */
export function writeStore<K, V>(writer: Writer, store: Store<K, V>, entry: EntryCodec<K, V>): undefined {
  if (store instanceof InsertedStore) {
    writeTable(writer, store.entrySize, store.bucketMask, store.pairs.size);
    writeU8(writer, store.hashed ? HASHED : INSERTED);
    for (const pair of store.pairs) {
      if (store.hashed) writeU64(writer, pair.hash);
      entry.write(writer, pair.key, pair.value);
    }
    return;
  }
  if (store instanceof ProbedStore) {
    const { table } = store;
    writeTable(writer, table.itemSize, table.bucketMask, table.items);
    writeU8(writer, PLACED);
    writeBytes(writer, table.ctrl.subarray(0, table.slots.length));
    for (const pair of table.slots) {
      if (pair !== undefined) entry.write(writer, pair.key, pair.value);
    }
    return;
  }
  throw new Error("a hash map keeps its entries in a store the runtime has no copy of");
}

/**
 * The store a table was written from, for a map whose table reads groups of `group`.
 * `primitiveKeys` says whether JavaScript compares its keys as Rust does.
 */
export function readStore<K, V>(
  reader: Reader,
  group: Group,
  entry: EntryCodec<K, V>,
  primitiveKeys: boolean,
): Store<K, V> {
  const written = readU64(reader);
  const size = written === UNSIZED ? undefined : Number(written);
  const buckets = Number(readU64(reader));
  const length = readU32(reader);
  const kind = readU8(reader);
  const readPair = (hash: bigint): Pair<K, V> => ({ ...entry.read(reader), hash });
  if (kind === INSERTED || kind === HASHED) {
    const mask = Math.max(buckets - 1, 0);
    const room = buckets === 0 ? 0 : bucketMaskToCapacity(mask);
    const store = new InsertedStore<K, V>(group, size, primitiveKeys || kind === INSERTED, mask, room);
    for (let index = 0; index < length; index += 1) {
      const hash = kind === HASHED ? readU64(reader) : 0n;
      store.insertNoGrow(hash, readPair(store.hashed ? hash : 0n));
    }
    return store;
  }
  if (kind === PLACED) {
    // A probed table reads no hash a pair keeps: it hashes the key again where it grows.
    return new ProbedStore(tableOfTags(group, size, readBytes(reader, buckets), () => readPair(0n)));
  }
  throw new Error(`the byte ${kind} names no store of a hash map`);
}
