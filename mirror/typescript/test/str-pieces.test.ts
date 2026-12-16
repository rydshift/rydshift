import { describe, expect, it } from "vitest";
import { Str, Vec } from "../src/index.ts";
import { numericRange } from "../src/ops/range.ts";
import { ref } from "../src/lang/ref.ts";

describe("a slice of one value, and the text characters have left", () => {
  it("makes a slice of the value a borrow reaches", () => {
    const value = { id: 1 };
    const slice = Vec.fromRef(value);
    expect(slice).toHaveLength(1);
    expect(slice[0]).toBe(value);
  });

  it("gives the characters a Chars has left, from either end", () => {
    const characters = Str.chars("aé😀z");
    expect(Str.charsAsStr(characters)).toBe("aé😀z");
    characters.next();
    characters.nextBack();
    expect(Str.charsAsStr(characters)).toBe("é😀");
    characters.next();
    characters.next();
    expect(Str.charsAsStr(characters)).toBe("");
  });

  it("lends the text get_mut selects, whose writes reach the text it was lent from", () => {
    let text = "café au lait";
    const lent = ref(() => text, (written: string) => {
      text = written;
    });
    const part = Str.getRangeMut(lent, numericRange(0, 3));
    expect(part?.v).toBe("caf");
    if (part !== null) part.v = "CAF";
    expect(text).toBe("CAFé au lait");
    expect(Str.getRangeMut(lent, numericRange(0, 4))).toBeNull();
    expect(Str.getRangeMut(lent, numericRange(0, 20))).toBeNull();
  });
});
