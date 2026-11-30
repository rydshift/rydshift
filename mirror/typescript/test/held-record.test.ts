import { describe, expect, it } from "vitest";
import { callable, heldBy, heldRecord } from "../src/lang/closure.ts";
import { ref } from "../src/lang/ref.ts";
import { err, ok } from "../src/result/result.ts";
import type { ResultType } from "../src/result/index.ts";

interface Counter {
  readonly count: number;
}

const made = (counter: Counter) => callable((): number => counter.count, counter);

describe("the record of another trait of a value the program holds as a function", () => {
  const record = {
    count: (counter: Counter): number => counter.count,
    fresh: (): Counter => ({ count: 1 }),
    parsed: (text: string): ResultType<Counter, string> => (text === "" ? err("empty") : ok({ count: text.length })),
    some: (wanted: boolean): Counter | null => (wanted ? { count: 2 } : null),
    pairs: (): [Counter, number][] => [[{ count: 4 }, 4], [{ count: 5 }, 5]],
    failed: (): ResultType<number, Counter> => err({ count: 6 }),
    total: (counters: Counter[]): number => counters.reduce((sum, counter) => sum + counter.count, 0),
  };
  const held = heldRecord(record, (value: unknown) => {
    const counter = { count: Number(Reflect.get(Object(value), "count")) };
    return made(counter);
  }, {
    fresh: "held",
    parsed: { result: ["held", null] },
    some: { some: "held" },
    pairs: { each: { parts: ["held", null] } },
    failed: { result: [null, "held"] },
  });

  it("reads the value the function holds", () => {
    expect(Reflect.apply(held.count, held, [made({ count: 7 })])).toBe(7);
  });

  it("makes the function of a value it makes", () => {
    const fresh: unknown = held.fresh();
    expect(typeof fresh).toBe("function");
    expect(heldBy(fresh)).toEqual({ count: 1 });
  });

  it("makes the function of the value a fallible conversion gives in its Ok, and leaves its Err", () => {
    const parsed: unknown = held.parsed("abc");
    const value: unknown = Reflect.get(Object(parsed), "value");
    expect(Reflect.get(Object(parsed), "ok")).toBe(true);
    expect(typeof value).toBe("function");
    expect(heldBy(value)).toEqual({ count: 3 });
    expect(held.parsed("")).toEqual({ ok: false, error: "empty" });
  });

  it("makes the function of the value an Option gives where it gives one", () => {
    expect(heldBy(held.some(true))).toEqual({ count: 2 });
    expect(held.some(false)).toBeNull();
  });

  it("makes the function of each value in the parts of the elements of an array", () => {
    const pairs = held.pairs();
    expect(pairs.map(([counter, count]) => [typeof counter, count])).toEqual([["function", 4], ["function", 5]]);
    expect(pairs.map(([counter]) => heldBy(counter))).toEqual([{ count: 4 }, { count: 5 }]);
  });

  it("makes the function of the value an Err holds", () => {
    const failed: unknown = held.failed();
    expect(heldBy(Reflect.get(Object(failed), "error"))).toEqual({ count: 6 });
  });

  it("reads the values the functions in an array it is handed hold", () => {
    expect(Reflect.apply(held.total, held, [[made({ count: 1 }), made({ count: 2 })]])).toBe(3);
  });

  it("writes back what the impl leaves in a vector and a borrowed option it is lent", () => {
    const lending = {
      grown: (counters: Counter[]): void => {
        counters.push({ count: counters.length + 10 });
      },
      taken: (slot: { v: Counter | null }): void => {
        slot.v = slot.v === null ? { count: 9 } : null;
      },
    };
    const lendingHeld = heldRecord(lending, (value: unknown) => made({ count: Number(Reflect.get(Object(value), "count")) }), {}, {
      grown: [{ each: "held" }],
      taken: [{ some: "held" }],
    });
    const counters: unknown[] = [made({ count: 1 })];
    Reflect.apply(lendingHeld.grown, lendingHeld, [counters]);
    expect(counters.map((counter) => heldBy(counter))).toEqual([{ count: 1 }, { count: 11 }]);
    const emptySlot: { v: unknown } = { v: null };
    const slot = ref<unknown>(() => emptySlot.v, (written: unknown) => {
      emptySlot.v = written;
    });
    Reflect.apply(lendingHeld.taken, lendingHeld, [slot]);
    expect(heldBy(emptySlot.v)).toEqual({ count: 9 });
    Reflect.apply(lendingHeld.taken, lendingHeld, [slot]);
    expect(emptySlot.v).toBeNull();
  });
});
