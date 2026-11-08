import { describe, expect, it } from "vitest";
import { Atomic, AtomicOrdering, Range, Usize, Vec } from "../src/index.ts";

const SAFE = Number.MAX_SAFE_INTEGER;

describe("a usize past the exact range of a number", () => {
  it("is represented exactly as a bigint", () => {
    expect(Usize.checkedAdd(SAFE, 1)).toBe(9_007_199_254_740_992n);
    expect(Usize.add(SAFE, 2)).toBe(9_007_199_254_740_993n);
    expect(Usize.checkedMul(2 ** 30, 2 ** 30)).toBe(1_152_921_504_606_846_976n);
    expect(Usize.mul(2 ** 27, 2 ** 27)).toBe(18_014_398_509_481_984n);
  });

  it("overflows where Rust's does", () => {
    expect(Usize.checkedAdd(Usize.MAX, 1)).toBeNull();
    expect(Usize.checkedSub(0, 1)).toBeNull();
    expect(Usize.checkedMul(Usize.MAX, 2)).toBeNull();
    expect(() => Usize.sub(0, 1)).toThrow("attempt to subtract with overflow");
  });

  it("is exact below it", () => {
    expect(Usize.checkedAdd(SAFE - 1, 1)).toBe(SAFE);
    expect(Usize.checkedMul(2 ** 26, 2 ** 26)).toBe(2 ** 52);
  });

  it("uses one canonical representation for each value", () => {
    expect(Usize.sub(9_007_199_254_740_992n, 1)).toBe(SAFE);
    expect(Usize.wrappingAdd(Usize.MAX, 1)).toBe(0);
  });

  it("crosses the safe boundary in ranges and atomics", () => {
    expect([...Range.new<number | bigint>(SAFE, 9_007_199_254_740_994n)]).toEqual([
      SAFE,
      9_007_199_254_740_992n,
      9_007_199_254_740_993n,
    ]);
    const atomic = Atomic.new(9_007_199_254_740_993n, Usize);
    expect(Atomic.fetchAdd(atomic, 2, AtomicOrdering.Relaxed)).toBe(9_007_199_254_740_993n);
    expect(Atomic.load(atomic, AtomicOrdering.Relaxed)).toBe(9_007_199_254_740_995n);
  });

  it("reports a bigint index exactly", () => {
    expect(() => Vec.index([7], 9_007_199_254_740_993n)).toThrow(
      "index out of bounds: the len is 1 but the index is 9007199254740993",
    );
  });
});
