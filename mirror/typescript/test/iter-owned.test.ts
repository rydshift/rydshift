import { describe, expect, it } from "vitest";
import type { ResultType } from "../src/result/index.ts";
import { I32 } from "../src/index.ts";
import { collectOptionVec, collectResultVec } from "../src/iter/collect.ts";
import { cmp, eq, isSorted, partialCmp } from "../src/iter/compare.ts";
import { of } from "../src/iter/sources.ts";

describe("Iter comparisons and fallible collection that own their items", () => {
  it("drops each compared pair, the right item first, then the rest of both iterators", () => {
    const dropped: string[] = [];
    const left = of([1, 2, 3, 4], (value) => dropped.push(`rest-left ${value}`));
    const right = of([1, 5, 6, 7], (value) => dropped.push(`rest-right ${value}`));
    expect(
      eq(left,
        right,
        I32.PartialEq,
        (value) => dropped.push(`left ${value}`),
        (value) => dropped.push(`right ${value}`),
      ),
    ).toBe(false);
    expect(dropped).toEqual([
      "right 1",
      "left 1",
      "right 5",
      "left 2",
      "rest-right 6",
      "rest-right 7",
      "rest-left 3",
      "rest-left 4",
    ]);
  });

  it("compares no item of two trusted lengths that differ, dropping the right iterator first", () => {
    const dropped: string[] = [];
    const left = of([1, 2, 3], (value) => dropped.push(`rest-left ${value}`));
    const right = of([1, 5], (value) => dropped.push(`rest-right ${value}`));
    expect(
      eq(left,
        right,
        I32.PartialEq,
        (value) => dropped.push(`left ${value}`),
        (value) => dropped.push(`right ${value}`),
      ),
    ).toBe(false);
    expect(dropped).toEqual([
      "rest-right 1",
      "rest-right 5",
      "rest-left 1",
      "rest-left 2",
      "rest-left 3",
    ]);
  });

  it("drops the item that has no partner when one side is longer", () => {
    const dropped: number[] = [];
    const drop = (value: number) => dropped.push(value);
    expect(cmp(of([1, 2]), of([1]), I32.Ord, drop, drop)).toBe("Greater");
    expect(dropped).toEqual([1, 1, 2]);
    dropped.length = 0;
    expect(partialCmp(of([1]), of([1, 9]), I32.PartialOrd, drop, drop)).toBe("Less");
    expect(dropped).toEqual([1, 1, 9]);
  });

  it("drops each item of a sorted run when the next replaces it", () => {
    const dropped: number[] = [];
    const drop = (value: number) => dropped.push(value);
    expect(isSorted(of([1, 2, 3]), I32.PartialOrd, drop)).toBe(true);
    expect(dropped).toEqual([1, 2, 3]);
    dropped.length = 0;
    const rest: number[] = [];
    expect(isSorted(of([2, 1, 5], (value) => rest.push(value)), I32.PartialOrd, drop)).toBe(false);
    expect(dropped).toEqual([1, 2]);
    expect(rest).toEqual([5]);
  });

  it("drops the rest of the iterator, then what it gathered, when a collection stops early", () => {
    const dropped: string[] = [];
    const source = of<number | null>([1, 2, null, 4], (value) => dropped.push(`rest ${value}`));
    expect(collectOptionVec(source, (value) => dropped.push(`gathered ${value}`))).toBe(null);
    expect(dropped).toEqual(["rest 4", "gathered 1", "gathered 2"]);
    dropped.length = 0;
    const results: ResultType<number, string>[] = [
      { ok: true, value: 1 },
      { ok: false, error: "bad" },
      { ok: true, value: 3 },
    ];
    expect(collectResultVec(of(results), (value) => dropped.push(`gathered ${value}`))).toEqual({
      ok: false,
      error: "bad",
    });
    expect(dropped).toEqual(["gathered 1"]);
  });
});
