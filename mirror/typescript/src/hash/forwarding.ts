import { Hasher } from "./hash.ts";
import type { Slice } from "../vec/indexing.ts";

/** How the program holds an `isize` or a `usize`, made from its 64 bits. */
export interface PointerSized<P> {
	unsigned(bits: bigint): P;
	signed(bits: bigint): P;
}

/** As numbers, which hold a value up to 2^53 exactly, and `usize::MAX` as 2^64. */
export const NUMBERS: PointerSized<number> = {
	unsigned: (bits) => Number(bits),
	signed: (bits) => Number(BigInt.asIntN(64, bits)),
};

/** As bigints, for a build whose `integers` decision is `bigint`. */
export const BIGINTS: PointerSized<bigint> = {
	unsigned: (bits) => bits,
	signed: (bits) => BigInt.asIntN(64, bits),
};

/** As canonical numbers while safe, and bigints otherwise. */
export const HYBRIDS: PointerSized<number | bigint> = {
	unsigned: (bits) => bits <= BigInt(Number.MAX_SAFE_INTEGER) ? Number(bits) : bits,
	signed: (bits) => {
		const signed = BigInt.asIntN(64, bits);
		return signed >= BigInt(Number.MIN_SAFE_INTEGER) &&
				signed <= BigInt(Number.MAX_SAFE_INTEGER)
			? Number(signed)
			: signed;
	},
};

/**
 * The record of a program's own `Hasher`: the methods its impl writes, each taking the hasher
 * first. Each it leaves out is Rust's default. `P` is how the program holds an `isize` or a
 * `usize`.
 */
export interface HasherRecord<T, P extends number | bigint = number> {
	write(target: T, bytes: Slice<number>): undefined;
	finish(target: T): bigint;
	writeU8?(target: T, value: number): undefined;
	writeU16?(target: T, value: number): undefined;
	writeU32?(target: T, value: number): undefined;
	writeU64?(target: T, value: bigint): undefined;
	writeU128?(target: T, value: bigint): undefined;
	writeUsize?(target: T, value: P): undefined;
	writeI8?(target: T, value: number): undefined;
	writeI16?(target: T, value: number): undefined;
	writeI32?(target: T, value: number): undefined;
	writeI64?(target: T, value: bigint): undefined;
	writeI128?(target: T, value: bigint): undefined;
	writeIsize?(target: T, value: P): undefined;
	writeLengthPrefix?(target: T, length: P): undefined;
	writeStr?(target: T, value: string): undefined;
}

/** A program's own hasher, where the runtime hashes into one: each call is its impl's method or Rust's default. */
class ForwardingHasher<T, P extends number | bigint> extends Hasher {
	constructor(
		readonly target: T,
		readonly record: HasherRecord<T, P>,
		readonly pointer: PointerSized<P>,
	) {
		super();
	}

	write(bytes: Slice<number>): undefined {
		return this.record.write(this.target, bytes);
	}

	finish(): bigint {
		return this.record.finish(this.target);
	}

	override writeU8(value: number): undefined {
		return this.record.writeU8 ? this.record.writeU8(this.target, value) : super.writeU8(value);
	}

	override writeU16(value: number): undefined {
		return this.record.writeU16 ? this.record.writeU16(this.target, value) : super.writeU16(value);
	}

	override writeU32(value: number): undefined {
		return this.record.writeU32 ? this.record.writeU32(this.target, value) : super.writeU32(value);
	}

	override writeU64(value: bigint): undefined {
		return this.record.writeU64 ? this.record.writeU64(this.target, value) : super.writeU64(value);
	}

	override writeU128(value: bigint): undefined {
		return this.record.writeU128 ? this.record.writeU128(this.target, value) : super.writeU128(value);
	}

	override writeUsize(value: number | bigint): undefined {
		return this.record.writeUsize
			? this.record.writeUsize(
				this.target,
				this.pointer.unsigned(BigInt.asUintN(64, BigInt(value))),
			)
			: super.writeUsize(value);
	}

	override writeI8(value: number): undefined {
		return this.record.writeI8 ? this.record.writeI8(this.target, value) : super.writeI8(value);
	}

	override writeI16(value: number): undefined {
		return this.record.writeI16 ? this.record.writeI16(this.target, value) : super.writeI16(value);
	}

	override writeI32(value: number): undefined {
		return this.record.writeI32 ? this.record.writeI32(this.target, value) : super.writeI32(value);
	}

	override writeI64(value: bigint): undefined {
		return this.record.writeI64 ? this.record.writeI64(this.target, value) : super.writeI64(value);
	}

	override writeI128(value: bigint): undefined {
		return this.record.writeI128 ? this.record.writeI128(this.target, value) : super.writeI128(value);
	}

	override writeIsize(value: number | bigint): undefined {
		return this.record.writeIsize
			? this.record.writeIsize(
				this.target,
				this.pointer.signed(BigInt.asUintN(64, BigInt(value))),
			)
			: super.writeIsize(value);
	}

	override writeLengthPrefix(length: number): undefined {
		return this.record.writeLengthPrefix
			? this.record.writeLengthPrefix(
				this.target,
				this.pointer.unsigned(BigInt(length)),
			)
			: super.writeLengthPrefix(length);
	}

	override writeStr(value: string): undefined {
		return this.record.writeStr ? this.record.writeStr(this.target, value) : super.writeStr(value);
	}

	/** An `isize` or a length written as a `usize` reaches the impl's `write_usize` as the program holds it. */
	protected override usizeBits(bits: bigint): undefined {
		return this.record.writeUsize ? this.record.writeUsize(this.target, this.pointer.unsigned(bits)) : super.usizeBits(bits);
	}
}

/** The program's value inside a runtime hasher, or an unwrapped value unchanged. */
export function original<T>(value: Hasher): T;
export function original<T>(value: T | ForwardingHasher<T, number | bigint>): T;
export function original<T>(value: T | Hasher): T | unknown {
	return value instanceof ForwardingHasher ? value.target : value;
}

/**
 * `target`, a hasher of the program's, as the runtime's: what its impl's `record` writes, it
 * writes, handing it an `isize` or a `usize` as `pointer` says the program holds one.
 */
export function of<T>(target: T, record: HasherRecord<T>): Hasher {
	return new ForwardingHasher(target, record, NUMBERS);
}

/** `of`, for the default exact pointer-sized integer representation. */
export function ofHybrid<T>(
	target: T,
	record: HasherRecord<T, number | bigint>,
): Hasher {
	return new ForwardingHasher(target, record, HYBRIDS);
}

/** `of`, for a build whose `isize` and `usize` are bigints. */
export function ofWide<T>(target: T, record: HasherRecord<T, bigint>): Hasher {
	return new ForwardingHasher(target, record, BIGINTS);
}

interface DynamicHasher<P extends number | bigint> {
	readonly data: unknown;
	readonly vtable: HasherRecord<unknown, P>;
}

function isDynamicHasher<P extends number | bigint>(
	value: unknown,
): value is DynamicHasher<P> {
	if (
		typeof value !== "object" || value === null || !("data" in value) ||
		!("vtable" in value)
	) return false;
	const record = value.vtable;
	return typeof record === "object" && record !== null && "write" in record &&
		typeof record.write === "function" &&
		"finish" in record && typeof record.finish === "function";
}

function dynamicWith<P extends number | bigint>(
	value: unknown,
	pointer: PointerSized<P>,
): Hasher {
	if (!isDynamicHasher<P>(value)) {
		throw new Error("rydshift: a dynamic hasher has no Hasher vtable");
	}
	return new ForwardingHasher(value.data, value.vtable, pointer);
}

/** A `dyn Hasher` as the runtime's hasher. */
export function dynamic(value: unknown): Hasher {
	return dynamicWith(value, NUMBERS);
}

/** `dynamic`, for the default exact pointer-sized integer representation. */
export function dynamicHybrid(value: unknown): Hasher {
	return dynamicWith(value, HYBRIDS);
}

/** `dynamic`, for a build whose `isize` and `usize` are bigints. */
export function dynamicWide(value: unknown): Hasher {
	return dynamicWith(value, BIGINTS);
}
