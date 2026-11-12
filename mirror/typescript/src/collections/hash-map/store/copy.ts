// A map's entries written as bytes and read back where they were, as a copy of Rust's table is:
// each bucket, its control byte and its entry's hash, so the copy iterates in the same order and
// grows when the original would, and no key is hashed or compared to make it.

import {
  type Reader,
  readBytes,
  readU32,
  readU64,
  readU8,
  type Writer,
  writeBytes,
  writeLength,
  writeU32,
  writeU64,
  writeU8,
} from "../../../island/wire.ts";
import type { Group } from "../raw/group.ts";
import { RawTable } from "../raw/table.ts";
import { InsertedStore } from "./inserted.ts";
import { ProbedStore } from "./probed.ts";
import type { Pair, Store } from "./store.ts";

/** How an entry's key and value are written, and read back. */
export interface EntryCodec<K, V> {
  write(writer: Writer, key: K, value: V): undefined;
  read(reader: Reader): { key: K; value: V };
}

const INSERTED = 0;
const PROBED = 1;

/** The size of an entry a store grows by, which a store made without its layout lacks. */
function writeSize(writer: Writer, size: number | undefined): undefined {
  if (size === undefined) {
    writeU8(writer, 0);
    return;
  }
  writeU8(writer, 1);
  writeU64(writer, BigInt(size));
}

function readSize(reader: Reader): number | undefined {
  return readU8(reader) === 0 ? undefined : Number(readU64(reader));
}

function writePair<K, V>(writer: Writer, pair: Pair<K, V>, entry: EntryCodec<K, V>): undefined {
  entry.write(writer, pair.key, pair.value);
  writeU64(writer, pair.hash);
}

function readPair<K, V>(reader: Reader, entry: EntryCodec<K, V>): Pair<K, V> {
  const { key, value } = entry.read(reader);
  return { key, value, hash: readU64(reader) };
}

/** Writes `store`, a store of the map kept where `build` says, as its buckets are. */
export function writeStore<K, V>(writer: Writer, store: Store<K, V>, entry: EntryCodec<K, V>): undefined {
  if (store instanceof InsertedStore) {
    writeU8(writer, INSERTED);
    writeSize(writer, store.entrySize);
    writeU8(writer, store.native === null ? 0 : 1);
    writeU32(writer, store.bucketMask);
    writeU32(writer, store.growthLeft);
    writeLength(writer, store.pairs.size);
    for (const pair of store.pairs) writePair(writer, pair, entry);
    return;
  }
  if (store instanceof ProbedStore) {
    const { table } = store;
    writeU8(writer, PROBED);
    writeSize(writer, table.itemSize);
    writeU32(writer, table.bucketMask);
    writeU32(writer, table.growthLeft);
    writeLength(writer, table.ctrl.length);
    writeBytes(writer, table.ctrl);
    writeLength(writer, table.slots.length);
    writeLength(writer, table.items);
    table.slots.forEach((pair, index) => {
      if (pair === undefined) return;
      writeU32(writer, index);
      writePair(writer, pair, entry);
    });
    return;
  }
  throw new Error("a hash map keeps its entries in a store the runtime has no copy of");
}

/** The store `writeStore` wrote, for a map whose table reads groups of `group`. */
export function readStore<K, V>(reader: Reader, group: Group, entry: EntryCodec<K, V>): Store<K, V> {
  const kind = readU8(reader);
  if (kind === INSERTED) {
    const entrySize = readSize(reader);
    const primitiveKeys = readU8(reader) === 1;
    const bucketMask = readU32(reader);
    const growthLeft = readU32(reader);
    const count = readU32(reader);
    // Each entry takes the room it took in the original.
    const store = new InsertedStore<K, V>(group, entrySize, primitiveKeys, bucketMask, growthLeft + count);
    for (let index = 0; index < count; index += 1) {
      const pair = readPair(reader, entry);
      store.insertNoGrow(pair.hash, pair);
    }
    return store;
  }
  if (kind === PROBED) {
    const itemSize = readSize(reader);
    const bucketMask = readU32(reader);
    const growthLeft = readU32(reader);
    const ctrl = readBytes(reader, readU32(reader));
    const slots = new Array<Pair<K, V> | undefined>(readU32(reader)).fill(undefined);
    const items = readU32(reader);
    for (let read = 0; read < items; read += 1) {
      const index = readU32(reader);
      if (index >= slots.length) throw new Error(`a hash map's entry is in bucket ${index} of ${slots.length}`);
      slots[index] = readPair(reader, entry);
    }
    return new ProbedStore(new RawTable(group, itemSize, bucketMask, ctrl, slots, items, growthLeft));
  }
  throw new Error(`the byte ${kind} names no store of a hash map`);
}
