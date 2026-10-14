import { describe, expect, it } from "vitest";
import { bool, char, f32, f64, i16, i32, i64, i8, u16, u32, u64, u8 } from "../src/island/codec.ts";

describe("what crosses to an island as one value", () => {
	it("is itself for an integer that fits the machine's own", () => {
		for (const codec of [i8, i16, i32, u8, u16]) {
			for (const value of [0, 1, 127, 255]) {
				expect(codec.lower(value)).toBe(value);
				expect(codec.lift(value)).toBe(value);
			}
		}
		expect(i32.lift(-2147483648)).toBe(-2147483648);
		expect(i8.lift(-128)).toBe(-128);
	});

	it("is unsigned again on the way back when the type is", () => {
		// The island hands an unsigned 32-bit integer back as the same bits, signed.
		expect(u32.lift(-1)).toBe(4294967295);
		expect(u32.lift(-2147483648)).toBe(2147483648);
		expect(u32.lift(7)).toBe(7);
		expect(u32.lower(4294967295)).toBe(4294967295);
		expect(u64.lift(-1n)).toBe(18446744073709551615n);
		expect(u64.lift(-(2n ** 63n))).toBe(2n ** 63n);
		expect(u64.lift(7n)).toBe(7n);
		expect(u64.lower(18446744073709551615n)).toBe(18446744073709551615n);
	});

	it("is a big integer at 64 bits, signed as it is", () => {
		expect(i64.lower(-(2n ** 63n))).toBe(-(2n ** 63n));
		expect(i64.lift(-(2n ** 63n))).toBe(-(2n ** 63n));
		expect(i64.lift(2n ** 63n - 1n)).toBe(2n ** 63n - 1n);
	});

	it("is a number for a float, whatever the number", () => {
		for (const codec of [f32, f64]) {
			expect(codec.lift(1.5)).toBe(1.5);
			expect(Object.is(codec.lift(-0), -0)).toBe(true);
			expect(codec.lift(Infinity)).toBe(Infinity);
			expect(codec.lift(NaN)).toBeNaN();
			expect(Object.is(codec.lower(-0), -0)).toBe(true);
		}
	});

	it("is one or zero for a bool", () => {
		expect(bool.lower(true)).toBe(1);
		expect(bool.lower(false)).toBe(0);
		expect(bool.lift(1)).toBe(true);
		expect(bool.lift(0)).toBe(false);
	});

	it("is its scalar for a char, whether or not the scalar fits sixteen bits", () => {
		expect(char.lower("a")).toBe(0x61);
		expect(char.lower("\u{E9}")).toBe(0xE9);
		expect(char.lower("\u{1F600}")).toBe(0x1F600);
		expect(char.lower("\0")).toBe(0);
		expect(char.lift(0x61)).toBe("a");
		expect(char.lift(0x1F600)).toBe("\u{1F600}");
		expect(char.lift(0x10FFFF)).toBe("\u{10FFFF}");
		expect(char.lift(0)).toBe("\0");
	});

	it("is refused when it is not what the type crosses as", () => {
		expect(() => char.lower("")).toThrow("an empty string is not a char");
		expect(() => i32.lift(7n)).toThrow("the island gave bigint where a number crosses");
		expect(() => u32.lift(undefined)).toThrow("the island gave undefined where a number crosses");
		expect(() => bool.lift("yes")).toThrow("the island gave string where a number crosses");
		expect(() => char.lift(7n)).toThrow("the island gave bigint where a number crosses");
		expect(() => i64.lift(7)).toThrow("the island gave number where a 64-bit integer crosses");
		expect(() => u64.lift(undefined)).toThrow("the island gave undefined where a 64-bit integer crosses");
	});
});
