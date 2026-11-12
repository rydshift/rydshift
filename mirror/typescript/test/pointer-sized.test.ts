import { describe, expect, it } from "vitest";
import { enumerate, enumerateWide } from "../src/iter/adapters.ts";
import { ArrayIter } from "../src/iter/iter.ts";
import { fromRecordWide } from "../src/iter/sources.ts";
import { RustPanic } from "../src/lang/panic.ts";
import { iterator, narrow, narrowRange, narrowSigned, pair, range, same, triple, tuple, wide, wideSigned } from "../src/num/integer/crossing.ts";
import { charIndicesWide } from "../src/str/iterators.ts";
import { matchIndicesWide, rmatchIndicesWide } from "../src/str/pieces.ts";

describe("a pointer-sized integer crossing between a crate of bigints and the runtime", () => {
	it("crosses exactly up to 2^53, and at each type's ends", () => {
		expect(wide(9_007_199_254_740_991)).toBe(9_007_199_254_740_991n);
		expect(narrow(9_007_199_254_740_991n)).toBe(9_007_199_254_740_991);
		expect(wide(2 ** 64)).toBe(18446744073709551615n);
		expect(narrow(18446744073709551615n)).toBe(2 ** 64);
		expect(wideSigned(2 ** 63)).toBe(9223372036854775807n);
		expect(wideSigned(-(2 ** 63))).toBe(-9223372036854775808n);
		expect(narrowSigned(-9223372036854775808n)).toBe(-(2 ** 63));
		expect(narrowSigned(-5n)).toBe(-5);
	});

	it("panics where the runtime would count with a value a number does not hold", () => {
		expect(() => narrow(9_007_199_254_740_993n)).toThrow(RustPanic);
		expect(() => narrowSigned(-9_007_199_254_740_993n)).toThrow("counts in numbers");
	});

	it("crosses the fields of a tuple it is told to, and keeps the rest", () => {
		expect(pair([3, null], wide, same)).toStrictEqual([3n, null]);
		expect(triple([1, "a", 2], wide, same, wide)).toStrictEqual([1n, "a", 2n]);
		const held: readonly [number, string, number, null] = [1, "a", 2, null];
		expect(tuple(held, wide, same, wide, same)).toStrictEqual([1n, "a", 2n, null]);
	});

	it("reads a range of bigints as the runtime's range of numbers", () => {
		const bounds = { start: 2n, end: 5n, inclusive: false, exhausted: false };
		expect(narrowRange(bounds)).toStrictEqual({ start: 2, end: 5, inclusive: false, exhausted: false });
		const open = { start: null, end: 4n, inclusive: true, exhausted: false, pair: true };
		expect(narrowRange(open)).toStrictEqual({ start: null, end: 4, inclusive: true, exhausted: false, pair: true });
		expect(range({ start: 2, end: 5, inclusive: false, exhausted: false }, wide)).toStrictEqual({ start: 2n, end: 5n, inclusive: false, exhausted: false });
	});

	it("crosses every item of an iterator", () => {
		expect([...iterator(new ArrayIter([2, 5]), wide)]).toStrictEqual([2n, 5n]);
	});
});

describe("the iterators whose items hold a usize, for a crate of bigints", () => {
	it("count in bigints, forward and back", () => {
		expect([...enumerateWide(new ArrayIter(["a", "b", "c"]))]).toStrictEqual([[0n, "a"], [1n, "b"], [2n, "c"]]);
		const both = enumerateWide(new ArrayIter(["a", "b", "c"]));
		expect([both.next(), both.nextBack()]).toStrictEqual([[0n, "a"], [2n, "c"]]);
		expect([...enumerate(new ArrayIter(["a"]))]).toStrictEqual([[0, "a"]]);
	});

	it("give the byte offsets of text as bigints", () => {
		expect([...charIndicesWide("aé€")]).toStrictEqual([[0n, "a"], [1n, "é"], [3n, "€"]]);
		expect([...matchIndicesWide("abcabc", "bc", "str")]).toStrictEqual([[1n, "bc"], [4n, "bc"]]);
		expect([...rmatchIndicesWide("abcabc", "bc", "str")]).toStrictEqual([[4n, "bc"], [1n, "bc"]]);
	});

	it("make an iterator of a record whose hints are bigints, counting them in numbers", () => {
		const record = {
			next: (iterator: { left: number }) => (iterator.left > 0 ? (iterator.left -= 1, iterator.left) : null),
			sizeHint: (iterator: { left: number }): [bigint, bigint | null] => [BigInt(iterator.left), BigInt(iterator.left)],
			len: (iterator: { left: number }) => BigInt(iterator.left),
		};
		const made = fromRecordWide({ left: 2 }, record);
		expect(made.sizeHint()).toStrictEqual([2, 2]);
		expect(made.len()).toBe(2);
		expect([...made]).toStrictEqual([1, 0]);
	});
});
