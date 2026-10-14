import type { Scalar } from "./island.ts";

/**
 * How one kind of value crosses to an island: what the island is handed for it, and what its
 * answer is read as. A WebAssembly function takes and gives numbers and big integers, so a
 * value that is neither in the program is one of them on the way.
 */
export interface Codec<T> {
	lower(value: T): Scalar;
	lift(raw: unknown): T;
}

function number(raw: unknown): number {
	if (typeof raw !== "number") throw new Error(`the island gave ${typeof raw} where a number crosses`);
	return raw;
}

function wide(raw: unknown): bigint {
	if (typeof raw !== "bigint") throw new Error(`the island gave ${typeof raw} where a 64-bit integer crosses`);
	return raw;
}

/** An integer that fits a WebAssembly `i32` as it is. */
const narrow: Codec<number> = { lower: (value) => value, lift: number };

export const i8: Codec<number> = narrow;
export const i16: Codec<number> = narrow;
export const i32: Codec<number> = narrow;
export const u8: Codec<number> = narrow;
export const u16: Codec<number> = narrow;
/** WebAssembly has no unsigned type: the bits come back as a signed integer. */
export const u32: Codec<number> = { lower: (value) => value, lift: (raw) => number(raw) >>> 0 };
export const i64: Codec<bigint> = { lower: (value) => value, lift: wide };
export const u64: Codec<bigint> = { lower: (value) => value, lift: (raw) => BigInt.asUintN(64, wide(raw)) };
export const f32: Codec<number> = narrow;
export const f64: Codec<number> = narrow;
export const bool: Codec<boolean> = { lower: (value) => (value ? 1 : 0), lift: (raw) => number(raw) !== 0 };
/** A `char` is a string of one scalar in the program and the scalar's number in the island. */
export const char: Codec<string> = {
	lower(value) {
		const scalar = value.codePointAt(0);
		if (scalar === undefined) throw new Error("an empty string is not a char");
		return scalar;
	},
	lift: (raw) => String.fromCodePoint(number(raw)),
};
