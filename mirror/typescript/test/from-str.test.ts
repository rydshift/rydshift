import { describe, expect, it } from "vitest";
import { Bool, Char, F64, I32, Never, Str, U8 } from "../src/index.ts";

describe("FromStr records, as generic code is handed them", () => {
  it("parses each standard type as its own parse does", () => {
    expect(I32.FromStr.fromStr("-42")).toEqual({ ok: true, value: -42 });
    expect(U8.FromStr.fromStr("300").ok).toBe(false);
    expect(F64.FromStr.fromStr("2.5")).toEqual({ ok: true, value: 2.5 });
    expect(Bool.FromStr.fromStr("true")).toEqual({ ok: true, value: true });
    expect(Bool.FromStr.fromStr("yes").ok).toBe(false);
    expect(Char.FromStr.fromStr("é")).toEqual({ ok: true, value: "é" });
    expect(Char.FromStr.fromStr("ab").ok).toBe(false);
    expect(Str.FromStr.fromStr("any text")).toEqual({ ok: true, value: "any text" });
  });

  it("has records of the never type, for what cannot fail", () => {
    expect(typeof Never.Debug.fmt).toBe("function");
  });
});
