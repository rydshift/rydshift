import { describe, expect, it } from "vitest";
import { Char, SliceMut } from "../src/index.ts";

describe("a character encoded as UTF-8 into a buffer", () => {
  it("writes its bytes at the start and is the text they are", () => {
    const buffer = [9, 9, 9, 9];
    const text = Char.encodeUtf8("é", buffer);
    expect(buffer).toEqual([0xc3, 0xa9, 9, 9]);
    expect(text.v).toBe("é");
    expect(Char.encodeUtf8("😀", buffer).v).toBe("😀");
    expect(buffer).toEqual([0xf0, 0x9f, 0x98, 0x80]);
  });

  it("writes into the window of a buffer it is lent", () => {
    const buffer = [0, 0, 0, 0, 0];
    const text = Char.encodeUtf8("a", new SliceMut(buffer, 2, 5));
    expect(buffer).toEqual([0, 0, 0x61, 0, 0]);
    expect(text.v).toBe("a");
  });

  it("writes through what it gives to the buffer", () => {
    const buffer = [0, 0, 0];
    const text = Char.encodeUtf8("q", buffer);
    text.v = "Q";
    expect(buffer).toEqual([0x51, 0, 0]);
    expect(text.v).toBe("Q");
  });

  it("panics as Rust does where the buffer is too short", () => {
    expect(() => Char.encodeUtf8("ß", [0])).toThrow(
      "encode_utf8: need 2 bytes to encode U+00DF but buffer has just 1",
    );
    expect(() => Char.encodeUtf8("\u{10ffff}", [])).toThrow(
      "encode_utf8: need 4 bytes to encode U+10FFFF but buffer has just 0",
    );
  });
});
