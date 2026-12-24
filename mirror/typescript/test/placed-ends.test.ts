import { describe, expect, it } from "vitest";
import { Vec } from "../src/index.ts";
import { unwrapSome } from "../src/option/option.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";

describe("split_first and split_last of a slice whose elements' addresses are read", () => {
	it("give the first element and a view of the rest of the same array", () => {
		const values = [1, 2, 3, 4];
		const [first, rest] = unwrapSome(Vec.splitFirstPlaced(values));
		expect(first).toBe(1);
		expect(rest).toBeInstanceOf(SliceMut);
		expect(rest.array).toBe(values);
		expect([rest.start, rest.end]).toEqual([1, 4]);
	});

	it("give the last element and a view of what comes before it", () => {
		const values = [5, 6, 7];
		const [last, rest] = unwrapSome(Vec.splitLastPlaced(values));
		expect(last).toBe(7);
		expect(rest.array).toBe(values);
		expect([rest.start, rest.end]).toEqual([0, 2]);
	});

	it("view the array a view is of, where they split a view", () => {
		const values = [1, 2, 3, 4, 5];
		const view = Vec.sliceMut(values, 1, 4);
		const [first, rest] = unwrapSome(Vec.splitFirstPlaced(view));
		expect(first).toBe(2);
		expect(rest.array).toBe(values);
		expect([rest.start, rest.end]).toEqual([2, 4]);
		const [last, before] = unwrapSome(Vec.splitLastPlaced(rest));
		expect(last).toBe(4);
		expect([before.start, before.end]).toEqual([2, 3]);
	});

	it("give none of an empty slice", () => {
		expect(Vec.splitFirstPlaced([])).toBeNull();
		expect(Vec.splitLastPlaced(Vec.sliceMut([1], 1, 1))).toBeNull();
	});
});
