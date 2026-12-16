import { describe, expect, it } from "vitest";
import { insert as insertBTreeMap, newBTreeMap } from "../src/collections/btree-map/btree-map.ts";
import { countsOf } from "../src/collections/btree-map/tree/shape.ts";
import { newBinaryHeap, push as pushBinaryHeap } from "../src/collections/binary-heap/binary-heap.ts";
import {
  capacity as capacityHashMap,
  type HashMap,
  insert as insertHashMap,
  newHashMap,
  remove as removeHashMap,
  withCapacityAndHasher,
} from "../src/collections/hash-map/hash-map.ts";
import { WIDE } from "../src/collections/hash-map/raw/group.ts";
import { capacityVecDeque, newVecDeque, pushBack as pushBackVecDeque, pushFront as pushFrontVecDeque } from "../src/collections/vec-deque/vec-deque.ts";
import { Cell, RefCell } from "../src/cell/cell.ts";
import { BuildHasherBuildHasherDefault, BuildHasherDefault } from "../src/hash/build.ts";
import { writeI32 as writeI32Hasher } from "../src/hash/hash.ts";
import { newDefaultHasher } from "../src/hash/sip.ts";
import { i32, u32 } from "../src/island/codec.ts";
import { binaryHeap, btreeMap, hashMap, vecDeque } from "../src/island/collections.ts";
import {
  bound,
  buildHasherDefault,
  cell,
  cow,
  duration,
  randomState,
  rangeInclusive,
  refCell,
} from "../src/island/messages.ts";
import { finish, Reader, type Wire, Writer, written } from "../src/island/wire.ts";
import { string } from "../src/island/text-wire.ts";
import type { Hash, Ord, PartialEq, PartialOrd } from "../src/lang/traits.ts";
import { numericInclusive, RangeInclusiveImpl } from "../src/ops/range.ts";
import { Duration } from "../src/time/duration.ts";
import { capacity } from "../src/vec/capacity.ts";
import { discriminant } from "../src/island/values.ts";
import { make as makeDiscriminant } from "../src/mem/discriminant/discriminant.ts";
import { I8, U128, Usize } from "../src/num/integer/index.ts";
import { dynObject } from "../src/island/registered.ts";
import type { ErrorVtable } from "../src/lang/dyn.ts";
import type { DynType } from "../src/lang/index.ts";
import { textError, textErrorLayout } from "../src/lang/text-error.ts";
import { holdsError } from "../src/lang/dyn.ts";

const NumberHash: Hash<number> = {
  primitiveKey: true,
  hash: (value, state) => writeI32Hasher(state, value),
};
const NumberEq: PartialEq<number> = { eq: (left, right) => left === right };
const NumberOrd: Ord<number> = {
  cmp: (left, right) => (left < right ? "Less" : left > right ? "Greater" : "Equal"),
};
const NumberPartialOrd: PartialOrd<number> = { partialCmp: (left, right) => NumberOrd.cmp(left, right) };
const LAYOUT = { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "i32", identity: "0" };
const ENTRY_LAYOUT = { size: 8, align: 4, copy: true, freeze: true, dropFree: true, name: "(i32, i32)", identity: "0" };

/** Records that fail the test if a copy asks them anything. */
const unaskedHash: Hash<number> = {
  primitiveKey: true,
  hash: () => {
    throw new Error("a copy hashed a key");
  },
};
const unaskedOrd: Ord<number> = {
  cmp: () => {
    throw new Error("a copy compared keys");
  },
};

/** `value` written by `sending` and read back by `receiving`, which must read every byte. */
function copied<T>(sending: Wire<T>, receiving: Wire<T>, value: T): T {
  const writer = new Writer();
  sending.encode(writer, value);
  const reader = new Reader(written(writer).slice());
  const read = receiving.decode(reader);
  finish(reader);
  return read;
}

function entries<K, V, S>(map: HashMap<K, V, S>): [K, V][] {
  return Array.from(map);
}

describe("the codecs of a worker's messages", () => {
  it("copies a map of the default hasher in its order, with its room, hashing nothing", () => {
    const map = newHashMap<number, number>(NumberHash, NumberEq, ENTRY_LAYOUT, WIDE);
    for (let key = 0; key < 40; key += 1) insertHashMap(map, key * 7, key);
    for (let key = 0; key < 40; key += 3) removeHashMap(map, key * 7);
    const sending = hashMap(i32, i32, randomState, NumberHash, NumberEq, undefined, WIDE);
    const receiving = hashMap(i32, i32, randomState, unaskedHash, NumberEq, undefined, WIDE);
    const copy = copied(sending, receiving, map);
    expect(entries(copy)).toStrictEqual(entries(map));
    expect(capacityHashMap(copy)).toBe(capacityHashMap(map));
    expect(copy.state).toStrictEqual(map.state);
  });

  it("copies a map whose hasher a program sees bucket for bucket, growing as the original does", () => {
    const build = BuildHasherBuildHasherDefault(newDefaultHasher);
    const map = withCapacityAndHasher<number, number, BuildHasherDefault>(3, new BuildHasherDefault(), NumberHash, NumberEq, build, ENTRY_LAYOUT, WIDE);
    for (let key = 0; key < 25; key += 1) insertHashMap(map, key * 31, key);
    removeHashMap(map, 31);
    const codec = hashMap(i32, i32, buildHasherDefault, NumberHash, NumberEq, build, WIDE);
    const copy = copied(codec, codec, map);
    expect(entries(copy)).toStrictEqual(entries(map));
    // The copy goes on as the original does.
    for (let key = 100; key < 140; key += 1) {
      insertHashMap(map, key, key);
      insertHashMap(copy, key, key);
    }
    expect(entries(copy)).toStrictEqual(entries(map));
    expect(capacityHashMap(copy)).toBe(capacityHashMap(map));
  });

  it("copies a tree node by node without comparing a key", () => {
    const tree = newBTreeMap<number, string>(NumberOrd);
    for (let key = 0; key < 150; key += 1) insertBTreeMap(tree, (key * 7) % 150, `${key}`);
    if (tree.root === null) throw new Error("the tree has nodes");
    const copy = copied(btreeMap(i32, string, NumberOrd), btreeMap(i32, string, unaskedOrd), tree);
    expect(Array.from(copy)).toStrictEqual(Array.from(tree));
    expect(copy.length).toBe(150);
    if (copy.root === null) throw new Error("the copy has nodes");
    expect(countsOf(copy.root)).toStrictEqual(countsOf(tree.root));
    expect(copy.root.height).toBe(tree.root.height);
    // A tree of no pairs is one of no nodes.
    const none = copied(btreeMap(i32, string, NumberOrd), btreeMap(i32, string, NumberOrd), newBTreeMap<number, string>(NumberOrd));
    expect(none.root).toBe(null);
  });

  it("copies a deque and a heap with their room and order", () => {
    const deque = newVecDeque<number>(LAYOUT);
    for (let value = 0; value < 5; value += 1) pushBackVecDeque(deque, value);
    pushFrontVecDeque(deque, -1);
    const dequeCopy = copied(vecDeque(i32), vecDeque(i32), deque);
    expect(Array.from(dequeCopy)).toStrictEqual(Array.from(deque));
    expect(capacityVecDeque(dequeCopy)).toBe(capacityVecDeque(deque));

    const heap = newBinaryHeap<number>(NumberPartialOrd, LAYOUT);
    for (const value of [4, 9, 1, 7, 3]) pushBinaryHeap(heap, value);
    const heapCopy = copied(binaryHeap(i32, NumberPartialOrd), binaryHeap(i32, NumberPartialOrd), heap);
    expect(heapCopy.values).toStrictEqual(heap.values);
    expect(capacity(heapCopy.values)).toBe(capacity(heap.values));
  });

  it("copies a cell's value and a RefCell's borrows as its bytes count them", () => {
    expect(copied(cell(u32), cell(u32), new Cell(7))).toStrictEqual(new Cell(7));
    const borrowed = new RefCell(3);
    borrowed.sharedBorrows = 2;
    const copy = copied(refCell(u32), refCell(u32), borrowed);
    expect(copy.value).toBe(3);
    expect(copy.sharedBorrows).toBe(2);
    expect(copy.mutableBorrowed).toBe(false);
  });

  it("copies durations, bounds, cows and exhausted ranges", () => {
    expect(copied(duration, duration, new Duration(5n, 120))).toStrictEqual(new Duration(5n, 120));
    expect(copied(bound(u32), bound(u32), { tag: "Excluded", 0: 4 })).toStrictEqual({ tag: "Excluded", 0: 4 });
    expect(copied(bound(u32), bound(u32), { tag: "Unbounded" })).toStrictEqual({ tag: "Unbounded" });
    const owned = copied(cow(string, string), cow(string, string), { tag: "Owned", 0: "kept" });
    expect(owned).toStrictEqual({ tag: "Owned", 0: "kept" });
    const make = (start: number, end: number) => numericInclusive(start, end);
    // Taken whole, `1..=3` is `4..=3`, not exhausted: a range is exhausted only where its step
    // passes the type's end, which a copy keeps.
    const range = numericInclusive(1, 3);
    const exhausted = range instanceof RangeInclusiveImpl ? range.exhaustedCopy() : range;
    const copy = copied(rangeInclusive(u32, make), rangeInclusive(u32, make), exhausted);
    expect(copy.exhausted).toBe(true);
    expect(Array.from(copy)).toStrictEqual([]);
    const fresh = copied(rangeInclusive(u32, make), rangeInclusive(u32, make), numericInclusive(1, 3));
    expect(Array.from(fresh)).toStrictEqual([1, 2, 3]);
  });

  it("copies a discriminant with the records of the integer it is", () => {
    for (const [value, integer] of [
      [-3, I8],
      [2n ** 100n, U128],
      [7, Usize],
    ] as const) {
      const sent = makeDiscriminant(value, integer.Debug, integer.Hash);
      const read = copied(discriminant, discriminant, sent);
      expect(read.value).toStrictEqual(value);
      expect(read.debug).toBe(integer.Debug);
      expect(read.hash).toBe(integer.Hash);
    }
  });
});

describe("a text error a worker's message copies", () => {
  const STRING_LAYOUT = { size: 24, align: 8, copy: false, freeze: true, dropFree: false, name: "alloc::string::String", identity: null };

  // The module that makes one registers its layout as it loads, on each side of the message.
  it("keeps the layout of the `String` it holds, as the registry restores it", () => {
    textErrorLayout(STRING_LAYOUT);
    const error = textError("broken", STRING_LAYOUT);
    const wire = dynObject<DynType<ErrorVtable>>();
    const copy = copied(wire, wire, error);
    expect(copy.data).toBe("broken");
    expect({ ...copy.layout, identity: null }).toStrictEqual(STRING_LAYOUT);
  });

  // The standard library's error of text is a type no program names, whatever it holds.
  it("is of no type a program names, not even the `String` it holds", () => {
    const string = { ...STRING_LAYOUT, identity: "000000000000000000000000000000ab" };
    const error = textError("broken", string);
    expect(holdsError(error.data, error.layout, "000000000000000000000000000000ab")).toBe(false);
  });
});
