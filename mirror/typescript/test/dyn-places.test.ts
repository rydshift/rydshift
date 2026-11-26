import { describe, expect, it } from "vitest";
import { field, lent, place, PLACED, viewed } from "../src/lang/dyn-places.ts";
import { fieldRef, isRef, ref } from "../src/lang/ref.ts";

describe("the places of a trait object's value", () => {
	it("hands a marked object's &mut method a place of its data", () => {
		const object = { data: 2, layout: undefined, vtable: { [PLACED]: true } };
		const placed = place(object);
		expect(isRef(placed)).toBe(true);
		if (isRef(placed)) placed.v = 12;
		expect(object.data).toBe(12);
	});

	it("hands an unmarked object's &mut method its data", () => {
		const value = { count: 1 };
		const object = { data: value, layout: undefined, vtable: {} };
		expect(place(object)).toBe(value);
	});

	it("reads and writes an object made of a Ref through it", () => {
		let value = 2;
		const object = lent(ref(() => value, (written: number) => {
			value = written;
		}), undefined, { [PLACED]: true });
		expect(object.data).toBe(2);
		const placed = place(object);
		if (isRef(placed)) placed.v = 7;
		expect(value).toBe(7);
		expect(object.data).toBe(7);
	});

	it("keeps an object made of what is no Ref as it is", () => {
		const value = { count: 1 };
		expect(lent(value, undefined, {}).data).toBe(value);
	});

	it("writes the unsized last field of a struct in the struct", () => {
		const wrapped: { 0: number; 1: number } = { 0: 1, 1: 2 };
		const object = field(wrapped, 1, { layout: undefined, vtable: { [PLACED]: true } });
		expect(object.data).toBe(2);
		const placed = place(object);
		if (isRef(placed)) placed.v = 12;
		expect(wrapped[1]).toBe(12);
	});

	it("writes an upcast's data in the object it views", () => {
		const source = { data: 3, layout: undefined, vtable: { [PLACED]: true } };
		const upcast = viewed(source, { [PLACED]: true });
		fieldRef(upcast, "data").v = 9;
		expect(source.data).toBe(9);
		expect(upcast.data).toBe(9);
	});
});
