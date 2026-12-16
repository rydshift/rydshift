import { describe, expect, it } from "vitest";
import { layout as objectLayout, layoutOfValue } from "../src/lang/dyn.ts";
import type { SortLayout } from "../src/slice/sort/layout.ts";

const layout = (size: number, align: number, name: string): SortLayout => ({
	size,
	align,
	copy: false,
	freeze: true,
	dropFree: true,
	name,
	identity: null,
});

describe("the layout of a value generic code takes", () => {
	const made = layout(24, 8, "core::ops::range::Range<usize>");
	const object = { data: { start: 1, end: 2 }, layout: made, vtable: {} };

	// `size_of_val` of a trait object reaches the layout of the value it was made of.
	it("is a trait object's own where the type is the unsized object's", () => {
		expect(layoutOfValue(layout(0, 1, "dyn core::any::Any"), object)).toBe(made);
	});

	// A pointer to an object is sized, and its size is the pointer's.
	it("is the type's where the type is sized", () => {
		const pointer = layout(16, 8, "&dyn core::any::Any");
		expect(layoutOfValue(pointer, object)).toBe(pointer);
	});

	it("is the type's where the value is no object", () => {
		const unit = layout(0, 1, "()");
		expect(layoutOfValue(unit, undefined)).toBe(unit);
	});
});

describe("the layout of a sized trait object", () => {
	const made = layout(4, 4, "u32");

	// `size_of_val` of an object typed as its erased vtable reads the object's own layout.
	it("is the layout it was made with, whatever its type says", () => {
		const erased: unknown = { data: 4, layout: made, vtable: {} };
		expect(objectLayout(erased)).toBe(made);
	});

	it("is an error where the value carries none", () => {
		expect(() => objectLayout({ data: 4, vtable: {} })).toThrow("rydshift: a sized trait object has no layout");
	});
});
