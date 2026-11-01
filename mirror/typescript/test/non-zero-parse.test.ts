import { describe, expect, it } from "vitest";
import { I8, ParseIntError, U64, U8 } from "../src/index.ts";

describe("the FromStr of a NonZero", () => {
  it("parses what its integer parses but a zero", () => {
    const record = ParseIntError.refusingZero(U8.FromStr);
    expect(record.fromStr("+42")).toEqual({ ok: true, value: 42 });
    expect(ParseIntError.refusingZero(I8.FromStr).fromStr("-128")).toEqual({ ok: true, value: -128 });
    expect(ParseIntError.refusingZero(U64.FromStr).fromStr("18446744073709551615"))
      .toEqual({ ok: true, value: 18446744073709551615n });
  });

  it("reports a zero as the Zero kind, written as Rust writes it", () => {
    for (const text of ["0", "+0", "000"]) {
      const parsed = ParseIntError.refusingZero(U8.FromStr).fromStr(text);
      expect(parsed.ok).toBe(false);
      if (!parsed.ok) {
        expect(parsed.error.kind).toBe("Zero");
        expect(parsed.error.message).toBe("number would be zero for non-zero type");
      }
    }
    const wide = ParseIntError.refusingZero(U64.FromStr).fromStr("0");
    expect(!wide.ok && wide.error.kind).toBe("Zero");
  });

  it("reports what its integer's parse reports before it reads a value", () => {
    const record = ParseIntError.refusingZero(U8.FromStr);
    const kinds = ["", "-0", "256", "0x1"].map((text) => {
      const parsed = record.fromStr(text);
      return parsed.ok ? null : parsed.error.kind;
    });
    expect(kinds).toEqual(["Empty", "InvalidDigit", "PosOverflow", "InvalidDigit"]);
  });
});
