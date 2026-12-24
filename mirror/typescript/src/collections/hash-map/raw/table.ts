// hashbrown's `RawTable`, byte for byte: its control bytes, the buckets they describe, how a
// hash probes them, where an item goes, when the table grows or rehashes in place, and the order
// it iterates in. A map whose hasher a program sees iterates in this order, as Rust's does.

import { unwinding } from "../../../lang/panic.ts";
import { type Count, exactCount } from "../../../vec/capacity.ts";
import { bucketsFor, checkedBuckets, hashCapacityOverflow, reservation } from "./capacity.ts";
import {
  DELETED,
  EMPTY,
  type Group,
  firstSpecial,
  hasEmpty,
  leadingNonEmpty,
  matchFull,
  matchTag,
  trailingNonEmpty,
} from "./group.ts";

export class RawTable<T> {
  constructor(
    readonly group: Group,
    /** The size of an item, which sets how many buckets a small table starts with. */
    readonly itemSize: number | undefined,
    /** One less than the number of buckets; 0 for the table of no buckets. */
    public bucketMask: number,
    /** A byte per bucket, then the first group's bytes again, so a group read past the end wraps. */
    public ctrl: Uint8Array,
    public slots: (T | undefined)[],
    public items = 0,
    public growthLeft = 0,
  ) {}
}

/** The bits of a hash that pick its first group: `h1`, the hash as a `usize`. */
function h1(hash: bigint): number {
  return Number(BigInt.asUintN(32, hash));
}

/** The tag a full bucket's control byte holds: the top seven bits of its hash. */
export function tagOf(hash: bigint): number {
  return Number((hash >> 57n) & 0x7fn);
}

/** The table of no buckets: one group of `EMPTY` bytes that no item is ever written to. */
export function emptyTable<T>(group: Group, itemSize: number | undefined): RawTable<T> {
  return new RawTable<T>(group, itemSize, 0, new Uint8Array(group.width).fill(EMPTY), []);
}

function bucketsOf(table: RawTable<unknown>): number {
  return table.bucketMask + 1;
}

function isEmptySingleton(table: RawTable<unknown>): boolean {
  return table.bucketMask === 0;
}

/** The items a table of `bucketMask` holds before it grows: all but one bucket in eight. */
export function bucketMaskToCapacity(bucketMask: number): number {
  return bucketMask < 8 ? bucketMask : ((bucketMask + 1) / 8) * 7;
}

/** A table of `buckets` buckets, all of them `EMPTY`. */
function tableOfBuckets<T>(group: Group, itemSize: number | undefined, buckets: number): RawTable<T> {
  const ctrl = new Uint8Array(buckets + group.width).fill(EMPTY);
  const slots = new Array<T | undefined>(buckets).fill(undefined);
  return new RawTable<T>(group, itemSize, buckets - 1, ctrl, slots, 0, bucketMaskToCapacity(buckets - 1));
}

/** A table for `capacity` items (`with_capacity`). */
export function withCapacity<T>(capacity: Count, group: Group, itemSize: number | undefined): RawTable<T> {
  if (exactCount(capacity) === 0n) return emptyTable(group, itemSize);
  return tableOfBuckets(group, itemSize, bucketsFor(capacity, group, itemSize));
}

export function capacity(table: RawTable<unknown>): number {
  return table.items + table.growthLeft;
}

/** Sets a control byte, and its copy past the end when it is among the first group's. */
function setCtrl(table: RawTable<unknown>, index: number, ctrl: number): undefined {
  const width = table.group.width;
  const mirrored = (((index - width) & table.bucketMask) >>> 0) + width;
  table.ctrl[index] = ctrl;
  table.ctrl[mirrored] = ctrl;
}

/**
 * The table whose buckets have the control bytes `tags`, each full one holding what `item` gives
 * in turn. Room is left for what its capacity lacks, as a bucket an item was taken out of and
 * left `DELETED` gives none back.
 */
export function tableOfTags<T>(group: Group, itemSize: number | undefined, tags: Uint8Array, item: () => T): RawTable<T> {
  if (tags.length === 0) return emptyTable(group, itemSize);
  const table = tableOfBuckets<T>(group, itemSize, tags.length);
  for (const [index, tag] of tags.entries()) {
    if (tag === EMPTY) continue;
    setCtrl(table, index, tag);
    table.growthLeft -= 1;
    if (tag === DELETED) continue;
    table.slots[index] = item();
    table.items += 1;
  }
  return table;
}

/** The bucket `offset` bytes into the group read at `position`. */
function bucketAt(table: RawTable<unknown>, position: number, offset: number): number {
  return ((position + offset) & table.bucketMask) >>> 0;
}

/** Where a hash reads its first group: `h1` within the table. */
function probeStart(table: RawTable<unknown>, hash: bigint): number {
  return (h1(hash) & table.bucketMask) >>> 0;
}

/**
 * The next position of a probe, a stride further than the last, the stride growing by a group
 * each time, which visits every group of a table once (`ProbeSeq::move_next`).
 */
function probeNext(table: RawTable<unknown>, position: number, stride: number): number {
  return ((position + stride) & table.bucketMask) >>> 0;
}

/** The bucket of the item `eq` accepts among those of `hash`'s tag, asking it in probe order, or -1. */
export function find<T>(table: RawTable<T>, hash: bigint, eq: (item: T) => boolean): number {
  const tag = tagOf(hash);
  let position = probeStart(table, hash);
  for (let stride = table.group.width; ; stride += table.group.width) {
    for (const offset of matchTag(table.group, table.ctrl, position, tag)) {
      const index = bucketAt(table, position, offset);
      const item = table.slots[index];
      if (item !== undefined && eq(item)) return index;
    }
    if (hasEmpty(table.group, table.ctrl, position)) return -1;
    position = probeNext(table, position, stride);
  }
}

/**
 * A bucket the first group's read lands on that holds an item, in a table smaller than a group,
 * gives way to the first free bucket of the table (`fix_insert_index`).
 */
function fixInsertIndex(table: RawTable<unknown>, index: number): number {
  if (((table.ctrl[index] ?? EMPTY) & 0x80) !== 0) return index;
  return firstSpecial(table.group, table.ctrl, 0);
}

/** The free bucket `hash` would be inserted in (`find_insert_index`). */
export function findInsertIndex(table: RawTable<unknown>, hash: bigint): number {
  let position = probeStart(table, hash);
  for (let stride = table.group.width; ; stride += table.group.width) {
    const offset = firstSpecial(table.group, table.ctrl, position);
    if (offset !== -1) return fixInsertIndex(table, bucketAt(table, position, offset));
    position = probeNext(table, position, stride);
  }
}

/**
 * The bucket of the item `eq` accepts, or the free bucket an item of `hash` goes in, found in one
 * probe (`find_or_find_insert_index_inner`): a match ends it, and so does a group with an `EMPTY`
 * byte once a free bucket is known.
 */
export function findOrInsertIndex<T>(
  table: RawTable<T>,
  hash: bigint,
  eq: (item: T) => boolean,
): { found: true; index: number } | { found: false; index: number } {
  const tag = tagOf(hash);
  let insertIndex = -1;
  let position = probeStart(table, hash);
  for (let stride = table.group.width; ; stride += table.group.width) {
    for (const offset of matchTag(table.group, table.ctrl, position, tag)) {
      const index = bucketAt(table, position, offset);
      const item = table.slots[index];
      if (item !== undefined && eq(item)) return { found: true, index };
    }
    if (insertIndex === -1) {
      const offset = firstSpecial(table.group, table.ctrl, position);
      if (offset !== -1) insertIndex = bucketAt(table, position, offset);
    }
    if (insertIndex !== -1 && hasEmpty(table.group, table.ctrl, position)) {
      return { found: false, index: fixInsertIndex(table, insertIndex) };
    }
    position = probeNext(table, position, stride);
  }
}

/** Writes an item of `hash` into the free bucket `index` (`insert_at_index`). */
export function insertAt<T>(table: RawTable<T>, hash: bigint, index: number, item: T): undefined {
  if (table.ctrl[index] === EMPTY) table.growthLeft -= 1;
  setCtrl(table, index, tagOf(hash));
  table.slots[index] = item;
  table.items += 1;
}

/** Inserts an item a reserve has made room for, wherever its hash finds a free bucket (`insert_no_grow`). */
export function insertNoGrow<T>(table: RawTable<T>, hash: bigint, item: T): number {
  const index = findInsertIndex(table, hash);
  insertAt(table, hash, index, item);
  return index;
}

/**
 * Frees bucket `index`. Its control byte is `EMPTY` unless a probe could have passed it without
 * meeting an `EMPTY` byte, which every byte of the group around it being full would allow; it is
 * `DELETED` then, and does not give room back.
 */
export function erase<T>(table: RawTable<T>, index: number): T | undefined {
  const width = table.group.width;
  const before = ((index - width) & table.bucketMask) >>> 0;
  const unbroken = trailingNonEmpty(table.group, table.ctrl, before) +
      leadingNonEmpty(table.group, table.ctrl, index) >= width;
  if (!unbroken) table.growthLeft += 1;
  setCtrl(table, index, unbroken ? DELETED : EMPTY);
  table.items -= 1;
  const item = table.slots[index];
  table.slots[index] = undefined;
  return item;
}

/** The buckets that hold items, in the order a table iterates: by index. */
export function fullIndices(table: RawTable<unknown>): number[] {
  const indices: number[] = [];
  if (table.items === 0) return indices;
  const buckets = bucketsOf(table);
  for (let position = 0; position < buckets; position += table.group.width) {
    for (const offset of matchFull(table.group, table.ctrl, position)) indices.push(position + offset);
  }
  return indices;
}

/** Every bucket `EMPTY`, and the room of an empty table (`clear_no_drop`). */
export function clearNoDrop<T>(table: RawTable<T>): undefined {
  if (!isEmptySingleton(table)) {
    table.ctrl.fill(EMPTY);
    table.slots.fill(undefined);
  }
  table.items = 0;
  table.growthLeft = bucketMaskToCapacity(table.bucketMask);
}

/** Takes the buckets of `source`, which replaces what the table held. */
function adopt<T>(table: RawTable<T>, source: RawTable<T>): undefined {
  table.bucketMask = source.bucketMask;
  table.ctrl = source.ctrl;
  table.slots = source.slots;
  table.items = source.items;
  table.growthLeft = source.growthLeft;
}

/** Becomes the table of no buckets, forgetting what it held. */
export function forsake<T>(table: RawTable<T>): undefined {
  adopt(table, emptyTable(table.group, table.itemSize));
}

/**
 * Moves every item into a table for `capacity`, hashing each in order of its bucket. A hash that
 * panics leaves the table as it was.
 */
function resize<T>(table: RawTable<T>, capacity: number, hasher: (item: T) => bigint): undefined {
  const next = withCapacity<T>(capacity, table.group, table.itemSize);
  for (const index of fullIndices(table)) {
    const item = table.slots[index];
    if (item === undefined) continue;
    const hash = hasher(item);
    const target = findInsertIndex(next, hash);
    setCtrl(next, target, tagOf(hash));
    next.slots[target] = item;
  }
  next.growthLeft -= table.items;
  next.items = table.items;
  adopt(table, next);
}

/** Whether buckets `first` and `second` are in the same group of `hash`'s probe. */
function inSameGroup(table: RawTable<unknown>, first: number, second: number, hash: bigint): boolean {
  const start = probeStart(table, hash);
  const groupOf = (index: number) => Math.floor((((index - start) & table.bucketMask) >>> 0) / table.group.width);
  return groupOf(first) === groupOf(second);
}

/** Every full byte `DELETED` and every other `EMPTY`, a group at a time, then the copy past the end. */
function prepareRehashInPlace(table: RawTable<unknown>): undefined {
  const buckets = bucketsOf(table);
  const width = table.group.width;
  for (let position = 0; position < buckets; position += width) {
    for (let offset = 0; offset < width; offset++) {
      const byte = table.ctrl[position + offset] ?? EMPTY;
      table.ctrl[position + offset] = (byte & 0x80) !== 0 ? EMPTY : DELETED;
    }
  }
  if (buckets < width) table.ctrl.copyWithin(width, 0, buckets);
  else table.ctrl.copyWithin(buckets, 0, width);
}

/**
 * Rehashes every item into the buckets it has, which frees those `DELETED` bytes held. Each item
 * moves to the first free bucket of its probe unless that is in the group it is in; one taken by
 * an item not yet rehashed swaps with it. A hash that panics frees every item not yet rehashed,
 * dropping each with `drop` when there is one.
 */
function rehashInPlace<T>(table: RawTable<T>, hasher: (item: T) => bigint, drop?: (item: T) => void): undefined {
  prepareRehashInPlace(table);
  const buckets = bucketsOf(table);
  try {
    for (let index = 0; index < buckets; index++) {
      if (table.ctrl[index] !== DELETED) continue;
      for (;;) {
        const item = table.slots[index];
        if (item === undefined) break;
        const hash = hasher(item);
        const target = findInsertIndex(table, hash);
        if (inSameGroup(table, index, target, hash)) {
          setCtrl(table, index, tagOf(hash));
          break;
        }
        const previous = table.ctrl[target];
        setCtrl(table, target, tagOf(hash));
        if (previous === EMPTY) {
          setCtrl(table, index, EMPTY);
          table.slots[target] = item;
          table.slots[index] = undefined;
          break;
        }
        table.slots[index] = table.slots[target];
        table.slots[target] = item;
      }
    }
  } catch (error) {
    unwinding(error, () => {
      for (let index = 0; index < buckets; index++) {
        if (table.ctrl[index] !== DELETED) continue;
        setCtrl(table, index, EMPTY);
        const item = table.slots[index];
        table.slots[index] = undefined;
        if (drop !== undefined && item !== undefined) drop(item);
        table.items -= 1;
      }
      table.growthLeft = bucketMaskToCapacity(table.bucketMask) - table.items;
    });
    throw error;
  }
  table.growthLeft = bucketMaskToCapacity(table.bucketMask) - table.items;
}

/**
 * Makes room for `additional` more items (`reserve`). Without it, a table at most half full of
 * its capacity rehashes in place, and any other moves to one of the next size; room that cannot
 * be counted or laid out panics as hashbrown's does.
 */
export function reserve<T>(
  table: RawTable<T>,
  additional: Count,
  hasher: (item: T) => bigint,
  drop?: (item: T) => void,
): undefined {
  if (!tryReserve(table, additional, hasher, drop)) hashCapacityOverflow();
}

/** `try_reserve`: as `reserve`, but whether the room fits, the table left as it was where it does not. */
export function tryReserve<T>(
  table: RawTable<T>,
  additional: Count,
  hasher: (item: T) => bigint,
  drop?: (item: T) => void,
): boolean {
  const reserved = reservation(
    table.items, table.growthLeft, bucketMaskToCapacity(table.bucketMask), additional, table.group, table.itemSize,
  );
  if (reserved.kind === "overflow") return false;
  if (reserved.kind === "inPlace") rehashInPlace(table, hasher, drop);
  else if (reserved.kind === "resize") resize(table, reserved.capacity, hasher);
  return true;
}

/** Shrinks the table as far as it holds `minimum` and its items (`shrink_to`). */
export function shrinkTo<T>(table: RawTable<T>, minimum: number, hasher: (item: T) => bigint): undefined {
  const wanted = Math.max(table.items, minimum);
  if (wanted === 0) {
    forsake(table);
    return;
  }
  // A size whose buckets cannot be counted leaves the table as it is, as one it already fits does.
  const buckets = checkedBuckets(exactCount(wanted), table.group, table.itemSize);
  if (buckets === undefined || buckets >= bucketsOf(table)) return;
  if (table.items === 0) adopt(table, withCapacity(wanted, table.group, table.itemSize));
  else resize(table, wanted, hasher);
}

/**
 * A table of the same buckets and control bytes, its items made by `copy` in order of their
 * buckets. A copy that panics drops those made before it, with `drop` when there is one.
 */
export function cloneTable<T, U>(table: RawTable<T>, copy: (item: T, index: number) => U, drop?: (item: U) => void): RawTable<U> {
  const slots = new Array<U | undefined>(table.slots.length).fill(undefined);
  const made: U[] = [];
  for (const index of fullIndices(table)) {
    const item = table.slots[index];
    if (item === undefined) continue;
    try {
      const copied = copy(item, index);
      slots[index] = copied;
      made.push(copied);
    } catch (error) {
      unwinding(error, () => {
        if (drop !== undefined) for (const copied of made) drop(copied);
      });
      throw error;
    }
  }
  return new RawTable(table.group, table.itemSize, table.bucketMask, table.ctrl.slice(), slots, table.items, table.growthLeft);
}
