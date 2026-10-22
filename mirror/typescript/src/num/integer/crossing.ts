// An `isize` or a `usize` crossing between a crate that holds them as bigints and the runtime,
// which takes and gives them as numbers: exact up to 2^53, and each type's maximum (and
// `isize`'s minimum) as the power of two the number nearest it is.
import { panic } from "../../lang/panic.ts";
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

/** A range of `usize`s the crate holds, whose bounds the runtime reads, as it reads them. */
export function narrowRange(range: RangeBounds<bigint>): RangeBounds<number> {
	return {
		start: range.start === null ? null : narrow(range.start),
		end: range.end === null ? null : narrow(range.end),
		inclusive: range.inclusive,
		exhausted: range.exhausted,
		...(range.startExcluded === undefined ? {} : { startExcluded: range.startExcluded }),
		...(range.pair === undefined ? {} : { pair: range.pair }),
	};
}
