import { describe, expect, it } from "vitest";
import { some, unwrapSome } from "../src/option/option.ts";
import type { Ord, PartialEq, PartialOrd } from "../src/lang/traits.ts";
import type { Result } from "../src/result/index.ts";
import { BTreeSet, iter as iterBTreeSet, len as lenBTreeSet } from "../src/collections/btree-set/btree-set.ts";
import { I8, F64 } from "../src/index.ts";
import { byRef, cycle, filter, flatMap, flatten, inspect, map, mapWhile, peekable, rev, scan, skip, take, zip } from "../src/iter/adapters.ts";
import { collectBTreeSet, collectOption, collectOptionVec, collectResult, collectResultVec, collectVec } from "../src/iter/collect.ts";
import { cmp, eq, isSorted, partialCmp, partialLt } from "../src/iter/compare.ts";
import {
  any,
  count,
  last,
  max,
  min,
  nthBack,
  partitionWith,
  product,
  productOptions,
  productResults,
  rfind,
  rfold,
  sum,
  sumOptions,
  sumResults,
  tryFoldOption,
  tryFoldResult,
} from "../src/iter/consumers.ts";
import { empty, fromFn, fromRecord, of, repeatN } from "../src/iter/sources.ts";

const NumberOrd: Ord<number> & PartialEq<number> & PartialOrd<number> = {
  cmp: (left, right) =>
    left < right ? "Less" : left > right ? "Greater" : "Equal",
  eq: (left, right) => left === right,
  partialCmp: (left, right) =>
    left < right ? "Less" : left > right ? "Greater" : "Equal",
};

describe("Iter ownership", () => {
  it("drops what an adapter still holds without running its closures", () => {
    const dropped: number[] = [];
    const mapped: number[] = [];
    const iterator = map(of([1, 2, 3], (value) => dropped.push(value)),
      (value) => {
        mapped.push(value);
        return value * 10;
      },
    );
    expect(iterator.next()).toBe(10);
    iterator.drop();
    expect(mapped).toEqual([1]);
    expect(dropped).toEqual([2, 3]);
  });
  it("drops items with the glue a method is handed when the items are not the source's", () => {
    const dropped: string[] = [];
    const kept = collectVec(filter(map(of([1, 2, 3, 4]), (value) => `v${value}`),
      (value) => value !== "v2",
      (value) => dropped.push(value),
    ));
    expect(kept).toEqual(["v1", "v3", "v4"]);
    expect(dropped).toEqual(["v2"]);
  });
  it("drops what a consumer does not hand on, and its iterator when it is done", () => {
    const dropped: number[] = [];
    const dropValue = (value: number) => dropped.push(value);
    expect(count(of([1, 2, 3], dropValue))).toBe(3);
    expect(dropped).toEqual([1, 2, 3]);
    dropped.length = 0;
    expect(last(of([4, 5, 6], dropValue))).toBe(6);
    expect(dropped).toEqual([4, 5]);
    dropped.length = 0;
    expect(collectVec(take(of([7, 8, 9], dropValue), 1))).toEqual([7]);
    expect(dropped).toEqual([8, 9]);
  });
  it("leaves an iterator behind a mutable borrow to its owner", () => {
    const dropped: number[] = [];
    const iterator = of([1, 2, 3], (value) => dropped.push(value));
    expect(collectVec(take(byRef(iterator), 1))).toEqual([1]);
    expect(dropped).toEqual([]);
    expect(iterator.next()).toBe(2);
  });
  it("does not step an iterator that owns nothing when it is dropped", () => {
    let steps = 0;
    const endless = fromFn(() => {
      steps += 1;
      return some(steps);
    });
    expect(collectVec(take(endless, 2))).toEqual([1, 2]);
    expect(steps).toBe(2);
  });
  it("drops the value of a repeat that is not taken", () => {
    const dropped: string[] = [];
    const clone = { clone: (value: string) => `${value}'` };
    repeatN("none", 0, clone, (value) => dropped.push(value));
    expect(dropped).toEqual(["none"]);
    const repeated = repeatN("x", 3, clone, (value) => dropped.push(value));
    expect(repeated.next()).toBe("x'");
    repeated.drop();
    expect(dropped).toEqual(["none", "x"]);
  });
});

describe("Iter adapters", () => {
  it("drops skipped, rejected, and unconsumed owning values", () => {
    const dropped: number[] = [];
    const dropValue = (value: number) => dropped.push(value);
    const skipped = skip(of([1, 2, 3], dropValue), 2);
    expect(skipped.next()).toBe(3);
    skipped.discard(3);
    expect(dropped).toEqual([1, 2, 3]);

    const filtered = filter(of([4, 5, 6], dropValue), (value) => value === 5);
    expect(filtered.next()).toBe(5);
    filtered.discard(5);
    filtered.drop();
    expect(dropped).toEqual([1, 2, 3, 4, 5, 6]);
  });
  it("is lazy and preserves closure order", () => {
    const events: string[] = [];
    const iterator = map(filter(inspect(of([1, 2, 3]), (value) =>
      events.push(`i${value}`)
    ), (value) => {
      events.push(`f${value}`);
      return value % 2 === 1;
    }), (value) => {
      events.push(`m${value}`);
      return value * 10;
    });
    expect(events).toEqual([]);
    expect(unwrapSome(iterator.next())).toBe(10);
    expect(events).toEqual(["i1", "f1", "m1"]);
  });

  it("does not pull the right side of zip after the left ends", () => {
    let pulls = 0;
    const right = fromFn(() => {
      pulls += 1;
      return some(pulls);
    });
    expect(zip(empty<number>(), right).next()).toBeNull();
    expect(pulls).toBe(0);
  });

  it("implements adapters and double-ended reversal", () => {
    expect(collectVec(take(rev(of([1, 2, 3, 4])), 2))).toEqual([4, 3]);
    expect(
      collectVec(flatMap(of([1, 2]), (value) => of([value, value]))),
    ).toEqual([1, 1, 2, 2]);
    const peeking = peekable(of([1, 2]));
    expect(unwrapSome(peeking.peek())).toBe(1);
    expect(unwrapSome(peeking.nextIf((value) => value === 1))).toBe(1);
    expect(collectVec(rev(map(of([1, 2, 3]), (value) => value * 2))))
      .toEqual([6, 4, 2]);
    expect(
      collectVec(scan(of([1, 2, 3]), 0, (state, value) => {
        state.v += value;
        return some(state.v);
      })),
    ).toEqual([1, 3, 6]);
  });

  it("cycles lazily", () => {
    let pulls = 0;
    const source = fromFn(() => {
      pulls += 1;
      return pulls <= 2 ? pulls : null;
    });
    const cycling = cycle(source, { clone: (value) => value });
    expect(pulls).toBe(0);
    expect(collectVec(take(cycling, 5))).toEqual([1, 2, 1, 2, 1]);
    expect(pulls).toBe(3);
  });

  it("supports record iterators, repeat_n, and peek equality", () => {
    const state = { next: 1 };
    const iterator = fromRecord(state, {
      next: (value) => value.next > 3 ? null : value.next++,
    });
    expect(collectVec(iterator)).toEqual([1, 2, 3]);
    expect(
      collectVec(map(repeatN({ value: 4 }, 3, {
        clone: (value) => ({ value: value.value }),
      }), (value) => value.value)),
    ).toEqual([4, 4, 4]);
    const peeking = peekable(of([2, 3]));
    expect(peeking.nextIfEq(2, NumberOrd)).toBe(2);
    expect(peeking.nextIfEq(4, NumberOrd)).toBeNull();
    expect(peeking.next()).toBe(3);
  });

  it("preserves non-fused adapters and double-ended flattening", () => {
    const mapping = mapWhile(of([1, 2, 3]), (value) =>
      value === 2 ? null : some(value)
    );
    expect(mapping.next()).toBe(1);
    expect(mapping.next()).toBeNull();
    expect(mapping.next()).toBe(3);

    const scanning = scan(of([1, 2, 3]), 0, (state, value) => {
      state.v += value;
      return value === 2 ? null : some(state.v);
    });
    expect(scanning.next()).toBe(1);
    expect(scanning.next()).toBeNull();
    expect(scanning.next()).toBe(6);
    expect(
      collectVec(rev(flatten(of([[1, 2], [3, 4]])))),
    ).toEqual([4, 3, 2, 1]);
  });
});

describe("Iter consumers", () => {
  it("uses Rust tie rules", () => {
    const values = [{ score: 1, tag: "a" }, { score: 1, tag: "b" }];
    const ord: Ord<{ score: number; tag: string }> = {
      cmp: (left, right) => NumberOrd.cmp(left.score, right.score),
    };
    expect(unwrapSome(max(of(values), ord)).tag).toBe("b");
    expect(unwrapSome(min(of(values), ord)).tag).toBe("a");
  });

  it("short-circuits collection and predicates", () => {
    let visited = 0;
    expect(
      any(of([1, 2, 3]), (value) => {
        visited += 1;
        return value === 2;
      }),
    ).toBe(true);
    expect(visited).toBe(2);
    expect(collectOption(of([some(1), null, some(3)]))).toBeNull();
    const results: Result<number, string>[] = [{ ok: true, value: 1 }, {
      ok: false,
      error: "stop",
    }, { ok: true, value: 3 }];
    expect(collectResult(of(results))).toEqual({
      ok: false,
      error: "stop",
    });
  });

  it("uses numeric checked operations for sum and product", () => {
    expect(sum(of([2, 3, 4]), I8)).toBe(9);
    expect(product(of([2, 3, 4]), I8)).toBe(24);
    expect(Object.is(sum(of<number>([]), F64), -0)).toBe(true);
    expect(Object.is(sum(of([-0]), F64), -0)).toBe(true);
    expect(product(of<number>([]), F64)).toBe(1);
    expect(() => sum(of([127, 1]), I8)).toThrow(
      "attempt to add with overflow",
    );
  });

  it("sums and multiplies what options and results hold, up to the first that holds nothing", () => {
    expect(sumOptions(of([some(2), some(3)]), I8)).toEqual(some(5));
    expect(sumOptions(of<number | null>([]), I8)).toEqual(some(0));
    expect(productOptions(of([some(2), some(3)]), I8)).toEqual(some(6));
    // The items after the first `None` are never taken, so an overflow there is never reached.
    expect(sumOptions(of([some(1), null, some(127)]), I8)).toBe(null);
    expect(() => sumOptions(of([some(127), some(1), null]), I8)).toThrow("attempt to add with overflow");
    const results: Result<number, string>[] = [{ ok: true, value: 4 }, { ok: false, error: "first" }, { ok: false, error: "second" }];
    expect(sumResults(of(results), I8)).toEqual({ ok: false, error: "first" });
    expect(productResults(of(results.slice(0, 1)), I8)).toEqual({ ok: true, value: 4 });
    let taken = 0;
    const counted = fromFn(() => {
      taken += 1;
      return taken > 3 ? null : some(taken === 2 ? null : some(taken));
    });
    expect(sumOptions(counted, I8)).toBe(null);
    expect(taken).toBe(2);
  });

  it("supports reverse consumers, comparisons, and fallible folds", () => {
    expect(nthBack(of([1, 2, 3]), 1)).toBe(2);
    expect(rfind(of([1, 2, 3]), (value) => value < 3)).toBe(2);
    expect(rfold(of([1, 2, 3]), 0, (total, value) => total * 10 + value))
      .toBe(321);
    expect(partialLt(of([1, 2]), of([1, 3]), NumberOrd)).toBe(true);
    expect(isSorted(of([1, 2, 2]), NumberOrd)).toBe(true);
    expect(
      tryFoldOption(of([1, 2, 3]),
        0,
        (total, value) => value === 3 ? null : some(total + value),
      ),
    ).toBeNull();
    expect(
      tryFoldResult(of([1, 2]), 0, (total, value) => ({
        ok: true,
        value: total + value,
      })),
    ).toEqual({ ok: true, value: 3 });
  });

  it("collects ordered collections", () => {
    const set = collectBTreeSet(of([3, 1, 2, 1]), NumberOrd);
    expect(lenBTreeSet(set)).toBe(3);
    expect(collectVec(iterBTreeSet(set))).toEqual([1, 2, 3]);
    const partitioned = partitionWith(of([1, 2, 3]),
      (value) => value % 2 === 1,
      (values) => collectBTreeSet(values, NumberOrd),
    );
    expect(collectVec(iterBTreeSet(partitioned[0]))).toEqual([1, 3]);
    expect(collectVec(iterBTreeSet(partitioned[1]))).toEqual([2]);
  });
});

describe("Iter comparisons and fallible collection that own their items", () => {
  it("drops each compared pair, the right item first, then the rest of both iterators", () => {
    const dropped: string[] = [];
    const left = of([1, 2, 3], (value) => dropped.push(`rest-left ${value}`));
    const right = of([1, 5, 6, 7], (value) => dropped.push(`rest-right ${value}`));
    expect(
      eq(left,
        right,
        NumberOrd,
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
    ]);
  });

  it("drops the item that has no partner when one side is longer", () => {
    const dropped: number[] = [];
    const drop = (value: number) => dropped.push(value);
    expect(cmp(of([1, 2]), of([1]), NumberOrd, drop, drop)).toBe("Greater");
    expect(dropped).toEqual([1, 1, 2]);
    dropped.length = 0;
    expect(partialCmp(of([1]), of([1, 9]), NumberOrd, drop, drop)).toBe("Less");
    expect(dropped).toEqual([1, 1, 9]);
  });

  it("drops each item of a sorted run when the next replaces it", () => {
    const dropped: number[] = [];
    const drop = (value: number) => dropped.push(value);
    expect(isSorted(of([1, 2, 3]), NumberOrd, drop)).toBe(true);
    expect(dropped).toEqual([1, 2, 3]);
    dropped.length = 0;
    const rest: number[] = [];
    expect(isSorted(of([2, 1, 5], (value) => rest.push(value)), NumberOrd, drop)).toBe(false);
    expect(dropped).toEqual([1, 2]);
    expect(rest).toEqual([5]);
  });

  it("drops the rest of the iterator, then what it gathered, when a collection stops early", () => {
    const dropped: string[] = [];
    const source = of<number | null>([1, 2, null, 4], (value) => dropped.push(`rest ${value}`));
    expect(collectOptionVec(source, (value) => dropped.push(`gathered ${value}`))).toBe(null);
    expect(dropped).toEqual(["rest 4", "gathered 1", "gathered 2"]);
    dropped.length = 0;
    const results: Result<number, string>[] = [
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
