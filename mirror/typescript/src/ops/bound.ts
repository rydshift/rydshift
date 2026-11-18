import { writeStrFormatter } from "../fmt/fmt.ts";
import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import { type Hasher, writeIsize } from "../hash/hash.ts";
import { lessOrEqual, lessThan } from "../cmp/cmp.ts";
import type { Clone, Debug, Hash, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { RangeBounds } from "./range.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	BOUND_CLONED_VALUE,
	BOUND_CLONE_VALUE,
	BOUND_EQ_VALUE,
	RANGE_BOUNDS_CONTAINS_EXCLUDED_END,
	RANGE_BOUNDS_CONTAINS_EXCLUDED_START,
	RANGE_BOUNDS_CONTAINS_INCLUDED_END,
	RANGE_BOUNDS_CONTAINS_INCLUDED_START,
} from "../lang/std-locations.ts";
import { unwinding } from "../lang/panic.ts";

/** `core::ops::Bound`: one end of a range, which holds its value unless it is unbounded. */
export type Bound<T> =
	| { readonly tag: "Included"; readonly 0: T }
	| { readonly tag: "Excluded"; readonly 0: T }
	| { readonly tag: "Unbounded" };

/** The record of `RangeBounds` of `R`, a range of `T`s: its two ends. */
export interface RangeBoundsRecord<R, T> {
	startBound(value: R): Bound<T>;
	endBound(value: R): Bound<T>;
	/**
	 * An impl's own `contains`, where it overrides the trait's, handed the records of the bounds the trait's
	 * `contains` declares: the `PartialOrd` of the start with the item and of the item with the end, then the
	 * `PartialEq` each is bound by.
	 */
	contains?(value: R, item: T, start: PartialOrd<T>, end: PartialOrd<T>, startEq: PartialEq<T>, endEq: PartialEq<T>): boolean;
}

const UNBOUNDED: Bound<never> = { tag: "Unbounded" };

function included<T>(value: T): Bound<T> {
	return { tag: "Included", 0: value };
}

function excluded<T>(value: T): Bound<T> {
	return { tag: "Excluded", 0: value };
}

/** `Bound::map`. */
export function map<T, U>(self: Bound<T>, mapper: (value: T) => U): Bound<U> {
	if (self.tag === "Included") return included(mapper(self[0]));
	if (self.tag === "Excluded") return excluded(mapper(self[0]));
	return UNBOUNDED;
}

/** `Bound::as_ref`: a bound of a borrow of what it holds, which is what it holds. */
export function asRef<T>(self: Bound<T>): Bound<T> {
	return self;
}

/** `Bound::cloned`. */
export function cloned<T>(self: Bound<T>, record: Clone<T>): Bound<T> {
	return map(self, (value) => record.clone(value, stdAt(BOUND_CLONED_VALUE)));
}

/**
 * The range `start` and `end` name, as the runtime's functions that take a range read one. It
 * is checked as `slice::range` checks a pair of bounds, whatever reads it.
 */
function between<T>(start: Bound<T>, end: Bound<T>): RangeBounds<T> {
	return {
		start: start.tag === "Unbounded" ? null : start[0],
		startExcluded: start.tag === "Excluded",
		end: end.tag === "Unbounded" ? null : end[0],
		inclusive: end.tag === "Included",
		exhausted: false,
		pair: true,
	};
}

/** The range `value` names, through the record of its `RangeBounds`. */
export function range<R, T>(value: R, record: RangeBoundsRecord<R, T>): RangeBounds<T> {
	return between(record.startBound(value), record.endBound(value));
}

/** `RangeBounds` of a pair of bounds. */
export function PairRangeBounds<T>(): RangeBoundsRecord<readonly [Bound<T>, Bound<T>], T> {
	return { startBound: (pair) => pair[0], endBound: (pair) => pair[1] };
}

/** `RangeBounds` of a borrow, which is what it borrows. */
export function RefRangeBounds<R, T>(inner: RangeBoundsRecord<R, T>): RangeBoundsRecord<R, T> {
	return inner;
}

/** The start of one of the runtime's ranges. */
export function startOf<T>(range: RangeBounds<T>): Bound<T> {
	if (range.start === null) return UNBOUNDED;
	return range.startExcluded ? excluded(range.start) : included(range.start);
}

/** The end of one of the runtime's ranges; that of an inclusive range that is spent is excluded. */
export function endOf<T>(range: RangeBounds<T>): Bound<T> {
	if (range.end === null) return UNBOUNDED;
	return range.inclusive && !range.exhausted ? included(range.end) : excluded(range.end);
}

/** `RangeBounds` of the runtime's ranges. */
export function RangeRangeBounds<T>(): RangeBoundsRecord<RangeBounds<T>, T> {
	return { startBound: startOf, endBound: endOf };
}

/**
 * `call`, a call of the standard library that takes a range by value, then `release`, which drops what it took:
 * once the call returns, or as a panic of it unwinds, as Rust's drops it at the end of the call.
 */
export function consuming<T>(call: () => T, release: () => void): T {
	let made: T;
	try {
		made = call();
	} catch (error) {
		unwinding(error, release);
		throw error;
	}
	release();
	return made;
}

/**
 * `RangeBounds::contains`: the impl's own where it overrides it, handed every record the trait's declares;
 * otherwise the trait's.
 */
export function contains<R, T>(
	value: R,
	record: RangeBoundsRecord<R, T>,
	item: T,
	start: PartialOrd<T>,
	end: PartialOrd<T>,
	startEq: PartialEq<T>,
	endEq: PartialEq<T>,
): boolean {
	if (record.contains !== undefined) return record.contains(value, item, start, end, startEq, endEq);
	return traitContains(value, record, item, start, end);
}

/**
 * The trait's own `contains`: the start compared with the item by `start`'s `PartialOrd`, and only then the item
 * with the end by `end`'s, as Rust's `&&` does.
 */
export function traitContains<R, T>(
	value: R,
	record: RangeBoundsRecord<R, T>,
	item: T,
	start: PartialOrd<T>,
	end: PartialOrd<T>,
): boolean {
	const first = record.startBound(value);
	const afterStart = first.tag === "Included"
		? lessOrEqual(start, first[0], item, stdAt(RANGE_BOUNDS_CONTAINS_INCLUDED_START))
		: first.tag === "Excluded"
		? lessThan(start, first[0], item, stdAt(RANGE_BOUNDS_CONTAINS_EXCLUDED_START))
		: true;
	if (!afterStart) return false;
	const last = record.endBound(value);
	return last.tag === "Included"
		? lessOrEqual(end, item, last[0], stdAt(RANGE_BOUNDS_CONTAINS_INCLUDED_END))
		: last.tag === "Excluded"
		? lessThan(end, item, last[0], stdAt(RANGE_BOUNDS_CONTAINS_EXCLUDED_END))
		: true;
}

export function Clone<T>(inner: Clone<T>): Clone<Bound<T>> {
	return { clone: (value) => map(value, (held) => inner.clone(held, stdAt(BOUND_CLONE_VALUE))) };
}

export function PartialEq<T>(inner: PartialEq<T>): PartialEq<Bound<T>> {
	return {
		eq: (left, right) => {
			if (left.tag === "Unbounded" || right.tag === "Unbounded") return left.tag === right.tag;
			return left.tag === right.tag && inner.eq(left[0], right[0], stdAt(BOUND_EQ_VALUE));
		},
	};
}

export function Debug<T>(inner: Debug<T>): Debug<Bound<T>> {
	return {
		fmt: (value, formatter) => {
			if (value.tag === "Unbounded") writeStrFormatter(formatter, "Unbounded");
			else finishDebugTuple(fieldDebugTuple(debugTuple(formatter, value.tag), value[0], inner));
		},
	};
}

/** The derived `Hash`: the variant's discriminant as an `isize`, then what it holds. */
export function Hash<T>(inner: Hash<T>): Hash<Bound<T>> {
	return {
		hash: (value, state: Hasher) => {
			writeIsize(state, value.tag === "Included" ? 0 : value.tag === "Excluded" ? 1 : 2);
			if (value.tag !== "Unbounded") inner.hash(value[0], state);
			return undefined;
		},
	};
}
