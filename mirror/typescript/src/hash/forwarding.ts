import { Hasher } from "./hash.ts";
import { place } from "../lang/dyn-places.ts";
import { deref, type Ref } from "../lang/ref.ts";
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

/**
 * The record of `Hasher` of a hasher of the runtime's, as a `DefaultHasher` is, or of its place:
 * each method its own, which a trait object made of it calls through its vtable.
 */
export const record: HasherRecord<Hasher | Ref<Hasher>, number | bigint> = {
	write: (target, bytes) => deref(target).write(bytes),
	finish: (target) => deref(target).finish(),
	writeU8: (target, value) => deref(target).writeU8(value),
	writeU16: (target, value) => deref(target).writeU16(value),
	writeU32: (target, value) => deref(target).writeU32(value),
	writeU64: (target, value) => deref(target).writeU64(value),
	writeU128: (target, value) => deref(target).writeU128(value),
	writeUsize: (target, value) => deref(target).writeUsize(value),
	writeI8: (target, value) => deref(target).writeI8(value),
	writeI16: (target, value) => deref(target).writeI16(value),
	writeI32: (target, value) => deref(target).writeI32(value),
	writeI64: (target, value) => deref(target).writeI64(value),
	writeI128: (target, value) => deref(target).writeI128(value),
	writeIsize: (target, value) => deref(target).writeIsize(value),
	writeLengthPrefix: (target, length) => deref(target).writeLengthPrefix(Number(length)),
	writeStr: (target, value) => deref(target).writeStr(value),
};

/**
 * `impl Hasher for &mut H`: the record of a borrow of a hasher, which hands each method of
 * `inner`, the borrowed hasher's record, the hasher the borrow reaches.
 */
export function borrowedHasher<T, P extends number | bigint>(inner: HasherRecord<T, P>): HasherRecord<T | Ref<T>, P> {
	return {
		write: (target, bytes) => inner.write(deref(target), bytes),
		finish: (target) => inner.finish(deref(target)),
		...(inner.writeU8 === undefined ? {} : { writeU8: (target: T | Ref<T>, value: number) => inner.writeU8?.(deref(target), value) }),
		...(inner.writeU16 === undefined ? {} : { writeU16: (target: T | Ref<T>, value: number) => inner.writeU16?.(deref(target), value) }),
		...(inner.writeU32 === undefined ? {} : { writeU32: (target: T | Ref<T>, value: number) => inner.writeU32?.(deref(target), value) }),
		...(inner.writeU64 === undefined ? {} : { writeU64: (target: T | Ref<T>, value: bigint) => inner.writeU64?.(deref(target), value) }),
		...(inner.writeU128 === undefined ? {} : { writeU128: (target: T | Ref<T>, value: bigint) => inner.writeU128?.(deref(target), value) }),
		...(inner.writeUsize === undefined ? {} : { writeUsize: (target: T | Ref<T>, value: P) => inner.writeUsize?.(deref(target), value) }),
		...(inner.writeI8 === undefined ? {} : { writeI8: (target: T | Ref<T>, value: number) => inner.writeI8?.(deref(target), value) }),
		...(inner.writeI16 === undefined ? {} : { writeI16: (target: T | Ref<T>, value: number) => inner.writeI16?.(deref(target), value) }),
		...(inner.writeI32 === undefined ? {} : { writeI32: (target: T | Ref<T>, value: number) => inner.writeI32?.(deref(target), value) }),
		...(inner.writeI64 === undefined ? {} : { writeI64: (target: T | Ref<T>, value: bigint) => inner.writeI64?.(deref(target), value) }),
		...(inner.writeI128 === undefined ? {} : { writeI128: (target: T | Ref<T>, value: bigint) => inner.writeI128?.(deref(target), value) }),
		...(inner.writeIsize === undefined ? {} : { writeIsize: (target: T | Ref<T>, value: P) => inner.writeIsize?.(deref(target), value) }),
		...(inner.writeLengthPrefix === undefined
			? {}
			: { writeLengthPrefix: (target: T | Ref<T>, length: P) => inner.writeLengthPrefix?.(deref(target), length) }),
		...(inner.writeStr === undefined ? {} : { writeStr: (target: T | Ref<T>, value: string) => inner.writeStr?.(deref(target), value) }),
	};
}

/** The program's value inside a runtime hasher, or an unwrapped value unchanged. */
export function original<T>(value: T | Hasher | ForwardingHasher<T, number | bigint>): T;
export function original<T>(value: T | Hasher): T | unknown {
	return value instanceof ForwardingHasher ? value.target : value;
}

/**
 * `target`, a hasher of the program's, as the runtime's: what its impl's `record` writes, it
 * writes, handing it an `isize` or a `usize` as `pointer` says the program holds one.
 */
export function of<T>(target: T | Ref<T>, record: HasherRecord<T | Ref<T>>): Hasher {
	return forwarding(target, record, NUMBERS);
}

/** `of`, for the default exact pointer-sized integer representation. */
export function ofHybrid<T>(
	target: T | Ref<T>,
	record: HasherRecord<T | Ref<T>, number | bigint>,
): Hasher {
	return forwarding(target, record, HYBRIDS);
}

/** `of`, for a build whose `isize` and `usize` are bigints. */
export function ofWide<T>(target: T | Ref<T>, record: HasherRecord<T | Ref<T>, bigint>): Hasher {
	return forwarding(target, record, BIGINTS);
}

/** The runtime's hasher `target` is, or a forwarding one of a hasher of the program's. */
function forwarding<T, P extends number | bigint>(
	target: T | Ref<T>,
	record: HasherRecord<T | Ref<T>, P>,
	pointer: PointerSized<P>,
): Hasher {
	const value = deref(target);
	return value instanceof Hasher ? value : new ForwardingHasher(target, record, pointer);
}

interface DynamicHasher {
	readonly data: unknown;
	readonly vtable: unknown;
}

function isHasherRecord<P extends number | bigint>(
	record: unknown,
): record is HasherRecord<unknown, P> {
	return typeof record === "object" && record !== null && "write" in record &&
		typeof record.write === "function" &&
		"finish" in record && typeof record.finish === "function";
}

/**
 * The record of `Hasher` `vtable` holds: the vtable itself, of a `dyn Hasher`, or its member of
 * the trait's name, of an object of a trait whose supertrait `Hasher` is.
 */
function hasherRecord<P extends number | bigint>(
	vtable: unknown,
): HasherRecord<unknown, P> | undefined {
	if (isHasherRecord<P>(vtable)) return vtable;
	if (typeof vtable === "object" && vtable !== null && "Hasher" in vtable && isHasherRecord<P>(vtable.Hasher)) {
		return vtable.Hasher;
	}
	return undefined;
}

function dynamicWith<P extends number | bigint>(
	borrowed: unknown,
	pointer: PointerSized<P>,
): Hasher {
	const value = deref(borrowed);
	if (typeof value !== "object" || value === null || !("data" in value) || !("vtable" in value)) {
		throw new Error("rydshift: a dynamic hasher is no trait object");
	}
	const record = hasherRecord<P>(value.vtable);
	if (record === undefined) throw new Error("rydshift: a dynamic hasher has no Hasher vtable");
	return new ForwardingHasher(value, objectHasher<DynamicHasher, P>(() => record), pointer);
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

/** The hasher a record makes of `target`, whose methods the record leaves out are Rust's defaults over its `write`. */
class RecordHasher<T, P extends number | bigint> extends Hasher {
	constructor(readonly target: T, readonly record: HasherRecord<T, P>) {
		super();
	}

	write(bytes: Slice<number>): undefined {
		return this.record.write(this.target, bytes);
	}

	finish(): bigint {
		return this.record.finish(this.target);
	}
}

/**
 * The record of `Hasher` of a trait object of it, or of a place of one: each method is the object's
 * own, through the record `held` reaches in its vtable, and one the value's impl leaves out is
 * Rust's default for that impl.
 */
export function objectHasher<Object extends { readonly data: unknown; readonly vtable: unknown }, P extends number | bigint>(
	held: (object: Object) => HasherRecord<unknown, P>,
): HasherRecord<Object | Ref<Object>, P> {
	const defaults = (object: Object): Hasher => new RecordHasher(place(object), held(object));
	return {
		write: (object, bytes) => held(deref(object)).write(place(deref(object)), bytes),
		finish: (object) => held(deref(object)).finish(deref(object).data),
		// Each method that takes the hasher by `&mut` is handed a place of it.
		writeU8(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeU8 ? record.writeU8(place(target), value) : defaults(target).writeU8(value);
		},
		writeU16(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeU16 ? record.writeU16(place(target), value) : defaults(target).writeU16(value);
		},
		writeU32(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeU32 ? record.writeU32(place(target), value) : defaults(target).writeU32(value);
		},
		writeU64(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeU64 ? record.writeU64(place(target), value) : defaults(target).writeU64(value);
		},
		writeU128(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeU128 ? record.writeU128(place(target), value) : defaults(target).writeU128(value);
		},
		writeUsize(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeUsize ? record.writeUsize(place(target), value) : defaults(target).writeUsize(value);
		},
		writeI8(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeI8 ? record.writeI8(place(target), value) : defaults(target).writeI8(value);
		},
		writeI16(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeI16 ? record.writeI16(place(target), value) : defaults(target).writeI16(value);
		},
		writeI32(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeI32 ? record.writeI32(place(target), value) : defaults(target).writeI32(value);
		},
		writeI64(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeI64 ? record.writeI64(place(target), value) : defaults(target).writeI64(value);
		},
		writeI128(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeI128 ? record.writeI128(place(target), value) : defaults(target).writeI128(value);
		},
		writeIsize(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeIsize ? record.writeIsize(place(target), value) : defaults(target).writeIsize(value);
		},
		writeLengthPrefix(object, length) {
			const target = deref(object);
			const record = held(target);
			return record.writeLengthPrefix
				? record.writeLengthPrefix(place(target), length)
				: defaults(target).writeLengthPrefix(Number(length));
		},
		writeStr(object, value) {
			const target = deref(object);
			const record = held(target);
			return record.writeStr ? record.writeStr(place(target), value) : defaults(target).writeStr(value);
		},
	};
}
