import { describe, expect, it } from "vitest";
import { some, unwrapSome } from "../src/option/option.ts";
import type { Ord, PartialEq, PartialOrd } from "../src/lang/traits.ts";
import type { ResultType } from "../src/result/index.ts";
import { BTreeSet, iter as iterBTreeSet, len as lenBTreeSet } from "../src/collections/btree-set/btree-set.ts";
import { I8, F64 } from "../src/index.ts";
import { cloneFromFn } from "../src/iter/clone.ts";
import type { ArrayIter } from "../src/iter/iter.ts";
import { cloneRemade, remade, type Remade } from "../src/lang/closure.ts";
import { byRef, chain, cycle, filter, flatMap, flatten, inspect, map, mapWhile, peekable, rev, scan, scanRef, skip, take, zip } from "../src/iter/adapters.ts";
import { collectBTreeSet, collectOption, collectResult, collectVec } from "../src/iter/collect.ts";
import { isSorted, partialLt } from "../src/iter/compare.ts";
import { extendTuple } from "../src/iter/extended.ts";
import {
  any,
  count,
  fold,
  last,
  nthBack,
  partition,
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
import { max, maxBy, maxByKey, min } from "../src/iter/extremes.ts";
import type { Ref } from "../src/lang/ref.ts";
import { defaultRecord, empty, fromFn, fromRecord, of, repeat, repeatN } from "../src/iter/sources.ts";
import { UNREAD_IDENTITY } from "./layouts.ts";

const NumberOrd: Ord<number> & PartialEq<number> & PartialOrd<number> = {
  cmp: (left, right) =>
    left < right ? "Less" : left > right ? "Greater" : "Equal",
  eq: (left, right) => left === right,
  partialCmp: (left, right) =>
    left < right ? "Less" : left > right ? "Greater" : "Equal",
};

describe("Iter ownership", () => {
  it("extends every field of a tuple", () => {
    const isRef = (value: unknown): value is Ref<unknown> =>
      typeof value === "object" && value !== null && "v" in value;
    const target: unknown[] = [[], ""];
    const records = [
      {
        extend: (value: unknown, items: unknown[]) => {
          if (isRef(value) && Array.isArray(value.v) && typeof items[0] === "number") {
            value.v.push(items[0]);
          }
          return undefined;
        },
      },
      {
        extend: (value: unknown, items: unknown[]) => {
          if (isRef(value) && typeof value.v === "string" && typeof items[0] === "string") {
            value.v += items[0];
          }
          return undefined;
        },
      },
    ];
    extendTuple(of([[1, "a"], [2, "b"]]), target, records);
    expect(target).toEqual([[1, 2], "ab"]);
  });
  it("defaults to an empty iterator", () => {
    const iterator = defaultRecord<number>().default();
    expect(iterator.next()).toBeNull();
    expect(iterator.sizeHint()).toEqual([0, some(0)]);
  });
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
  it("drops a peeked item with the glue it is handed", () => {
    const dropped: string[] = [];
    const iterator = peekable(map(of([1, 2]), (value) => `v${value}`), (value) => dropped.push(value));
    expect(iterator.peek()).toBe("v1");
    iterator.drop();
    expect(dropped).toEqual(["v1"]);
  });
  it("drops the item whose partner ran out, from the front and from the back", () => {
    const dropped: number[] = [];
    const dropValue = (value: number) => dropped.push(value);
    const forward = zip(of([1, 2, 3], dropValue), [10]);
    expect(forward.next()).toEqual([1, 10]);
    expect(forward.next()).toBe(null);
    expect(dropped).toEqual([2]);
    dropped.length = 0;
    const backward = zip(of([1, 2, 3], dropValue), of([10]));
    expect(rev(backward).next()).toEqual([1, 10]);
    expect(dropped).toEqual([3, 2]);
  });
  it("drops what is left of a collection handed over by value", () => {
    const dropped: number[] = [];
    const dropValue = (value: number) => dropped.push(value);
    const chained = chain(of([1]), [2, 3], dropValue);
    expect(chained.next()).toBe(1);
    expect(chained.next()).toBe(2);
    chained.drop();
    expect(dropped).toEqual([3]);
    dropped.length = 0;
    const zipped = zip(of([1]), new Set([4, 5]), dropValue);
    expect(zipped.next()).toEqual([1, 4]);
    zipped.drop();
    expect(dropped).toEqual([5]);
  });
  it("drops the rest of an inner collection with the adapter", () => {
    const dropped: number[] = [];
    const dropValue = (value: number) => dropped.push(value);
    const mapped = flatMap(of([1, 2]), (value) => [value, value * 10], "keeps", dropValue);
    expect(mapped.next()).toBe(1);
    mapped.drop();
    expect(dropped).toEqual([10]);
    dropped.length = 0;
    const flattened = flatten(of([[1, 2], [3]]), "keeps", dropValue);
    expect(flattened.next()).toBe(1);
    flattened.drop();
    expect(dropped).toEqual([2]);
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
  it("drops the seed retained by an infinite repeat", () => {
    const dropped: string[] = [];
    const repeated = repeat("seed", { clone: (value) => `${value}'` }, (value) => dropped.push(value));
    expect(repeated.next()).toBe("seed'");
    repeated.drop();
    repeated.drop();
    expect(dropped).toEqual(["seed"]);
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
      collectVec(flatMap<number, ArrayIter<number>, number>(of([1, 2]), (value) => of([value, value]), "keeps")),
    ).toEqual([1, 1, 2, 2]);
    const peeking = peekable(of([1, 2]));
    expect(unwrapSome(peeking.peek())).toBe(1);
    expect(unwrapSome(peeking.nextIf((value) => value === 1))).toBe(1);
    expect(collectVec(rev(map(of([1, 2, 3]), (value) => value * 2))))
      .toEqual([6, 4, 2]);
    expect(
      collectVec(scanRef(of([1, 2, 3]), 0, (state, value) => {
        state.v += value;
        return some(state.v);
      })),
    ).toEqual([1, 3, 6]);
  });

  it("cycles lazily, each round a clone of the iterator as it was made", () => {
    let calls = 0;
    const make = (pulls: number): Remade<() => number | null> =>
      remade(() => {
        calls += 1;
        pulls += 1;
        return pulls <= 2 ? pulls : null;
      }, () => make(pulls));
    const cycling = cycle(fromFn(make(0)), cloneFromFn(cloneRemade<() => number | null>()));
    expect(calls).toBe(0);
    expect(collectVec(take(cycling, 5))).toEqual([1, 2, 1, 2, 1]);
    expect(calls).toBe(7);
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

  it("steps a record iterator from the back, and asks its length", () => {
    const span = () => ({ low: 0, high: 4 });
    const stepping = {
      next: (state: { low: number; high: number }) => state.low < state.high ? state.low++ : null,
      nextBack: (state: { low: number; high: number }) => state.low < state.high ? --state.high : null,
      sizeHint: (state: { low: number; high: number }): [number, number] => [state.high - state.low, state.high - state.low],
    };
    expect(collectVec(rev(fromRecord(span(), stepping)))).toEqual([3, 2, 1, 0]);
    // Rust's `len` is the hint, which must be exact; a record's own `len` is the iterator's.
    expect(fromRecord(span(), stepping).len()).toBe(4);
    expect(fromRecord(span(), { ...stepping, len: () => 9 }).len()).toBe(9);
    const inexact = fromRecord(span(), { ...stepping, sizeHint: (): [number, null] => [1, null] });
    expect(() => inexact.len()).toThrow("assertion `left == right` failed\n  left: None\n right: Some(1)");
  });

  it("preserves non-fused adapters and double-ended flattening", () => {
    const mapping = mapWhile(of([1, 2, 3]), (value) =>
      value === 2 ? null : some(value)
    );
    expect(mapping.next()).toBe(1);
    expect(mapping.next()).toBeNull();
    expect(mapping.next()).toBe(3);

    const scanning = scanRef(of([1, 2, 3]), 0, (state, value) => {
      state.v += value;
      return value === 2 ? null : some(state.v);
    });
    expect(scanning.next()).toBe(1);
    expect(scanning.next()).toBeNull();
    expect(scanning.next()).toBe(6);

    const dropped: string[] = [];
    const owning = scan(
      of(["item"], (item) => dropped.push(item)),
      ["state"],
      (state, value) => some(`${state[0]} ${value}`),
      (state) => dropped.push(...state),
    );
    owning.drop();
    expect(dropped).toEqual(["item", "state"]);

    const orphans: number[] = [];
    let counter = 0;
    const counted = fromFn(() => (counter < 3 ? some((counter += 1)) : null));
    const zipped = zip(counted, [10], undefined, undefined, (value) => orphans.push(value));
    expect(zipped.next()).toEqual([1, 10]);
    expect(zipped.next()).toBeNull();
    expect(orphans).toEqual([2]);
    expect(
      collectVec(rev(flatten<number[], number>(of([[1, 2], [3, 4]]), "keeps"))),
    ).toEqual([4, 3, 2, 1]);
  });
});

describe("Iter consumers", () => {
  it("uses Rust tie rules", () => {
    const values = [{ score: 1, tag: "a" }, { score: 1, tag: "b" }];
    const ord: Ord<{ score: number; tag: string }> = {
      cmp: (left, right) => NumberOrd.cmp(left.score, right.score),
    };
    const order: PartialOrd<{ score: number; tag: string }> = {
      partialCmp: (left, right) => NumberOrd.cmp(left.score, right.score),
    };
    expect(unwrapSome(max(of(values), ord, order)).tag).toBe("b");
    expect(unwrapSome(min(of(values), ord, order)).tag).toBe("a");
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
    const results: ResultType<number, string>[] = [{ ok: true, value: 1 }, {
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
    const results: ResultType<number, string>[] = [{ ok: true, value: 4 }, { ok: false, error: "first" }, { ok: false, error: "second" }];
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
    const set = collectBTreeSet(of([3, 1, 2, 1]), NumberOrd, NumberOrd, NumberOrd, { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "i32", identity: UNREAD_IDENTITY });
    expect(lenBTreeSet(set)).toBe(3);
    expect(collectVec(iterBTreeSet(set))).toEqual([1, 2, 3]);
  });
});

describe("a closure that panics while the runtime holds items", () => {
  const panics = () => {
    throw new Error("panicked");
  };
  it("drops the item a filter lent it, and leaves the rest to the iterator", () => {
    const dropped: number[] = [];
    const filtered = filter(of([1, 2], (value) => dropped.push(value)), (value) => value === 2 || panics());
    expect(() => filtered.next()).toThrow("panicked");
    expect(dropped).toEqual([1]);
    filtered.drop();
    expect(dropped).toEqual([1, 2]);
  });
  it("drops what a consumer that took the iterator still holds", () => {
    const dropped: number[] = [];
    expect(() => fold(of([1, 2, 3], (value) => dropped.push(value)), 0, (total, value) => value === 2 ? panics() : total + value)).toThrow("panicked");
    expect(dropped).toEqual([3]);
  });
  it("drops both compared items, the newer first, then the rest", () => {
    const dropped: number[] = [];
    const drop = (value: number) => { dropped.push(value); };
    expect(() => maxBy(of([1, 2, 3, 4], drop), (left, right) => right === 3 ? panics() : NumberOrd.cmp(left, right), drop)).toThrow("panicked");
    expect(dropped).toEqual([1, 3, 2, 4]);
  });
  it("drops the tested item, the rest, then the second collection and the first", () => {
    const dropped: number[] = [];
    const drop = (value: number) => { dropped.push(value); };
    expect(() => partition(of([0, 1, 2, 3, 4], drop), (value) => value === 3 ? panics() : value % 2 === 0, drop)).toThrow("panicked");
    expect(dropped).toEqual([3, 4, 1, 0, 2]);
  });
});

describe("the keys a method makes of its items", () => {
  it("drops a losing item's key with it, and the winner's key once the method returns", () => {
    const dropped: string[] = [];
    const largest = maxByKey(
      of([1, 3, 2]),
      (value) => ({ key: value }),
      { cmp: (left: { key: number }, right: { key: number }) => NumberOrd.cmp(left.key, right.key) },
      { partialCmp: (left: { key: number }, right: { key: number }) => NumberOrd.cmp(left.key, right.key) },
      (value) => { dropped.push(`value ${value}`); },
      (key) => { dropped.push(`key ${key.key}`); },
    );
    expect(unwrapSome(largest)).toBe(3);
    expect(dropped).toEqual(["key 1", "value 1", "key 2", "value 2", "key 3"]);
  });
});
