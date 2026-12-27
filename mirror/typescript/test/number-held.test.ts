import { describe, expect, it } from "vitest";
import { i128Number, i64Number, u128Number, u64Number } from "../src/island/codec.ts";
import { finish, Reader, Writer, written } from "../src/island/wire.ts";
import { RustPanic } from "../src/lang/panic.ts";
import { bigI128, bigI64, bigU128, bigU64, rounded } from "../src/num/integer/crossing.ts";
import { I64Number, Isize, IsizeNumber, U128Number, U64, U64Number, Usize, UsizeNumber } from "../src/num/integer/index.ts";

describe("an integer of 64 or 128 bits a program holds as a number", () => {
	it("crosses into the runtime exactly, each maximum from the power of two that stands in for it", () => {
		expect(bigU64(9_007_199_254_740_991)).toBe(9_007_199_254_740_991n);
		expect(bigU64(2 ** 64)).toBe(18446744073709551615n);
		expect(bigI64(2 ** 63)).toBe(9223372036854775807n);
		expect(bigI64(-(2 ** 63))).toBe(-9223372036854775808n);
		expect(bigU128(2 ** 128)).toBe((1n << 128n) - 1n);
		expect(bigI128(-5)).toBe(-5n);
	});

	it("comes back rounded past 2^53, each maximum to its stand-in", () => {
		expect(rounded(9_007_199_254_740_991n)).toBe(9_007_199_254_740_991);
		expect(rounded(18446744073709551615n)).toBe(2 ** 64);
		expect(rounded(9_007_199_254_740_993n)).toBe(9_007_199_254_740_992);
		expect(rounded(Usize.cast(-1, "isize"))).toBe(2 ** 64);
		expect(rounded(Isize.cast(2 ** 64, "usize"))).toBe(-1);
	});

	it("reads a pointer-sized one's stand-in as the maximum", () => {
		expect(Usize.toString(2 ** 64)).toBe("18446744073709551615");
		expect(Usize.wrappingAdd(2 ** 64, 1)).toBe(0);
		expect(Isize.toString(2 ** 63)).toBe("9223372036854775807");
	});

	it("is a number whatever a pointer-sized one's method gives", () => {
		expect(UsizeNumber.MAX).toBe(2 ** 64);
		expect(UsizeNumber.wrappingAdd(UsizeNumber.MAX, 1)).toBe(0);
		expect(UsizeNumber.checkedSub(7, 8)).toBe(null);
		expect(IsizeNumber.wrappingNeg(IsizeNumber.MIN)).toBe(IsizeNumber.MIN);
	});

	it("has its bounds as the powers of two nearest them, which its functions read exactly", () => {
		expect(U64Number.MAX).toBe(2 ** 64);
		expect(I64Number.MIN).toBe(-(2 ** 63));
		expect(U128Number.MAX).toBe(2 ** 128);
		expect(U64Number.wrappingAdd(U64Number.MAX, 1)).toBe(0);
		expect(U64Number.checkedAdd(U64Number.MAX, 1)).toBe(null);
		expect(U64Number.cast(-1, "i32")).toBe(U64Number.MAX);
		expect(U64.cast(U64Number.MAX, "u64")).toBe(18446744073709551615n);
	});

	it("is exact up to 2^53 and panics past it, as `usize` is", () => {
		expect(U64Number.mul(3_000_000, 3_000_000)).toBe(9_000_000_000_000);
		expect(() => U64Number.mul(2 ** 40, 2 ** 20)).toThrow(RustPanic);
	});

	it("crosses to an island as the bigint the island takes, and comes back a number", () => {
		expect(u64Number.lower(2 ** 64)).toBe(18446744073709551615n);
		expect(u64Number.lift(-1n)).toBe(2 ** 64);
		expect(i64Number.lift(-7n)).toBe(-7);
		for (const [wire, value] of [[u128Number, 123_456_789_012] as const, [i128Number, -42] as const]) {
			const writer = new Writer();
			wire.encode(writer, value);
			const reader = new Reader(written(writer));
			expect(wire.decode(reader)).toBe(value);
			finish(reader);
		}
	});
});
