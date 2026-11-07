// An integer crossing between a program that holds it otherwise and the runtime: an `isize` or a
// `usize` the program holds as a bigint, which the runtime takes and gives as a number exact up to
// 2^53, each type's maximum (and `isize`'s minimum) as the power of two the number nearest it is;
// and an integer of 64 or 128 bits the program holds as a number, which the runtime takes and
// gives as a bigint.
import { panic } from "../../lang/panic.ts";
import { MapIter, type Iter } from "../../iter/iter.ts";
import type { RangeBounds } from "../../ops/range.ts";

const USIZE_MAX = (1n << 64n) - 1n;
const ISIZE_MAX = (1n << 63n) - 1n;
const ISIZE_MIN = -(1n << 63n);

/** A `usize` the runtime gave, as the crate holds it. */
export function wide(value: number): bigint {
	return value === 2 ** 64 ? USIZE_MAX : BigInt(value);
}

/** An `isize` the runtime gave, as the crate holds it. */
export function wideSigned(value: number): bigint {
	if (value === 2 ** 63) return ISIZE_MAX;
	return value === -(2 ** 63) ? ISIZE_MIN : BigInt(value);
}

/** A `usize` the crate holds, as the runtime takes it. */
export function narrow(value: bigint): number {
	if (value === USIZE_MAX) return 2 ** 64;
	return counted(value);
}

/** An `isize` the crate holds, as the runtime takes it. */
export function narrowSigned(value: bigint): number {
	if (value === ISIZE_MAX) return 2 ** 63;
	if (value === ISIZE_MIN) return -(2 ** 63);
	return counted(value);
}

/** `value` as a number, which the standard library counts with: past 2^53 it holds no count. */
function counted(value: bigint): number {
	const numeric = Number(value);
	if (!Number.isSafeInteger(numeric)) {
		return panic(`rydshift: ${value} reached the standard library, which counts in numbers exact up to 2^53`);
	}
	return numeric;
}

const U64_MAX = (1n << 64n) - 1n;
const I64_MAX = (1n << 63n) - 1n;
const U128_MAX = (1n << 128n) - 1n;
const I128_MAX = (1n << 127n) - 1n;

/** `value`, held as a number, as a bigint: the power of two `standIn` is `maximum`. */
function big(value: number, standIn: number, maximum: bigint): bigint {
	return value === standIn ? maximum : BigInt(value);
}

/** A `u64` the program holds as a number, as the runtime takes it. */
export function bigU64(value: number): bigint {
	return big(value, 2 ** 64, U64_MAX);
}

/** An `i64` the program holds as a number, as the runtime takes it. */
export function bigI64(value: number): bigint {
	return big(value, 2 ** 63, I64_MAX);
}

/** A `u128` the program holds as a number, as the runtime takes it. */
export function bigU128(value: number): bigint {
	return big(value, 2 ** 128, U128_MAX);
}

/** An `i128` the program holds as a number, as the runtime takes it. */
export function bigI128(value: number): bigint {
	return big(value, 2 ** 127, I128_MAX);
}

/**
 * An integer of 64 or 128 bits the runtime gave, as a program holding it as a number holds it:
 * rounded past 2^53, each maximum to the power of two that stands in for it.
 */
export function rounded(value: bigint): number {
	return Number(value);
}

/** A field the crossing leaves as it is. */
export function same<T>(value: T): T {
	return value;
}

/** A pair, each field made by its own function. */
export function pair<A, B, C, D>(value: readonly [A, B], first: (field: A) => C, second: (field: B) => D): [C, D] {
	return [first(value[0]), second(value[1])];
}

/** A triple, each field made by its own function. */
export function triple<A, B, C, D, E, F>(
	value: readonly [A, B, C],
	first: (field: A) => D,
	second: (field: B) => E,
	third: (field: C) => F,
): [D, E, F] {
	return [first(value[0]), second(value[1]), third(value[2])];
}

/** A tuple, each field made by its own function. */
export function tuple<
	T extends readonly unknown[],
	C extends { [K in keyof T]: (field: T[K]) => unknown },
>(
	value: T,
	...fields: C
): { -readonly [K in keyof T]: ReturnType<C[K]> };
export function tuple(
	value: readonly never[],
	...fields: readonly ((field: never) => unknown)[]
): unknown[] {
	const values = value[Symbol.iterator]();
	return fields.map((field) => {
		const next = values.next();
		if (next.done) throw new Error("a tuple crossing has fewer values than fields");
		return field(next.value);
	});
}

/** A range, each bound made by `convert`. */
export function range<T, U>(bounds: RangeBounds<T>, convert: (value: T) => U): RangeBounds<U> {
	return {
		start: bounds.start === null ? null : convert(bounds.start),
		end: bounds.end === null ? null : convert(bounds.end),
		inclusive: bounds.inclusive,
		exhausted: bounds.exhausted,
		...(bounds.startExcluded === undefined ? {} : { startExcluded: bounds.startExcluded }),
		...(bounds.pair === undefined ? {} : { pair: bounds.pair }),
	};
}

/** An iterator, with each item made by `convert`. */
export function iterator<T, U>(value: Iter<T>, convert: (item: T) => U): MapIter<T, U> {
	return new MapIter(value, convert);
}

/** A range of `usize`s the crate holds, whose bounds the runtime reads, as it reads them. */
export function narrowRange(bounds: RangeBounds<bigint>): RangeBounds<number> {
	return range(bounds, narrow);
}
