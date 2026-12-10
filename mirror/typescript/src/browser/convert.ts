import { panic } from "../lang/panic.ts";

/** `convert(value)`: a conversion written where `value` types `convert`. */
export function mapped<T, U>(value: T, convert: (value: T) => U): U {
	return convert(value);
}

/** `Option<T>` as the platform's nullable value, and back: it gives `undefined` for nothing too. */
export function optional<T, U>(value: T | null | undefined, convert: (value: T) => U): U | null {
	return value === null || value === undefined ? null : convert(value);
}

/** A sequence the platform takes. */
export function toSequence<T, U>(values: readonly T[], convert: (value: T) => U): U[] {
	return values.map(convert);
}

/** A sequence the platform gives, copied, so that changing it changes nothing the platform holds. */
export function fromSequence<T>(values: Iterable<T> | ArrayLike<T>): T[];
export function fromSequence<T, U>(values: Iterable<T> | ArrayLike<T>, convert: (value: T) => U): U[];
export function fromSequence<T, U>(values: Iterable<T> | ArrayLike<T>, convert?: (value: T) => U): (T | U)[] {
	return convert === undefined ? Array.from(values) : Array.from(values, convert);
}

/** Whether a value the platform gives is a buffer: an `ArrayBuffer` or a view of one. */
export function isBuffer(value: unknown): value is ArrayBuffer | ArrayBufferView {
	return value instanceof ArrayBuffer || ArrayBuffer.isView(value);
}

/** Whether a value the platform gives is a sequence's: an object with `Symbol.iterator`. */
export function isSequence(value: unknown): value is object & Iterable<unknown> {
	return typeof value === "object" && value !== null && Symbol.iterator in value;
}

/** Bytes as the platform takes them: a `Uint8Array` of a copy, which any buffer parameter takes. */
export function toBytes(values: readonly number[]): Uint8Array<ArrayBuffer> {
	return Uint8Array.from(values);
}

/** The bytes of a buffer the platform gives, or of the part of one a view sees, copied. */
export function fromBytes(buffer: ArrayBufferLike | ArrayBufferView): number[] {
	const bytes = ArrayBuffer.isView(buffer) ? new Uint8Array(buffer.buffer, buffer.byteOffset, buffer.byteLength) : new Uint8Array(buffer);
	return Array.from(bytes);
}

/** Pairs of a string and a value as the platform's record: an object of those keys, in order. */
export function toRecord<T>(entries: readonly (readonly [string, T])[]): Record<string, T>;
export function toRecord<T, U>(entries: readonly (readonly [string, T])[], convert: (value: T) => U): Record<string, U>;
export function toRecord<T, U>(entries: readonly (readonly [string, T])[], convert?: (value: T) => U): Record<string, T | U> {
	return Object.fromEntries(entries.map(([key, value]) => [key, convert === undefined ? value : convert(value)]));
}

/**
 * A record the platform gives as its pairs of a key and a value, in its order: an object, or
 * the iterator of an iterable's `entries()`.
 */
export function fromRecord<T>(record: Iterable<readonly [string, T]> | Readonly<Record<string, T>>): [string, T][];
export function fromRecord<T, U>(record: Iterable<readonly [string, T]> | Readonly<Record<string, T>>, convert: (value: T) => U): [string, U][];
export function fromRecord<T, U>(record: Iterable<readonly [string, T]> | Readonly<Record<string, T>>, convert?: (value: T) => U): [string, T | U][] {
	const pairs = isIterable(record) ? Array.from(record) : Object.entries(record);
	return pairs.map(([key, value]) => [key, convert === undefined ? value : convert(value)]);
}

function isIterable<T>(value: Iterable<T> | object): value is Iterable<T> {
	return Symbol.iterator in value;
}

/** A 64-bit integer as the number the platform takes: exact up to 2^53, a panic past it. */
export function toNumber(value: bigint): number {
	const number = Number(value);
	if (BigInt(number) !== value || !Number.isSafeInteger(number)) {
		return panic(`${value} is past what the platform holds exactly`);
	}
	return number;
}

/** A `bigint` the platform gives as a 128-bit integer: a panic past what the width holds. */
export function fromBigint(value: bigint, signed: boolean): bigint {
	const held = signed ? BigInt.asIntN(128, value) : BigInt.asUintN(128, value);
	if (held !== value) {
		return panic(`the platform gave ${value}, which is past what a ${signed ? "i" : "u"}128 holds`);
	}
	return value;
}

/** A number the platform gives as a 64-bit integer. */
export function toBigint(value: number): bigint {
	if (!Number.isInteger(value)) return panic(`the platform gave ${value}, which is no integer`);
	return BigInt(value);
}

/** A platform string containing one Unicode scalar as a Rust `char`. */
export function fromChar(value: unknown): string {
	if (typeof value === "string") {
		const scalar = value.codePointAt(0);
		if (
			scalar !== undefined &&
			(scalar < 0xd800 || scalar > 0xdfff) &&
			String.fromCodePoint(scalar) === value
		) return value;
	}
	return panic(`the platform gave ${String(value)}, which is no Rust \`char\``);
}

/** A variant of a string enumeration as the platform's string, of the enumeration's own type. */
export function toEnumeration<K extends string, V extends string>(value: K, table: Record<K, V>): V {
	return table[value];
}

/** The platform's string as a variant of the enumeration `name`. */
export function fromEnumeration<K>(value: unknown, table: Record<string, K>, name: string): K {
	if (typeof value === "string" && Object.hasOwn(table, value)) {
		const variant = table[value];
		if (variant !== undefined) return variant;
	}
	return panic(`the platform gave ${String(value)}, which is no value of \`${name}\``);
}
