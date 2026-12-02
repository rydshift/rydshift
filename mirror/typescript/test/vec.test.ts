import { describe, expect, it } from "vitest";
import type { Clone, Ord, PartialEq } from "../src/lang/traits.ts";
import { unwrapSome } from "../src/option/option.ts";
import { Vec } from "../src/index.ts";
import { collectVec } from "../src/iter/collect.ts";
import { UNREAD_IDENTITY } from "./layouts.ts";
import { panic } from "../src/lang/panic.ts";

const NumberEq: PartialEq<number> = {
  eq: (left, right) => left === right,
};
const NumberOrd: Ord<number> = {
  cmp: (left, right) =>
    left < right ? "Less" : left > right ? "Greater" : "Equal",
};

describe("Vec collected from its own iterator", () => {
  const layout = { size: 8, align: 4, copy: false, freeze: true, dropFree: true, name: "(i32, i32)", identity: UNREAD_IDENTITY };

  it("keeps the buffer where what is left is at least half its capacity, halved as an integer", () => {
    const values: number[] = Vec.withCapacity(5, layout);
    Vec.extend(values, [1, 2, 3]);
    const iterator = Vec.intoIter(values);
    iterator.next();
    const gathered = collectVec(iterator, undefined, layout);
    expect(gathered).toEqual([2, 3]);
    expect(Vec.capacity(gathered)).toBe(5);
  });

  it("makes a new buffer where less than half is left", () => {
    const values: number[] = Vec.withCapacity(5, layout);
    Vec.extend(values, [1, 2, 3]);
    const iterator = Vec.intoIter(values);
    iterator.next();
    iterator.next();
    const gathered = collectVec(iterator, undefined, layout);
    expect(gathered).toEqual([3]);
    expect(Vec.capacity(gathered)).toBe(4);
  });
});

describe("Vec mutations", () => {
  it("joins and concatenates parts through Borrow", () => {
    const borrowing = { borrow: (value: { values: number[] }) => value.values };
    const parts = [{ values: [1, 2] }, { values: [3] }];
    expect(Vec.joinBorrowed(parts, 0, borrowing)).toEqual([1, 2, 0, 3]);
    expect(Vec.concatBorrowed(parts, borrowing)).toEqual([1, 2, 3]);
  });

  it("drops removed values in Rust order", () => {
    const dropped: string[] = [];
    const dropValue = (value: string) => dropped.push(value);
    const values = ["keep", "truncate-a", "truncate-b"];
    Vec.truncate(values, 1, dropValue);
    Vec.retain(values, () => false, dropValue);
    expect(dropped).toEqual(["truncate-a", "truncate-b", "keep"]);

    const drained = Vec.drain(["a", "b", "c"], {}, dropValue);
    expect(drained.next()).toBe("a");
    drained.drop();
    expect(dropped).toEqual(["truncate-a", "truncate-b", "keep", "b", "c"]);
  });
  it("uses Rust's bounds messages", () => {
    const values = [1, 2, 3];
    expect(() => Vec.checkIndex(values, 5)).toThrow(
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
    expect(() => Vec.splitOff(values, 5)).toThrow(
      "`at` split index (is 5) should be <= len (is 3)",
    );
    const invalidValues = [10, 20, 30];
    const slice = Vec.sliceMut(invalidValues, 1, 3);
    for (const entry of [
      { subject: invalidValues, length: 3 },
      { subject: slice, length: 2 },
    ]) {
      for (const invalid of [-1, entry.length, 0.5, NaN]) {
        const message =
          `index out of bounds: the len is ${entry.length} but the index is ${invalid}`;
        expect(() => Vec.index(entry.subject, invalid)).toThrow(message);
        expect(() => Vec.setIndex(entry.subject, invalid, 0)).toThrow(message);
      }
    }
  });

  it("keeps mutable subslices attached to their backing array", () => {
    const values = [1, 2, 3, 4];
    const outer = Vec.sliceMut(values, 1, 4);
    const inner = Vec.sliceMut(outer, 1, 3);
    Vec.setIndex(inner, 0, 9);
    expect(values).toEqual([1, 2, 9, 4]);
    Vec.reverse(outer);
    expect(values).toEqual([1, 4, 9, 2]);
  });

  it("keeps exact mutable chunks attached and omits the short tail", () => {
    const values = [1, 2, 3, 4, 5];
    const chunks = Vec.chunksExactMut(values, 2);
    expect(chunks.len()).toBe(2);
    Vec.setIndex(unwrapSome(chunks.nextBack()), 0, 9);
    Vec.setIndex(unwrapSome(chunks.next()), 1, 8);
    expect(chunks.next()).toBe(null);
    expect(values).toEqual([1, 8, 9, 4, 5]);
    expect(() => Vec.chunksExactMut(values, 0)).toThrow("chunk size must be non-zero");
  });

  it("returns mutable places for value-like elements", () => {
    const values = [2, 4];
    unwrapSome(Vec.getMut(values, 1)).v = 7;
    for (const place of Vec.iterMut(values)) place.v *= 2;
    expect(values).toEqual([4, 14]);
  });

  it("passes object elements directly to mutable callbacks", () => {
    const values = [{ value: 1 }, { value: 1 }, { value: 2 }];
    Vec.retainMutObjects(values, (value) => {
      value.value += 1;
      return value.value !== 2;
    });
    expect(values).toEqual([{ value: 3 }]);
  });
});

describe("Vec cloning operations", () => {
  it("clones every repeated element except the moved final value", () => {
    let clones = 0;
    const record: Clone<{ value: number }> = {
      clone: (value) => {
        clones += 1;
        return { value: value.value };
      },
    };
    const original = { value: 3 };
    const values = Vec.fromElem(original, 4, record);
    expect(clones).toBe(3);
    expect(values).toEqual([
      { value: 3 },
      { value: 3 },
      { value: 3 },
      original,
    ]);

    clones = 0;
    const resized: { value: number }[] = [];
    Vec.resize(resized, 3, original, record);
    expect(clones).toBe(2);
    expect(resized.at(-1)).toBe(original);
  });

  it("checks copy and clone source lengths", () => {
    expect(() => Vec.copyFromSlice([0], [1, 2])).toThrow(
      "copy_from_slice: source slice length (2) does not match destination slice length (1)",
    );
  });

  it("copies within a slice, over what it copies from or not", () => {
    const values = [1, 2, 3, 4, 5];
    Vec.copyWithin(values, { start: 1, end: 4 }, 0);
    expect(values).toEqual([2, 3, 4, 4, 5]);
    Vec.copyWithin(values, { end: 2 }, 3);
    expect(values).toEqual([2, 3, 4, 2, 3]);
    Vec.copyWithin(values, { start: 0, end: 2, inclusive: true }, 2);
    expect(values).toEqual([2, 3, 2, 3, 4]);
    const view = Vec.sliceMut(values, 1, 5);
    Vec.copyWithin(view, { start: 2 }, 0);
    expect(values).toEqual([2, 3, 4, 3, 4]);
    Vec.copyWithin(values, { start: 0, end: 2, startExcluded: true, inclusive: true, pair: true }, 0);
    expect(values).toEqual([3, 4, 4, 3, 4]);
  });

  it("checks the range of a copy within a slice, then where it copies to", () => {
    expect(() => Vec.copyWithin([1, 2, 3], { start: 1, end: 5 }, 0)).toThrow(
      "range end index 5 out of range for slice of length 3",
    );
    expect(() => Vec.copyWithin([1, 2, 3], { start: 2, end: 1 }, 0)).toThrow(
      "slice index starts at 2 but ends at 1",
    );
    expect(() => Vec.copyWithin([1, 2, 3], { start: 1, end: 3 }, 2)).toThrow("dest is out of bounds");
  });
});

describe("slice algorithms", () => {
  it("sorts stably and searches by value and key", () => {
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
    expect(Vec.binarySearch([1, 3, 5], 3, NumberOrd)).toEqual({
      ok: true,
      value: 1,
    });
    expect(Vec.binarySearchByKey(values, 1, (value) => value.key, NumberOrd))
      .toEqual({ ok: true, value: 2 });
    const droppedKeys: number[] = [];
    expect(Vec.binarySearchByKey([1, 3, 5], 4, (value) => value, NumberOrd, (key) => droppedKeys.push(key)))
      .toEqual({ ok: false, error: 2 });
    expect(droppedKeys).toEqual([3, 5, 3]);
  });

  it("supports ranges, windows, chunks, and adjacent comparisons", () => {
    const values = [1, 2, 3, 4];
    expect(Vec.indexRange(values, { start: 1, end: 3 })).toEqual([2, 3]);
    expect(Vec.indexRangeInclusive(values, { start: 1, end: 2 })).toEqual([
      2,
      3,
    ]);
    expect(unwrapSome(Vec.getRange(values, { start: 1, end: 3 }))).toEqual([
      2,
      3,
    ]);
    expect(Vec.getRange(values, { start: 2, end: 8 })).toBeNull();
    expect(collectVec(Vec.windows(values, 2))).toEqual([
      [1, 2],
      [2, 3],
      [3, 4],
    ]);
    expect(collectVec(Vec.chunks(values, 3))).toEqual([[1, 2, 3], [4]]);
    expect(Vec.startsWith(values, [1, 2], NumberEq)).toBe(true);
    expect(Vec.endsWith(values, [3, 4], NumberEq)).toBe(true);
  });

  it("drains a range and preserves the remainder", () => {
    const values = [1, 2, 3, 4];
    expect(collectVec(Vec.drain(values, { start: 1, end: 3 }))).toEqual([
      2,
      3,
    ]);
    expect(values).toEqual([1, 4]);
  });
});

describe("a closure that panics while a vector lends it its elements", () => {
  const panics = () => {
    throw new Error("panicked");
  };
  it("leaves the vector whole when retain's predicate panics", () => {
    const dropped: number[] = [];
    const values = [0, 1, 2, 3, 4];
    expect(() => Vec.retain(values, (value) => value === 3 ? panics() : value % 2 === 0, (value) => { dropped.push(value); })).toThrow("panicked");
    expect(dropped).toEqual([1]);
    expect(values).toEqual([0, 2, 3, 4]);
  });
  it("drops the keys dedup_by_key makes, the earlier element's first", () => {
    const dropped: string[] = [];
    const values = [10, 11, 20];
    Vec.dedupByKey(
      values,
      (value) => ({ v: Math.floor(value.v / 10) }),
      { eq: (left, right) => left.v === right.v },
      (value) => { dropped.push(`value ${value}`); },
      (key) => { dropped.push(`key ${key.v}`); },
    );
    expect(values).toEqual([10, 20]);
    expect(dropped).toEqual(["key 1", "key 1", "value 11", "key 1", "key 2"]);
  });
});

describe("the rest of an array bound by mutable reference", () => {
  it("is an array that reads and writes the elements it stands for", () => {
    const values = [1, 2, 3, 4, 5];
    const rest = Vec.arrayViewMut(values, 1, 4);
    expect(Array.isArray(rest)).toBe(true);
    expect(rest.length).toBe(3);
    expect([...rest]).toEqual([2, 3, 4]);
    rest[0] = 20;
    rest[2] = (rest[2] ?? 0) + 40;
    expect(values).toEqual([1, 20, 3, 44, 5]);
    expect(rest[3]).toBeUndefined();
  });

  it("is sorted, reversed and swapped in place, and views of it compose", () => {
    const values = [9, 5, 7, 1, 3];
    const tail = Vec.arrayViewMut(values, 1, 5);
    Vec.sortUnstableBy(tail, (left, right) => (left < right ? "Less" : left > right ? "Greater" : "Equal"), {
      size: 4,
      align: 4,
      copy: true,
      freeze: true,
      dropFree: true,
      name: "i32",
      identity: UNREAD_IDENTITY,
    });
    expect(values).toEqual([9, 1, 3, 5, 7]);
    tail.reverse();
    expect(values).toEqual([9, 7, 5, 3, 1]);
    const inner = Vec.arrayViewMut(tail, 1, 3);
    inner[0] = 50;
    expect(values).toEqual([9, 7, 50, 3, 1]);
    expect(Object.keys(inner)).toEqual(["0", "1"]);
  });
});

describe("an array's Default", () => {
  it("drops what it made, in the reverse of the order it made it, where an element's default panics", () => {
    let made = 0;
    const drops: number[] = [];
    const failing = {
      default: () => {
        if (made === 2) panic("default failed");
        made += 1;
        return made - 1;
      },
    };
    expect(() => Vec.ArrayDefault(failing, 3, (value: number) => drops.push(value)).default()).toThrow("default failed");
    expect(drops).toEqual([1, 0]);
  });
});
