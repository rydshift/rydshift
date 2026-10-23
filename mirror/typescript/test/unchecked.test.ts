import { describe, expect, it } from "vitest";
import { Option, Result, Vec, some } from "../src/index.ts";
import type { OptionType } from "../src/index.ts";

// What `bounds = "unchecked"` calls: each takes the author's word that what it reaches is
// there, and does what Rust's checked form does whenever the word holds.
describe("indexing on the author's word", () => {
	it("reads and writes an element of an array and of a view of one", () => {
		const values = [10, 20, 30, 40];
		expect(Vec.indexUnchecked(values, 2)).toBe(30);
		const view = Vec.sliceMut(values, 1, 3);
		expect(Vec.indexUnchecked(view, 1)).toBe(30);
		Vec.indexMutUnchecked(view, 0).v = 21;
		Vec.indexMutUnchecked(values, 3).v = 41;
		expect(values).toEqual([10, 21, 30, 41]);
	});
});

describe("unwrapping on the author's word", () => {
	it("gives an option's payload, bare or boxed", () => {
		expect(Option.unwrapUnchecked(some(5))).toBe(5);
		const nested: OptionType<OptionType<number>> = some(some(7));
		expect(Option.unwrapUnchecked(Option.unwrapUnchecked(nested))).toBe(7);
		expect(Option.unwrapUnchecked(some<OptionType<number>>(null))).toBe(null);
		expect(Option.expectUnchecked(some("there"), "a message never shown")).toBe("there");
	});

	it("gives a result's value or its error", () => {
		expect(Result.unwrapUnchecked({ ok: true, value: 3 })).toBe(3);
		expect(Result.unwrapErrUnchecked({ ok: false, error: "no" })).toBe("no");
		expect(Result.expectUnchecked({ ok: true, value: 4 }, "never shown")).toBe(4);
		expect(Result.expectErrUnchecked({ ok: false, error: 6 }, "never shown")).toBe(6);
	});
});
