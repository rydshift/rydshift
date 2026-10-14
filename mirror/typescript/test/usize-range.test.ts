import { describe, expect, it } from "vitest";
import { Usize } from "../src/index.ts";
import { RustPanic } from "../src/lang/panic.ts";

const SAFE = Number.MAX_SAFE_INTEGER;
const UNREPRESENTABLE = "rydshift: usize value exceeds the exact range of a JavaScript number";

describe("a usize past the exact range of a number", () => {
  it("is no overflow: arithmetic that reaches it stops the program", () => {
    expect(() => Usize.checkedAdd(SAFE, 1)).toThrow(RustPanic);
    expect(() => Usize.checkedAdd(SAFE, 1)).toThrow(UNREPRESENTABLE);
    expect(() => Usize.add(SAFE, 2)).toThrow(UNREPRESENTABLE);
    expect(() => Usize.checkedMul(2 ** 30, 2 ** 30)).toThrow(UNREPRESENTABLE);
    expect(() => Usize.mul(2 ** 27, 2 ** 27)).toThrow(UNREPRESENTABLE);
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
});
