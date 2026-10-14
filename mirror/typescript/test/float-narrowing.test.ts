import { describe, expect, it } from "vitest";
import { F32, F64 } from "../src/index.ts";

/** The value `F32.fromStr` reads, or a failure to read one. */
function readF32(text: string): number {
  const read = F32.fromStr(text);
  if (!read.ok) throw new Error(`\`${text}\` did not read as an f32`);
  return read.value;
}

const MAX_F32 = 3.4028234663852886e38;

describe("a value narrowed to f32", () => {
  it("rounds once from an integer of 64 bits or more", () => {
    // Just past the halfway point between two f32s, which an f64 rounds onto.
    expect(F32.fromBigInt((1n << 60n) + (1n << 36n) + 1n)).toBe(2 ** 60 + 2 ** 37);
    expect(F32.fromBigInt(-((1n << 60n) + (1n << 36n) + 1n))).toBe(-(2 ** 60 + 2 ** 37));
    expect(F32.fromBigInt((1n << 60n) + (1n << 36n) - 1n)).toBe(2 ** 60);
    // Exactly halfway, which rounds to even.
    expect(F32.fromBigInt((1n << 60n) + (1n << 36n))).toBe(2 ** 60);
    expect(F32.fromBigInt((1n << 100n) + (1n << 76n) + 1n)).toBe(2 ** 100 + 2 ** 77);
    expect(F32.fromBigInt(16_777_217n)).toBe(16_777_216);
  });

  it("overflows only from halfway past its largest value", () => {
    const overflow = (1n << 128n) - (1n << 103n);
    expect(F32.fromBigInt(overflow - 1n)).toBe(MAX_F32);
    expect(F32.fromBigInt(overflow)).toBe(Infinity);
    expect(F32.fromBigInt(-(overflow - 1n))).toBe(-MAX_F32);
  });

  it("rounds once from text", () => {
    expect(readF32("1.000000059604644775390625001")).toBe(1.0000001192092896);
    expect(readF32("-1.000000059604644775390625001")).toBe(-1.0000001192092896);
    expect(readF32("1.000000059604644775390625")).toBe(1);
    expect(readF32("1.000000059604644775390624999")).toBe(1);
    expect(readF32("340282356779733661637539395458142568447.9")).toBe(MAX_F32);
    expect(readF32("340282356779733661637539395458142568448")).toBe(Infinity);
    expect(readF32("1e-46")).toBe(0);
  });

  it("is an f64 as it is", () => {
    expect(F64.fromBigInt((1n << 60n) + (1n << 36n) + 1n)).toBe(Number((1n << 60n) + (1n << 36n) + 1n));
  });
});
