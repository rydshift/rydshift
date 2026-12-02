import { describe, expect, it } from "vitest";
import { RustString, Str } from "../src/index.ts";
import { RustPanic } from "../src/lang/panic.ts";
import { RustString as RustStringObject } from "../src/string/rust-string.ts";

describe("text spliced in place, and boxed", () => {
  const range = (start: number | null, end: number | null, inclusive = false) => ({
    start,
    end,
    inclusive,
    exhausted: false,
  });

  function panicMessage(run: () => unknown): string {
    try {
      run();
    } catch (error) {
      if (error instanceof RustPanic) return error.message;
      throw error;
    }
    return "no panic";
  }

  it("replaces a range of a string with text of any length", () => {
    expect(Str.replaceRange("α is alpha", range(null, 2), "A")).toBe("A is alpha");
    expect(Str.replaceRange("abc", range(1, 2, true), "")).toBe("a");
    expect(Str.replaceRange("abc", range(3, null), "!")).toBe("abc!");
    expect(Str.replaceRange("ab", range(1, 1), "-")).toBe("a-b");
    expect(Str.replaceRange("ab", range(null, null), "")).toBe("");
  });

  it("grows a string's capacity as reserving the growth does, and keeps it when it shrinks", () => {
    const grown = RustString.replaceRange(new RustStringObject("ab", 2, 2), range(1, 1), "-inserted-");
    expect(grown).toStrictEqual(new RustStringObject("a-inserted-b", 12, 12));
    const shrunk = RustString.replaceRange(grown, range(1, 11), "");
    expect(shrunk).toStrictEqual(new RustStringObject("ab", 2, 12));
  });

  it("checks the range, then that each end is a character boundary", () => {
    expect(panicMessage(() => Str.replaceRange("aβc", range(2, 3), "b"))).toBe(
      "start of range should be a character boundary",
    );
    expect(panicMessage(() => Str.replaceRange("aβc", range(0, 2), "b"))).toBe(
      "end of range should be a character boundary",
    );
    expect(panicMessage(() => Str.replaceRange("abc", range(1, 4), "b"))).toBe(
      "range end index 4 out of range for slice of length 3",
    );
    expect(panicMessage(() => Str.replaceRange("abc", range(2, 1), "b"))).toBe(
      "slice index starts at 2 but ends at 1",
    );
  });

  it("boxes a string as the text it holds, and unboxes it with room for exactly that", () => {
    expect(Str.intoBoxedStr("boxed")).toBe("boxed");
    expect(Str.intoString("boxed")).toBe("boxed");
    expect(RustString.intoString("boxed")).toStrictEqual(new RustStringObject("boxed", 5, 5));
  });
});
