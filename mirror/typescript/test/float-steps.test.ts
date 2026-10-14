import { describe, expect, it } from "vitest";
import { F32, F64 } from "../src/index.ts";

describe("the next float up or down", () => {
  it("steps from either zero to the least subnormal", () => {
    expect(F64.nextUp(0)).toBe(5e-324);
    expect(F64.nextUp(-0)).toBe(5e-324);
    expect(F64.nextDown(0)).toBe(-5e-324);
    expect(F32.nextUp(0)).toBe(F32.fromBits(1));
    expect(Object.is(F64.nextUp(-5e-324), -0)).toBe(true);
  });

  it("reaches infinity past the largest value and stays there", () => {
    expect(F64.nextUp(Number.MAX_VALUE)).toBe(Infinity);
    expect(F64.nextUp(Infinity)).toBe(Infinity);
    expect(F64.nextDown(-Infinity)).toBe(-Infinity);
    expect(F32.nextUp(F32.MAX)).toBe(Infinity);
  });

  it("leaves a NaN as it is, its sign included", () => {
    const negativeNan = F64.fromBits(0xFFF8_0000_0000_0000n);
    expect(F64.toBits(F64.nextDown(negativeNan))).toBe(0xFFF8_0000_0000_0000n);
    expect(Number.isNaN(F32.nextUp(Number.NaN))).toBe(true);
  });

  it("is one step of the bits in between", () => {
    expect(F64.nextUp(1)).toBe(1 + Number.EPSILON);
    expect(F64.nextDown(1)).toBe(1 - Number.EPSILON / 2);
    expect(F32.nextUp(1)).toBe(1 + F32.EPSILON);
    expect(F64.nextUp(-1)).toBe(-1 + Number.EPSILON / 2);
  });
});
