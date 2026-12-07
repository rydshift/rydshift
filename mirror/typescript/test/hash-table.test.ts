import { describe, expect, it } from "vitest";
import { EMPTY, GENERIC, GENERIC_NARROW, NEON, WIDE, matchTag } from "../src/collections/hash-map/raw/group.ts";
import {
  capacity,
  erase,
  find,
  fullIndices,
  insertNoGrow,
  reserve,
  shrinkTo,
  withCapacity,
} from "../src/collections/hash-map/raw/table.ts";
import { InsertedStore } from "../src/collections/hash-map/store/inserted.ts";
import { bucketsFor } from "../src/collections/hash-map/raw/capacity.ts";

/** A hash whose `h1` is `at` and whose tag is `tag`. */
function hashOf(at: number, tag = 0): bigint {
  return (BigInt(tag) << 57n) | BigInt(at);
}

function controls(...bytes: number[]): Uint8Array {
  const ctrl = new Uint8Array(16).fill(EMPTY);
  ctrl.set(bytes);
  return ctrl;
}

describe("a group of control bytes, as hashbrown matches one", () => {
  it("matches a tag exactly with SSE2 and NEON", () => {
    const ctrl = controls(5, 4, 5, 0x80, 5);
    expect(matchTag(WIDE, ctrl, 0, 5)).toEqual([0, 2, 4]);
    expect(matchTag(NEON, ctrl, 0, 4)).toEqual([1]);
  });

  it("also matches, by word arithmetic, a byte above a match one lower bit from the tag", () => {
    // `5 ^ 4` is 1: the borrow of the match below it carries into it.
    expect(matchTag(GENERIC, controls(5, 4, 4, 6), 0, 5)).toEqual([0, 1, 2]);
    // The byte below a match is never matched by it, nor is a special byte.
    expect(matchTag(GENERIC, controls(4, 5, 0x80, 4), 0, 5)).toEqual([1]);
    expect(matchTag(GENERIC_NARROW, controls(1, 0, 0, 0, 1), 0, 1)).toEqual([0, 1, 2, 3]);
  });
});

describe("the room of a table, as hashbrown sizes one", () => {
  it("starts a small table of small items with a group's worth of buckets", () => {
    expect(bucketsFor(1, WIDE, 1)).toBe(16);
    expect(bucketsFor(1, WIDE, 2)).toBe(8);
    expect(bucketsFor(1, NEON, 1)).toBe(8);
    expect(bucketsFor(1, NEON, 2)).toBe(4);
    expect(bucketsFor(1, GENERIC_NARROW, 1)).toBe(4);
    expect(bucketsFor(15, WIDE, 8)).toBe(32);
    expect(capacity(withCapacity(15, WIDE, 8))).toBe(28);
  });
});

describe("a table's buckets, as hashbrown fills and frees them", () => {
  it("leaves a tombstone where a probe could pass without meeting an empty bucket", () => {
    const table = withCapacity<number>(28, WIDE, 8);
    for (let at = 0; at < 28; at++) insertNoGrow(table, hashOf(at), at);
    expect(table.growthLeft).toBe(0);
    erase(table, find(table, hashOf(2), (item) => item === 2));
    expect(table.ctrl[2]).toBe(0x80);
    expect(table.growthLeft).toBe(0);
    // The last of the run sits beside the empty buckets that end it.
    const small = withCapacity<number>(3, WIDE, 8);
    insertNoGrow(small, hashOf(1), 1);
    erase(small, find(small, hashOf(1), (item) => item === 1));
    expect(small.ctrl[1]).toBe(EMPTY);
    expect(small.growthLeft).toBe(3);
  });

  it("rehashes in place when tombstones take its room and it is at most half full", () => {
    const table = withCapacity<number>(28, WIDE, 8);
    for (let at = 0; at < 28; at++) insertNoGrow(table, hashOf(at), at);
    for (const at of [2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 25, 27]) {
      erase(table, find(table, hashOf(at), (item) => item === at));
    }
    expect([table.items, table.growthLeft]).toEqual([13, 0]);
    const hashed: number[] = [];
    reserve(table, 1, (item) => {
      hashed.push(item);
      return hashOf(item);
    });
    expect(table.bucketMask).toBe(31);
    expect(table.growthLeft).toBe(15);
    expect(hashed).toEqual([0, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23]);
    expect(fullIndices(table)).toEqual([0, 1, 3, 5, 7, 9, 11, 13, 15, 17, 19, 21, 23]);
  });

  it("drops what is not yet rehashed when a hash panics in place", () => {
    const table = withCapacity<number>(28, WIDE, 8);
    for (let at = 0; at < 28; at++) insertNoGrow(table, hashOf(at), at);
    for (const at of [2, 4, 6, 8, 10, 12, 14, 16, 18, 20, 22, 24, 26, 25, 27]) {
      erase(table, find(table, hashOf(at), (item) => item === at));
    }
    const dropped: number[] = [];
    expect(() =>
      reserve(table, 1, (item) => {
        if (item === 5) throw new Error("hash panics");
        return hashOf(item);
      }, (item) => dropped.push(item))
    ).toThrow("hash panics");
    expect(dropped).toEqual([5, 7, 9, 11, 13, 15, 17, 19, 21, 23]);
    expect(fullIndices(table)).toEqual([0, 1, 3]);
    expect([table.items, table.growthLeft]).toEqual([3, 25]);
  });
});

describe("shrinking a table, as hashbrown's shrink_to does", () => {
  it("leaves a table alone when the room asked for cannot be counted", () => {
    const table = withCapacity<number>(28, WIDE, 8);
    insertNoGrow(table, hashOf(1), 1);
    shrinkTo(table, 2 ** 64, () => 0n);
    expect(capacity(table)).toBe(28);
    const store = new InsertedStore<number, number>(WIDE, 8, true, 31, 28);
    store.shrinkTo(2 ** 64, () => 0n);
    expect(store.capacity()).toBe(28);
  });
});
