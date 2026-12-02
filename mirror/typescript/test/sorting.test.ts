import { describe, expect, it } from "vitest";
import { BinaryHeap, Cmp, Vec } from "../src/index.ts";
import type { Ord, PartialEq, PartialOrd } from "../src/lang/traits.ts";
import { panic } from "../src/lang/panic.ts";
import { PartialOrd as PartialOrdTuple } from "../src/lang/tuple.ts";
import { collectOptionBTreeMap } from "../src/iter/collect.ts";
import { of } from "../src/iter/sources.ts";
import { UNREAD_IDENTITY } from "./layouts.ts";

const order = (left: number, right: number) => left < right ? "Less" : left > right ? "Greater" : "Equal";
const NumberOrd: Ord<number> & PartialOrd<number> & PartialEq<number> = {
  cmp: order,
  partialCmp: order,
  eq: (left, right) => left === right,
};
const WORD = { size: 8, align: 8, copy: true, freeze: true, dropFree: true, name: "u64", identity: UNREAD_IDENTITY };

describe("sorts", () => {
  it("compare by a type's own lt", () => {
    const calls: string[] = [];
    const record: PartialOrd<number> = {
      partialCmp: (left, right) => {
        calls.push(`partial_cmp ${left} ${right}`);
        return order(left, right);
      },
      lt: (left, right) => {
        calls.push(`lt ${left} ${right}`);
        return left < right;
      },
    };
    const values = [3, 1, 2];
    Vec.sort(values, record, WORD);
    expect(values).toEqual([1, 2, 3]);
    expect(calls).toEqual(["lt 1 3", "lt 2 3", "lt 2 1"]);
  });

  it("drop the right key before the left for every comparison", () => {
    const dropped: number[] = [];
    const values = [2, 1];
    Vec.sortByKey(values, (value: number) => value * 10, NumberOrd, WORD, (key: number) => dropped.push(key));
    expect(values).toEqual([1, 2]);
    // `f(a).lt(&f(b))` with `a` the later element: `f(b)`, made last, drops first.
    expect(dropped).toEqual([20, 10]);
  });

  it("never compare values of a type with no size", () => {
    const values = [undefined, undefined, undefined];
    Vec.sortBy(values, () => panic("compared"), { size: 0, align: 1, copy: true, freeze: true, dropFree: true, name: "()", identity: UNREAD_IDENTITY });
    Vec.sortUnstableBy(values, () => panic("compared"), { size: 0, align: 1, copy: true, freeze: true, dropFree: true, name: "()", identity: UNREAD_IDENTITY });
    expect(values).toHaveLength(3);
  });

  it("leave every element in the slice when a comparison panics", () => {
    const values = Array.from({ length: 40 }, (_, index) => (index * 37) % 41);
    let calls = 0;
    expect(() =>
      Vec.sortBy(values, (left: number, right: number) => {
        calls += 1;
        if (calls === 50) panic("comparison");
        return order(left, right);
      }, WORD)
    ).toThrow("comparison");
    expect([...values].sort((left, right) => left - right)).toEqual(
      Array.from({ length: 40 }, (_, index) => (index * 37) % 41).sort((left, right) => left - right),
    );
  });

  it("select the element of an index, by place or as the object", () => {
    const values = [5, 1, 4, 2, 3];
    const [before, nth, after] = Vec.selectNthUnstable(values, 2, NumberOrd, WORD);
    expect(nth.v).toBe(3);
    expect([before.length, after.length]).toEqual([2, 2]);
    const objects = [{ key: 2 }, { key: 0 }, { key: 1 }];
    const [, middle] = Vec.selectNthUnstableByObjects(objects, 1, (left, right) => order(left.key, right.key), WORD);
    expect(middle.key).toBe(1);
  });
});

describe("binary heap", () => {
  it("holds a vector it is built from in Rust's order", () => {
    const heap = BinaryHeap.from([1, 5, 2, 8, 3, 9, 4], NumberOrd);
    expect(heap.values).toEqual([9, 8, 4, 5, 3, 2, 1]);
  });

  it("drops the greatest when a comparison panics as it pops", () => {
    const dropped: number[] = [];
    let armed = false;
    const record: PartialOrd<number> = {
      partialCmp: (left, right) => {
        if (armed) panic("compared");
        return order(left, right);
      },
    };
    const heap = BinaryHeap.from([3, 9, 5, 1], record);
    armed = true;
    expect(() => BinaryHeap.pop(heap, (value: number) => dropped.push(value))).toThrow("compared");
    expect(dropped).toEqual([9]);
    expect(heap.values).toHaveLength(3);
  });
});

describe("comparisons", () => {
  it("keep the second of equal values for max, asking other < self", () => {
    const calls: string[] = [];
    const record: PartialOrd<{ id: string }> = {
      partialCmp: () => "Equal",
      lt: (left, right) => {
        calls.push(`lt ${left.id} ${right.id}`);
        return false;
      },
    };
    const ord: Ord<{ id: string }> = { cmp: () => "Equal" };
    const first = { id: "first" };
    const second = { id: "second" };
    expect(Cmp.max(first, second, ord, record)).toBe(second);
    expect(Cmp.min(first, second, ord, record)).toBe(first);
    expect(calls).toEqual(["lt second first", "lt second first"]);
  });

  it("ask a tuple's last field by its own lt", () => {
    const calls: string[] = [];
    const last: PartialOrd<number> = {
      partialCmp: order,
      lt: (left, right) => {
        calls.push(`lt ${left} ${right}`);
        return left < right;
      },
    };
    const tuple = PartialOrdTuple<[number, number]>([NumberOrd, last]);
    expect(tuple.lt?.([1, 2], [1, 3])).toBe(true);
    expect(tuple.lt?.([0, 9], [1, 0])).toBe(true);
    expect(calls).toEqual(["lt 2 3"]);
  });
});

describe("collecting into an option", () => {
  it("builds the map from what came before None, then drops it in key order", () => {
    const events: string[] = [];
    const items = of<[number, string] | null>([[2, "b"], [1, "a"], null, [3, "c"]], (entry) => {
      if (entry !== null) events.push(`rest ${entry[1]}`);
    });
    const collected = collectOptionBTreeMap(items, NumberOrd, NumberOrd, WORD, {
      value: (value: string) => events.push(`drop ${value}`),
    });
    expect(collected).toBeNull();
    expect(events).toEqual(["rest c", "drop a", "drop b"]);
  });
});
