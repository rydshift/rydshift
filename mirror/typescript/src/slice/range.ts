import { FORMATTED, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { type Integer, usizeText } from "../num/integer/spec.ts";

/**
 * The positions of a slice a range names: any of Rust's ranges, which the runtime's range
 * objects are, or a pair of bounds, whose start may be excluded.
 */
export interface SliceRange {
	readonly start?: Integer | null;
	readonly end?: Integer | null;
	readonly inclusive?: boolean;
	readonly exhausted?: boolean;
	readonly startExcluded?: boolean;
	readonly pair?: boolean;
}

/**
 * Rust's `slice_index_fail`: what indexing a slice of `length` from `start` to `end` says when
 * it cannot, checking the start, the end and their order in that order.
 */
export function sliceIndexFail(
	start: Integer,
	end: Integer,
	length: number,
	at?: Location,
): never {
	if (start > length) {
		panic(
			`range start index ${usizeText(start)} out of range for slice of length ${length}`,
			FORMATTED,
			"report",
			at,
		);
	}
	if (end > length) {
		panic(
			`range end index ${usizeText(end)} out of range for slice of length ${length}`,
			FORMATTED,
			"report",
			at,
		);
	}
	if (start > end) {
		panic(
			`slice index starts at ${usizeText(start)} but ends at ${usizeText(end)}`,
			FORMATTED,
			"report",
			at,
		);
	}
	// An inclusive range that ends at the length.
	return panic(
		`range end index ${usizeText(end)} out of range for slice of length ${length}`,
		FORMATTED,
		"report",
		at,
	);
}

/**
 * Where `SliceIndex::index` of `range` reads in a slice of `length`, as Rust's impl of each kind
 * of range finds it: `read` where it reads, or the start and end it reports failing. A pair of
 * bounds is checked as `slice::range` checks it.
 */
export function indexedBounds(
	range: SliceRange,
	length: number,
): { read: boolean; start: Integer; end: Integer } {
	if (range.pair) return boundedRange(range, length);
	const start = range.start ?? 0;
	if (range.inclusive) {
		const last = range.end ?? length;
		if (last >= length) return { read: false, start, end: last };
		const end = typeof last === "bigint" ? last + 1n : last + 1;
		const first = range.exhausted ? end : start;
		return { read: first <= end, start: first, end };
	}
	const end = range.end ?? length;
	return { read: start <= end && end <= length, start, end };
}

/** The positions `slice[range]` reads, or its panic. */
export function indexedRange(
	range: SliceRange,
	length: number,
	at?: Location,
): [number, number] {
	const { read, start, end } = indexedBounds(range, length);
	return read ? [Number(start), Number(end)] : sliceIndexFail(start, end, length, at);
}

/** The positions `slice.get(range)` reads, or none where indexing would panic. */
export function tryIndexedRange(
	range: SliceRange,
	length: number,
): [number, number] | null {
	const { read, start, end } = indexedBounds(range, length);
	return read ? [Number(start), Number(end)] : null;
}

/**
 * `slice::range`'s `try_into_slice_range`: the range's end checked against the length first,
 * then its start against its end. Where it fails, the start and end `slice_index_fail` reports.
 */
function boundedRange(
	range: SliceRange,
	length: number,
): { read: boolean; start: Integer; end: Integer } {
	// `end_bound` of an inclusive range that is spent is excluded.
	const included = range.inclusive === true && range.exhausted !== true;
	let end: Integer = length;
	if (range.end !== undefined && range.end !== null) {
		if (included ? range.end >= length : range.end > length) {
			return { read: false, start: 0, end: range.end };
		}
		end = included ? typeof range.end === "bigint" ? range.end + 1n : range.end + 1 : range.end;
	}
	let start: Integer = 0;
	if (range.start !== undefined && range.start !== null) {
		if (range.startExcluded ? range.start >= end : range.start > end) {
			return { read: false, start: range.start, end };
		}
		start = range.startExcluded ? typeof range.start === "bigint" ? range.start + 1n : range.start + 1 : range.start;
	}
	return { read: true, start, end };
}

/** `slice::range`, which `drain`, `splice` and their kin check a range by, or its panic. */
export function sliceRange(
	range: SliceRange,
	length: number,
	at?: Location,
): [number, number] {
	const { read, start, end } = boundedRange(range, length);
	return read ? [Number(start), Number(end)] : sliceIndexFail(start, end, length, at);
}
