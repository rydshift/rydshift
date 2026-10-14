import { describe, expect, it } from "vitest";
import { Char, ToLowercase } from "../src/index.ts";
import { Formatter, toString } from "../src/fmt/fmt.ts";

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
});
