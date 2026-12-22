import { bigI128, bigI64, bigU128, bigU64, rounded } from "../num/integer/crossing.ts";
import { hybrid, type Integer } from "../num/integer/spec.ts";
import type { Scalar } from "./island.ts";
import {
	readF32, readF64, readI16, readI32, readI64, readI8, readU16, readU32, readU64, readU8,
	type Wire, type Writer,
	writeF32, writeF64, writeI16, writeI32, writeI64, writeI8, writeU16, writeU32, writeU64, writeU8,
} from "./wire.ts";

/**
 * How one kind of value crosses to an island as itself: what the island is handed for it, and
 * what its answer is read as. A WebAssembly function takes and gives numbers and big
 * integers, so a value that is neither in the program is one of them on the way. The same
 * value crosses as bytes where it is part of something that does.
 */
export interface Codec<T> extends Wire<T> {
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

export const i8: Codec<number> = {
	plain: 1n,
	lower: (value) => value,
	lift: number,
	encode: writeI8,
	decode: readI8,
};
export const i16: Codec<number> = {
	plain: 2n,
	lower: (value) => value,
	lift: number,
	encode: writeI16,
	decode: readI16,
};
export const i32: Codec<number> = {
	plain: 4n,
	lower: (value) => value,
	lift: number,
	encode: writeI32,
	decode: readI32,
};
export const u8: Codec<number> = {
	plain: 1n,
	lower: (value) => value,
	lift: number,
	encode: writeU8,
	decode: readU8,
};
export const u16: Codec<number> = {
	plain: 2n,
	lower: (value) => value,
	lift: number,
	encode: writeU16,
	decode: readU16,
};
export const u32: Codec<number> = {
	plain: 4n,
	lower: (value) => value,
	/** WebAssembly has no unsigned type: the bits come back as a signed integer. */
	lift: (raw) => number(raw) >>> 0,
	encode: writeU32,
	decode: readU32,
};
export const i64: Codec<bigint> = {
	plain: 8n,
	lower: (value) => value,
	lift: wide,
	encode: writeI64,
	decode: readI64,
};
export const u64: Codec<bigint> = {
	plain: 8n,
	lower: (value) => value,
	lift: (raw) => BigInt.asUintN(64, wide(raw)),
	encode: writeU64,
	decode: readU64,
};
export const f32: Codec<number> = {
	plain: 4n,
	lower: (value) => value,
	lift: number,
	encode: writeF32,
	decode: readF32,
};
export const f64: Codec<number> = {
	plain: 8n,
	lower: (value) => value,
	lift: number,
	encode: writeF64,
	decode: readF64,
};

/** The low half of a 128-bit integer, and then the high half with its sign. */
function writeHalves(writer: Writer, value: bigint): undefined {
	writeU64(writer, BigInt.asUintN(64, value));
	writeU64(writer, BigInt.asUintN(64, value >> 64n));
}

/** A 128-bit integer is no one value of the machine, and crosses only as bytes. */
export const i128: Wire<bigint> = {
	plain: 16n,
	encode: writeHalves,
	decode(reader) {
		const low = readU64(reader);
		return (readI64(reader) << 64n) | low;
	},
};
export const u128: Wire<bigint> = {
	plain: 16n,
	encode: writeHalves,
	decode(reader) {
		const low = readU64(reader);
		return (readU64(reader) << 64n) | low;
	},
};

/**
 * The codec of `codec`'s integers held as numbers, where every integer is a number: each crosses
 * as the bigint `big` makes of it and comes back rounded.
 */
function numbered(codec: Codec<bigint>, big: (value: number) => bigint): Codec<number> {
	return {
		plain: codec.plain,
		lower: (value) => codec.lower(big(value)),
		lift: (raw) => rounded(codec.lift(raw)),
		encode: (writer, value) => codec.encode(writer, big(value)),
		decode: (reader) => rounded(codec.decode(reader)),
	};
}

/** The bytes of `wire`'s integers held as numbers, as `numbered` crosses them. */
function numberedWire(wire: Wire<bigint>, big: (value: number) => bigint): Wire<number> {
	return {
		plain: wire.plain,
		encode: (writer, value) => wire.encode(writer, big(value)),
		decode: (reader) => rounded(wire.decode(reader)),
	};
}

/**
 * The codec of `codec`'s integers as a program holds a pointer-sized one: an island's pointers
 * are 64 bits, as they are where its crate was analysed, so the value crosses as the 64-bit
 * integer it is, and comes back a number while it is safe.
 */
function pointerSized(codec: Codec<bigint>): Codec<Integer> {
	return {
		plain: codec.plain,
		lower: (value) => codec.lower(BigInt(value)),
		lift: (raw) => hybrid(codec.lift(raw)),
		encode: (writer, value) => codec.encode(writer, BigInt(value)),
		decode: (reader) => hybrid(codec.decode(reader)),
	};
}

export const usize: Codec<Integer> = pointerSized(u64);
export const isize: Codec<Integer> = pointerSized(i64);
export const i64Number: Codec<number> = numbered(i64, bigI64);
export const u64Number: Codec<number> = numbered(u64, bigU64);
export const i128Number: Wire<number> = numberedWire(i128, bigI128);
export const u128Number: Wire<number> = numberedWire(u128, bigU128);

export const bool: Codec<boolean> = {
	plain: 1n,
	lower: (value) => (value ? 1 : 0),
	lift: (raw) => number(raw) !== 0,
	encode(writer, value) { writeU8(writer, value ? 1 : 0); },
	decode(reader) {
		const byte = readU8(reader);
		if (byte > 1) throw new Error(`the byte ${byte} of the island's answer is not a bool`);
		return byte === 1;
	},
};

function scalarOf(value: string): number {
	const scalar = value.codePointAt(0);
	if (scalar === undefined) throw new Error("an empty string is not a char");
	return scalar;
}

/** A `char` is a string of one scalar in the program and the scalar's number in the island. */
export const char: Codec<string> = {
	plain: 4n,
	lower: scalarOf,
	lift: (raw) => String.fromCodePoint(number(raw)),
	encode(writer, value) { writeU32(writer, scalarOf(value)); },
	decode(reader) {
		const scalar = readU32(reader);
		if (scalar > 0x10FFFF || (scalar >= 0xD800 && scalar <= 0xDFFF)) {
			throw new Error(`0x${scalar.toString(16)} in the island's answer is not a char`);
		}
		return String.fromCodePoint(scalar);
	},
};
