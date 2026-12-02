import { describe, expect, it } from "vitest";
import { contains, PairRangeBounds, range, RangeRangeBounds } from "../src/ops/bound.ts";
import type { Bound } from "../src/ops/bound.ts";
import { numericInclusive } from "../src/ops/range.ts";
import { indexedRange, sliceRange, tryIndexedRange } from "../src/slice/range.ts";
import { RustPanic } from "../src/lang/panic.ts";
import type { PartialEq, PartialOrd } from "../src/lang/traits.ts";

/** A `PartialOrd` of numbers that records each comparison it is asked, by its method. */
function recording(): { calls: string[]; order: PartialOrd<number> } {
	const calls: string[] = [];
	return {
		calls,
		order: {
			partialCmp: (left, right) => { calls.push(`partialCmp ${left} ${right}`); return left < right ? "Less" : left > right ? "Greater" : "Equal"; },
			le: (left, right) => { calls.push(`le ${left} ${right}`); return left <= right; },
			lt: (left, right) => { calls.push(`lt ${left} ${right}`); return left < right; },
		},
	};
}

function panicMessage(run: () => unknown): string {
	try {
		run();
	} catch (error) {
		if (error instanceof RustPanic) return error.message;
		throw error;
	}
	return "no panic";
}

const equal: PartialEq<number> = { eq: (left, right) => left === right };

const included = (value: number): Bound<number> => ({ tag: "Included", 0: value });
const excluded = (value: number): Bound<number> => ({ tag: "Excluded", 0: value });
const unbounded: Bound<number> = { tag: "Unbounded" };

describe("RangeBounds::contains", () => {
	it("compares the start, then the end, by le and lt, and stops at the start", () => {
		const { calls, order } = recording();
		const pair: readonly [Bound<number>, Bound<number>] = [excluded(1), included(4)];
		expect(contains(pair, PairRangeBounds<number>(), 4, order, order, equal, equal)).toBe(true);
		expect(contains(pair, PairRangeBounds<number>(), 1, order, order, equal, equal)).toBe(false);
		expect(calls).toEqual(["lt 1 4", "le 4 4", "lt 1 1"]);
	});

	it("holds nothing of a spent inclusive range, whose start is past its end", () => {
		const { calls, order } = recording();
		const spent = numericInclusive(2, 2);
		spent.next();
		expect(contains(spent, RangeRangeBounds<number>(), 2, order, order, equal, equal)).toBe(false);
		expect(calls).toEqual(["le 3 2"]);
	});

	it("hands an impl's own contains every record the trait's declares, in its order", () => {
		const start = recording().order;
		const end = recording().order;
		const pair: readonly [Bound<number>, Bound<number>] = [unbounded, unbounded];
		const handed: unknown[] = [];
		const record = {
			...PairRangeBounds<number>(),
			contains: (_value: unknown, item: number, ...records: [PartialOrd<number>, PartialOrd<number>, PartialEq<number>, PartialEq<number>]) => {
				handed.push(item, ...records);
				return false;
			},
		};
		const otherEqual: PartialEq<number> = { eq: (left, right) => left === right };
		expect(contains(pair, record, 3, start, end, equal, otherEqual)).toBe(false);
		expect(handed).toHaveLength(5);
		expect(handed[0]).toBe(3);
		expect(handed[1]).toBe(start);
		expect(handed[2]).toBe(end);
		expect(handed[3]).toBe(equal);
		expect(handed[4]).toBe(otherEqual);
	});
});

describe("slice ranges", () => {
	it("index by the start, the end, then their order", () => {
		expect(panicMessage(() => indexedRange({ start: 7, end: 9 }, 5))).toBe("range start index 7 out of range for slice of length 5");
		expect(panicMessage(() => indexedRange({ start: 3, end: 1 }, 5))).toBe("slice index starts at 3 but ends at 1");
		expect(panicMessage(() => indexedRange({ start: 1, end: 5, inclusive: true }, 5))).toBe("range end index 5 out of range for slice of length 5");
		expect(tryIndexedRange({ start: 1, end: 2, inclusive: true, exhausted: true }, 5)).toEqual([3, 3]);
	});

	// `usize::MAX` crosses into the runtime as `2 ** 64`, which the message writes as Rust does.
	it("write a bound at `usize::MAX` exactly", () => {
		expect(panicMessage(() => sliceRange({ start: 1, end: 2 ** 64, inclusive: true }, 3))).toBe("range end index 18446744073709551615 out of range for slice of length 3");
		expect(panicMessage(() => indexedRange({ start: 2 ** 64, end: 2 ** 64 }, 3))).toBe("range start index 18446744073709551615 out of range for slice of length 3");
	});

	it("check by slice::range: the end first", () => {
		expect(panicMessage(() => sliceRange({ start: 7, end: 9 }, 5))).toBe("range end index 9 out of range for slice of length 5");
		expect(panicMessage(() => sliceRange({ start: 6, end: 5 }, 5))).toBe("range start index 6 out of range for slice of length 5");
		const empty: readonly [Bound<number>, Bound<number>] = [excluded(3), excluded(3)];
		const open: readonly [Bound<number>, Bound<number>] = [excluded(0), unbounded];
		// Rust reports an excluded start at its end through `slice_index_fail(3, 3, 5)`, whose
		// last check says the end is out of range.
		expect(panicMessage(() => sliceRange(range(empty, PairRangeBounds<number>()), 5))).toBe("range end index 3 out of range for slice of length 5");
		expect(sliceRange(range(open, PairRangeBounds<number>()), 5)).toEqual([1, 5]);
	});

	it("index a pair of bounds as slice::range checks it", () => {
		const bounds: readonly [Bound<number>, Bound<number>] = [excluded(1), excluded(9)];
		const pair = range(bounds, PairRangeBounds<number>());
		expect(panicMessage(() => indexedRange(pair, 5))).toBe("range end index 9 out of range for slice of length 5");
		expect(tryIndexedRange(pair, 5)).toBeNull();
	});
});
