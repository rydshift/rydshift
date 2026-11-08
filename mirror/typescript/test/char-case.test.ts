import { describe, expect, it } from "vitest";
import { Char, Str, ToLowercase, ToUppercase } from "../src/index.ts";
import { Formatter, toString } from "../src/fmt/fmt.ts";
import { shown } from "../src/fmt/text.ts";

function displayed(value: ReturnType<typeof Char.toLowercase>): string {
  const formatter = new Formatter();
  ToLowercase.Display.fmt(value, formatter);
  return toString(formatter);
}

describe("a character's case mapping", () => {
  it("is every character the case maps to", () => {
    expect([...Char.toUppercase("ß")]).toEqual(["S", "S"]);
    expect([...Char.toLowercase("İ")]).toEqual(["i", "̇"]);
  });

  it("writes what it has left, from either end, without being stepped", () => {
    const mapping = Char.toUppercase("ﬃ");
    expect(displayed(mapping)).toBe("FFI");
    expect(mapping.next()).toBe("F");
    expect(mapping.nextBack()).toBe("I");
    expect(displayed(mapping)).toBe("F");
    expect(mapping.len()).toBe(1);
  });

  it("debugs the remaining iterator state as Rust does", () => {
    expect(shown(Char.toUppercase("ß"), ToUppercase.Debug.fmt)).toBe("ToUppercase(CaseMappingIter(IntoIter(['S', 'S'])))");
    expect(shown(Char.toLowercase("İ"), ToLowercase.Debug.fmt)).toBe("ToLowercase(CaseMappingIter(IntoIter(['i', '\\u{307}'])))");
  });
});

describe("the Unicode the runtime knows", () => {
  it("is the standard library's, not JavaScript's built-in", () => {
    // Unicode 17 gave U+0277 an uppercase, and made U+0558 alphabetic.
    expect([...Char.toUppercase("\u0277")]).toEqual(["\ua7dd"]);
    expect(Char.isAlphabetic("\u0558")).toBe(true);
    expect(Char.isControl("\u009f")).toBe(true);
    expect(Char.isControl("\u00a0")).toBe(false);
  });

  it("lowercases a capital sigma to a final one where it ends a word", () => {
    expect(Str.toLowercase("\u03a3")).toBe("\u03c3");
    expect(Str.toLowercase("A\u03a3")).toBe("a\u03c2");
    expect(Str.toLowercase("A\u03a3B")).toBe("a\u03c3b");
    // An apostrophe is skipped on either side.
    expect(Str.toLowercase("A'\u03a3'")).toBe("a'\u03c2'");
    expect(Str.toLowercase("A\u03a3'B")).toBe("a\u03c3'b");
    expect(Str.toUppercase("stra\u00dfe")).toBe("STRASSE");
  });

  it("reads only a sigma's neighbours, so many sigmas take no longer than as many letters", () => {
    const sigmas = "\u03a3".repeat(200_000);
    const started = performance.now();
    const lowered = Str.toLowercase(sigmas);
    expect(performance.now() - started).toBeLessThan(2_000);
    expect(lowered.endsWith("\u03c3\u03c2")).toBe(true);
    expect(lowered.startsWith("\u03c3\u03c3")).toBe(true);
  });
});
