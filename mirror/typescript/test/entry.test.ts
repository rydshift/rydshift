import { describe, expect, it } from "vitest";
import type { Hash, Ord, PartialEq } from "../src/lang/traits.ts";
import { BTreeMap, HashMap } from "../src/index.ts";
import { insert as insertBTreeMap, iter as iterBTreeMap, newBTreeMap } from "../src/collections/btree-map/btree-map.ts";
import { insert as insertHashMap, iter as iterHashMap, newHashMap } from "../src/collections/hash-map/hash-map.ts";
import { WIDE } from "../src/collections/hash-map/raw/group.ts";
import { writeI32 as writeI32Hasher } from "../src/hash/hash.ts";

const NumberEq: PartialEq<number> = { eq: (left, right) => left === right };
const NumberHash: Hash<number> = {
  primitiveKey: true,
  hash: (value, state) => writeI32Hasher(state, value),
};
const NumberOrd: Ord<number> = {
  cmp: (left, right) => (left < right ? "Less" : left > right ? "Greater" : "Equal"),
};

describe("hash map entries by their variants", () => {
  it("reads, replaces and removes an occupied entry where it found it", () => {
    const map = newHashMap<number, string>(NumberHash, NumberEq, undefined, WIDE);
    insertHashMap(map, 1, "one");
    insertHashMap(map, 2, "two");
    const dropped: number[] = [];
    const occupied = HashMap.entry(map, 1, { key: (key) => dropped.push(key) });
    expect(HashMap.isOccupied(occupied)).toBe(true);
    expect(HashMap.occupiedGet(occupied)).toBe("one");
    HashMap.occupiedGetMut(occupied).v = "uno";
    expect(HashMap.occupiedInsert(occupied, "eins")).toBe("uno");
    // The key the entry was asked with is dropped as it is found occupied.
    expect(dropped).toEqual([1]);
    expect(HashMap.occupiedRemove(occupied, (key) => dropped.push(key))).toBe("eins");
    expect(dropped).toEqual([1, 1]);
    expect(Array.from(iterHashMap(map))).toEqual([[2, "two"]]);
    expect(HashMap.occupiedRemoveEntry(HashMap.entry(map, 2))).toEqual([2, "two"]);
    expect(Array.from(iterHashMap(map))).toEqual([]);
  });

  it("gives back the key of a vacant entry, or inserts with it", () => {
    const map = newHashMap<number, string>(NumberHash, NumberEq, undefined, WIDE);
    const vacant = HashMap.entry(map, 3);
    expect(HashMap.isOccupied(vacant)).toBe(false);
    expect(HashMap.vacantIntoKey(vacant)).toBe(3);
    const inserted = HashMap.insertEntry(HashMap.entry(map, 4), "four");
    expect(HashMap.isOccupied(inserted)).toBe(true);
    expect(HashMap.occupiedGet(inserted)).toBe("four");
  });
});

describe("ordered map entries by their variants", () => {
  it("reads, replaces and removes an occupied entry where it found it", () => {
    const map = newBTreeMap<number, string>(NumberOrd);
    for (const key of [5, 1, 3]) insertBTreeMap(map, key, `v${key}`);
    const occupied = BTreeMap.entry(map, 3);
    expect(BTreeMap.isOccupied(occupied)).toBe(true);
    expect(BTreeMap.occupiedGet(occupied)).toBe("v3");
    BTreeMap.occupiedGetMut(occupied).v = "three";
    expect(BTreeMap.occupiedInsert(occupied, "drei")).toBe("three");
    const dropped: number[] = [];
    expect(BTreeMap.occupiedRemove(occupied, (key) => dropped.push(key))).toBe("drei");
    expect(dropped).toEqual([3]);
    expect(BTreeMap.occupiedRemoveEntry(BTreeMap.entry(map, 1))).toEqual([1, "v1"]);
    expect(Array.from(iterBTreeMap(map))).toEqual([[5, "v5"]]);
    const vacant = BTreeMap.entry(map, 9);
    expect(BTreeMap.isOccupied(vacant)).toBe(false);
    expect(BTreeMap.vacantIntoKey(vacant)).toBe(9);
  });
});
