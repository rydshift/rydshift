import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter, writeStrFormatter } from "../src/fmt/fmt.ts";
import { unwrapSome } from "../src/option/option.ts";
import type { Debug, Hash, Ord, PartialEq, PartialOrd } from "../src/lang/traits.ts";
import { Reverse, OrdReverse } from "../src/cmp/cmp.ts";
import { cell } from "../src/lang/ref.ts";
import { Option, Cmp, Mem, Vec, Range, RangeInclusive } from "../src/index.ts";
import { collectBTreeMap, collectBTreeSet, collectHashMap, collectVec } from "../src/iter/collect.ts";
import { of as iterOf } from "../src/iter/sources.ts";
import { from as fromBinaryHeap, intoSortedVec as intoSortedVecBinaryHeap } from "../src/collections/binary-heap/binary-heap.ts";
import { append as appendBTreeMap } from "../src/collections/btree-map/append.ts";
import { clear as clearBTreeMap, extend as extendBTreeMap, insert as insertBTreeMap, insertUndropped as insertUndroppedBTreeMap, isEmpty as isEmptyBTreeMap, iter as iterBTreeMap, newBTreeMap, remove as removeBTreeMap, splitOff as splitOffBTreeMap } from "../src/collections/btree-map/btree-map.ts";
import { DebugBTreeMap } from "../src/collections/btree-map/records.ts";
import { range as rangeBTreeMap } from "../src/collections/btree-map/range.ts";
import { from as fromBTreeMap } from "../src/collections/btree-map/building.ts";
import { append as appendBTreeSet, extend as extendBTreeSet, from as fromBTreeSet, isEmpty as isEmptyBTreeSet, iter as iterBTreeSet, newBTreeSet, splitOff as splitOffBTreeSet } from "../src/collections/btree-set/btree-set.ts";
import { dropBorrowRef, dropBorrowRefMut } from "../src/cell/borrow-guards.ts";
import { borrowMut as borrowMutRefCell, borrowRefCell, newCell, newRefCell, replaceCell } from "../src/cell/cell.ts";
import { andModify as andModifyEntry, entryHashMap, orInsert as orInsertEntry, orInsertWith as orInsertWithEntry } from "../src/collections/hash-map/entry.ts";
import { DebugHashMap } from "../src/collections/hash-map/records.ts";
import { get as getHashMap, indexHashMap, insert as insertHashMap, len as lenHashMap, newHashMap, removeEntry as removeEntryHashMap } from "../src/collections/hash-map/hash-map.ts";
import { WIDE } from "../src/collections/hash-map/raw/group.ts";
import { BuildHasherRandomState, DefaultRandomState, type RandomState } from "../src/hash/random.ts";
import { extend as extendHashSet, newHashSet, union as unionHashSet } from "../src/collections/hash-set/hash-set.ts";
import { clone as cloneRc, newRc, ptrEq as ptrEqRc, strongCountRc } from "../src/rc/rc.ts";
import { from as fromVecDeque, pushBack as pushBackVecDeque, pushFront as pushFrontVecDeque } from "../src/collections/vec-deque/vec-deque.ts";
import { drain as drainVecDeque } from "../src/collections/vec-deque/drain.ts";
import { retain as retainVecDeque, rotateLeft as rotateLeftVecDeque, rotateRight as rotateRightVecDeque } from "../src/collections/vec-deque/moves.ts";
import { writeI32 as writeI32Hasher } from "../src/hash/hash.ts";
import { UNREAD_IDENTITY } from "./layouts.ts";

const NumberOrd: Ord<number> = {
  cmp: (left, right) =>
    left < right ? "Less" : left > right ? "Greater" : "Equal",
};
const NumberEq: PartialEq<number> = { eq: (left, right) => left === right };
const NUMBER_LAYOUT = { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "i32", identity: UNREAD_IDENTITY };
const NumberPartialOrd: PartialOrd<number> = {
  partialCmp: (left, right) => NumberOrd.cmp(left, right),
};
const NumberHash: Hash<number> = {
  primitiveKey: true,
  hash: (value, state) => writeI32Hasher(state, value),
};
const NumberDebug: Debug<number> = {
  fmt: (value, formatter) => writeStrFormatter(formatter, String(value)),
};
const StringDebug: Debug<string> = {
  fmt: (value, formatter) => writeStrFormatter(formatter, JSON.stringify(value)),
};

function debug<T>(value: T, record: Debug<T>, pretty = false): string {
  const formatter = pretty
    ? new Formatter({
      fill: " ",
      align: null,
      sign: null,
      alternate: true,
      zeroPad: false,
      width: null,
      precision: null,
      debugHex: null,
    })
    : new Formatter();
  record.fmt(value, formatter);
  return toStringFormatter(formatter);
}

describe("Vec and SliceMut", () => {
  it("checks indices and mutation ranges", () => {
    const values = [1, 2, 3];
    const slice = Vec.sliceMut(values, 1, 3);
    Vec.setIndex(slice, 0, 8);
    expect(values).toEqual([1, 8, 3]);
    expect(() => Vec.index(values, 5)).toThrow(
      "index out of bounds: the len is 3 but the index is 5",
    );
    expect(() => Vec.remove(values, 5)).toThrow(
      "removal index (is 5) should be < len (is 3)",
    );
    expect(() => Vec.insert(values, 5, 0)).toThrow(
      "insertion index (is 5) should be <= len (is 3)",
    );
    expect(() => Vec.swapRemove(values, 5)).toThrow(
      "swap_remove index (is 5) should be < len (is 3)",
    );
    expect(() => Vec.slice(values, 0, 5)).toThrow(
      "range end index 5 out of range for slice of length 3",
    );
    expect(() => Vec.slice(values, 2, 1)).toThrow(
      "slice index starts at 2 but ends at 1",
    );
  });

  it("sorts stably", () => {
    const values = [{ key: 1, tag: "a" }, { key: 0, tag: "b" }, {
      key: 1,
      tag: "c",
    }];
    Vec.sortBy(
      values,
      (left, right) => NumberOrd.cmp(left.key, right.key),
      { size: 16, align: 8, copy: false, freeze: true, dropFree: false, name: "alloc::string::String", identity: UNREAD_IDENTITY },
    );
    expect(values.map((value) => value.tag)).toEqual(["b", "a", "c"]);
  });

  it("formats compact and pretty", () => {
    expect(debug([1, 2], Vec.Debug(NumberDebug))).toBe("[1, 2]");
    expect(debug([1, 2], Vec.Debug(NumberDebug), true)).toBe(
      "[\n    1,\n    2,\n]",
    );
  });
});

describe("maps and sets", () => {
  it("drops displaced and cleared BTreeMap entries", () => {
    const dropped: string[] = [];
    const dropKey = (value: number) => dropped.push(`k${value}`);
    const dropValue = (value: string) => dropped.push(value);
    const map = newBTreeMap<number, string>(NumberOrd);
    insertBTreeMap(map, 1, "old");
    extendBTreeMap(map, [[1, "new"]], { key: dropKey, value: dropValue });
    clearBTreeMap(map, { key: dropKey, value: dropValue });
    expect(dropped).toEqual(["k1", "old", "k1", "new"]);
  });
  it("supports entry places and insertion order", () => {
    const map = newHashMap<number, number>(NumberHash, NumberEq, undefined, WIDE);
    orInsertEntry(entryHashMap(map, 2), 4).v += 1;
    orInsertWithEntry(entryHashMap(map, 1), () => 8);
    andModifyEntry(entryHashMap(map, 2), (place) => {
      place.v *= 2;
    });
    expect(Array.from(map)).toEqual([[2, 10], [1, 8]]);
    expect(debug(map, DebugHashMap(NumberDebug, NumberDebug))).toBe(
      "{2: 10, 1: 8}",
    );
    expect(unwrapSome(removeEntryHashMap(map, 1))).toEqual([1, 8]);
    expect(() => indexHashMap(map, 99)).toThrow("no entry found for key");
  });

  it("uses Hash and PartialEq for compound keys", () => {
    type Key = { id: number };
    const hash: Hash<Key> = {
      hash: (value, state) => writeI32Hasher(state, value.id),
    };
    const eq: PartialEq<Key> = { eq: (left, right) => left.id === right.id };
    const map = newHashMap<Key, string>(hash, eq, undefined, WIDE);
    insertHashMap(map, { id: 3 }, "first");
    expect(unwrapSome(insertHashMap(map, { id: 3 }, "second"))).toBe("first");
    expect(unwrapSome(getHashMap(map, { id: 3 }))).toBe("second");
    expect(lenHashMap(map)).toBe(1);
  });

  it("boxes nested option payloads stored in maps", () => {
    const hashMap = newHashMap<number, number | null>(NumberHash, NumberEq, undefined, WIDE);
    insertHashMap(hashMap, 1, null);
    const hashValue = getHashMap(hashMap, 1);
    expect(Option.isSome(hashValue)).toBe(true);
    expect(unwrapSome(hashValue)).toBeNull();
    const previous = insertHashMap(hashMap, 1, 3);
    expect(Option.isSome(previous)).toBe(true);
    expect(unwrapSome(previous)).toBeNull();

    const treeMap = newBTreeMap<number, number | null>(NumberOrd);
    insertUndroppedBTreeMap(treeMap, 1, null);
    const treeValue = removeBTreeMap(treeMap, 1);
    expect(Option.isSome(treeValue)).toBe(true);
    expect(unwrapSome(treeValue)).toBeNull();
  });

  it("implements sorted collections and set algebra", () => {
    const map = newBTreeMap<number, string>(NumberOrd);
    insertUndroppedBTreeMap(map, 3, "c");
    insertUndroppedBTreeMap(map, 1, "a");
    insertUndroppedBTreeMap(map, 2, "b");
    expect(Array.from(map)).toEqual([[1, "a"], [2, "b"], [3, "c"]]);
    expect(collectVec(rangeBTreeMap(map, RangeInclusive.new(2, 3), NumberPartialOrd, NumberEq)))
      .toEqual([[2, "b"], [3, "c"]]);
    expect(debug(map, DebugBTreeMap(NumberDebug, StringDebug))).toBe(
      '{1: "a", 2: "b", 3: "c"}',
    );
    const left = newHashSet(NumberHash, NumberEq, undefined, WIDE);
    extendHashSet(left, [1, 2]);
    const right = newHashSet(NumberHash, NumberEq, undefined, WIDE);
    extendHashSet(right, [2, 3]);
    expect(collectVec(unionHashSet(left, right))).toEqual([1, 2, 3]);
    const sorted = newBTreeSet(NumberOrd);
    extendBTreeSet(sorted, [3, 1, 2]);
    expect(Array.from(sorted)).toEqual([1, 2, 3]);
  });

  it("splits sorted collections at a key and appends them back", () => {
    const map = fromBTreeMap<number, string>(
      [[1, "a"], [3, "c"], [5, "e"]],
      NumberOrd,
      NumberEq,
      NUMBER_LAYOUT,
    );
    const upper = splitOffBTreeMap(map, 3);
    expect(Array.from(map)).toEqual([[1, "a"]]);
    expect(Array.from(upper)).toEqual([[3, "c"], [5, "e"]]);
    expect(Array.from(splitOffBTreeMap(map, 9))).toEqual([]);
    expect(Array.from(splitOffBTreeMap(upper, 0))).toEqual([[3, "c"], [5, "e"]]);
    expect(isEmptyBTreeMap(upper)).toBe(true);

    const other = fromBTreeMap<number, string>(
      [[0, "z"], [1, "replaced"], [4, "d"]],
      NumberOrd,
      NumberEq,
      NUMBER_LAYOUT,
    );
    appendBTreeMap(map, other);
    expect(Array.from(map)).toEqual([[0, "z"], [1, "replaced"], [4, "d"]]);
    expect(isEmptyBTreeMap(other)).toBe(true);

    const set = fromBTreeSet([1, 2, 3, 4], NumberOrd, NumberPartialOrd, NumberEq, NUMBER_LAYOUT);
    const tail = splitOffBTreeSet(set, 3);
    expect(Array.from(set)).toEqual([1, 2]);
    expect(Array.from(tail)).toEqual([3, 4]);
    appendBTreeSet(set, tail);
    expect(Array.from(set)).toEqual([1, 2, 3, 4]);
    expect(isEmptyBTreeSet(tail)).toBe(true);
  });
});

describe("other collections and ownership helpers", () => {
  it("maintains deque and heap order", () => {
    const deque = fromVecDeque([2]);
    pushFrontVecDeque(deque, 1);
    pushBackVecDeque(deque, 3);
    rotateLeftVecDeque(deque, 1);
    rotateRightVecDeque(deque, 1);
    expect(
      collectVec(drainVecDeque(deque, Range.new(0, 3))),
    ).toEqual([1, 2, 3]);
    const heap = fromBinaryHeap([2, 5, 1, 4], NumberPartialOrd);
    expect(intoSortedVecBinaryHeap(heap)).toEqual([1, 2, 4, 5]);
  });

  it("enforces RefCell borrow rules", () => {
    const value = newRefCell(1);
    const shared = borrowRefCell(value);
    expect(() => borrowMutRefCell(value)).toThrow("RefCell already borrowed");
    dropBorrowRef(shared);
    const mutable = borrowMutRefCell(value);
    expect(() => borrowRefCell(value)).toThrow(
      "RefCell already mutably borrowed",
    );
    mutable.v = 9;
    dropBorrowRefMut(mutable);
    expect(borrowRefCell(value).v).toBe(9);
  });

  it("supports Cell, Rc, Mem, and Reverse", () => {
    const value = newCell(2);
    expect(replaceCell(value, 3)).toBe(2);
    const shared = newRc({ id: 1 });
    const cloned = cloneRc(shared);
    expect(strongCountRc(shared)).toBe(2);
    expect(ptrEqRc(shared, cloned)).toBe(true);
    const left = cell(1);
    const right = cell(2);
    Mem.swap(left, right);
    expect([left.v, right.v]).toEqual([2, 1]);
    expect(Cmp.max(1, 1, NumberOrd, NumberPartialOrd)).toBe(1);
    expect(Cmp.min(1, 1, NumberOrd, NumberPartialOrd)).toBe(1);
    expect(Cmp.clamp(5, 1, 3, NumberOrd, NumberPartialOrd)).toBe(3);
    expect(() => Cmp.clamp(2, 3, 1, NumberOrd, NumberPartialOrd)).toThrow(
      "assertion failed: min <= max",
    );
    expect(new Reverse(7)[0]).toBe(7);
    expect(OrdReverse(NumberOrd).cmp(new Reverse(1), new Reverse(2))).toBe(
      "Greater",
    );
  });
});

describe("collections built from values", () => {
  type Tagged = { key: number; tag: string };
  const TaggedOrd: Ord<Tagged> = {
    cmp: (left, right) => NumberOrd.cmp(left.key, right.key),
  };
  const TaggedPartialOrd: PartialOrd<Tagged> = { partialCmp: TaggedOrd.cmp };
  const TaggedEq: PartialEq<Tagged> = { eq: (left, right) => left.key === right.key };
  const TAGGED_LAYOUT = { size: 24, align: 8, copy: false, freeze: true, dropFree: false, name: "(u64, alloc::string::String)", identity: UNREAD_IDENTITY };
  it("keeps the last of equal elements of an ordered set and drops the others in order", () => {
    const dropped: string[] = [];
    const set = fromBTreeSet(
      [
        { key: 2, tag: "b1" },
        { key: 1, tag: "a1" },
        { key: 2, tag: "b2" },
        { key: 1, tag: "a2" },
      ],
      TaggedOrd,
      TaggedPartialOrd,
      TaggedEq,
      TAGGED_LAYOUT,
      (value) => dropped.push(value.tag),
    );
    expect([...iterBTreeSet(set)].map((value) => value.tag)).toEqual(["a2", "b2"]);
    expect(dropped).toEqual(["a1", "b1"]);
  });
  it("keeps the last entry of equal keys of an ordered map", () => {
    const dropped: string[] = [];
    const map = fromBTreeMap<number, string>(
      [[2, "b1"], [1, "a1"], [2, "b2"]],
      NumberOrd,
      NumberEq,
      TAGGED_LAYOUT,
      { value: (value) => dropped.push(value) },
    );
    expect([...iterBTreeMap(map)]).toEqual([[1, "a1"], [2, "b2"]]);
    expect(dropped).toEqual(["b1"]);
  });
  it("collects an ordered map as it builds one from values, once every entry is gathered", () => {
    const events: string[] = [];
    const entries = iterOf<[Tagged, string]>(
      [[{ key: 2, tag: "k1" }, "b1"], [{ key: 1, tag: "k2" }, "a1"], [{ key: 2, tag: "k3" }, "b2"]],
    );
    const map = collectBTreeMap(entries, TaggedOrd, TaggedEq, TAGGED_LAYOUT, {
      key: (key) => events.push(`key ${key.tag}`),
      value: (value) => events.push(`value ${value}`),
    });
    expect([...iterBTreeMap(map)].map(([key, value]) => `${key.tag} ${value}`)).toEqual(["k2 a1", "k3 b2"]);
    expect(events).toEqual(["key k1", "value b1"]);
  });
  it("collects an ordered set keeping the last of equal values", () => {
    const dropped: string[] = [];
    const set = collectBTreeSet(
      iterOf([{ key: 1, tag: "a1" }, { key: 1, tag: "a2" }]),
      TaggedOrd,
      TaggedPartialOrd,
      TaggedEq,
      TAGGED_LAYOUT,
      (value) => dropped.push(value.tag),
    );
    expect([...iterBTreeSet(set)].map((value) => value.tag)).toEqual(["a2"]);
    expect(dropped).toEqual(["a1"]);
  });
  it("collects a hash map keeping the first key and the last value of equal keys", () => {
    const events: string[] = [];
    const map = collectHashMap<number, string, RandomState>(
      iterOf<[number, string]>([[1, "a1"], [1, "a2"]]),
      NumberHash,
      NumberEq,
      DefaultRandomState,
      BuildHasherRandomState,
      { size: 24, align: 8, copy: true, freeze: true, dropFree: true, name: "(u64, u64, u64)", identity: UNREAD_IDENTITY },
      WIDE,
      { key: (key) => events.push(`key ${key}`), value: (value) => events.push(`value ${value}`) },
    );
    expect(unwrapSome(getHashMap(map, 1))).toBe("a2");
    expect(events).toEqual(["key 1", "value a1"]);
  });
});

describe("a deque's retain, as Rust's", () => {
  it("swaps kept values forward and drops the rejected ones once every value is tested", () => {
    const events: string[] = [];
    const deque = fromVecDeque([0, 1, 2, 3]);
    retainVecDeque(deque, (value) => {
      events.push(`test ${value}`);
      return value % 2 === 0;
    }, (value) => events.push(`drop ${value}`));
    expect([...deque]).toEqual([0, 2]);
    expect(events).toEqual(["test 0", "test 1", "test 2", "test 3", "drop 1", "drop 3"]);
  });
  it("is left as the swaps left it when the predicate panics", () => {
    const deque = fromVecDeque([0, 1, 2, 3, 4]);
    expect(() => retainVecDeque(deque, (value) => {
      if (value === 3) throw new Error("panicked");
      return value % 2 === 0;
    })).toThrow("panicked");
    expect([...deque]).toEqual([0, 2, 1, 3, 4]);
  });
});
