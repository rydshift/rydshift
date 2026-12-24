import { describe, expect, it } from "vitest";
import { ThinPartialEq } from "../src/ptr/pointer-traits.ts";
import {
	functionAddress,
	functionAddressNumber,
	overwrite,
	relocated,
	replaceArray,
	swapObjects,
} from "../src/mem/mem.ts";
import { capacity, made } from "../src/vec/capacity.ts";

describe("function addresses", () => {
	it("assigns one stable nonzero address to a function object", () => {
		const functionValue = () => 3;
		const address = functionAddress(functionValue);
		expect(address).not.toBe(0n);
		expect(functionAddress(functionValue)).toBe(address);
		expect(functionAddressNumber(functionValue)).toBe(Number(address));
	});
});

describe("function pointer equality", () => {
	it("holds a function equal to itself and to no other", () => {
		const doubled = (value: number) => value * 2;
		const tripled = (value: number) => value * 3;
		expect(ThinPartialEq<(value: number) => number>().eq(doubled, doubled)).toBe(true);
		expect(ThinPartialEq<(value: number) => number>().eq(doubled, tripled)).toBe(false);
	});
});

describe("a place raw pointers are made of", () => {
	it("takes what is assigned in the object it holds", () => {
		const place = { value: 1 };
		expect(overwrite(place, { value: 2 })).toBe(place);
		expect(place).toEqual({ value: 2 });
	});

	it("holds what it is assigned where it held nothing", () => {
		const value = { value: 1 };
		expect(overwrite(undefined, value)).toBe(value);
	});

	it("keeps the objects of its kept parts as well", () => {
		const inner = { value: 1 };
		const place = { inner, other: { value: 2 } };
		const other = { value: 4 };
		overwrite(place, { inner: { value: 3 }, other }, [["inner", []]]);
		expect(place.inner).toBe(inner);
		expect(inner.value).toBe(3);
		expect(place.other).toBe(other);
	});

	it("keeps every element of an array", () => {
		const first = { value: 1 };
		const place = [first, { value: 2 }];
		overwrite(place, [{ value: 3 }, { value: 4 }], [[null, []]]);
		expect(place[0]).toBe(first);
		expect(place).toEqual([{ value: 3 }, { value: 4 }]);
	});

	it("gives up objects of its own", () => {
		const place = { inner: { value: 1 }, values: [1, 2] };
		const moved = relocated(place, [["inner", []]]);
		expect(moved).not.toBe(place);
		expect(moved.inner).not.toBe(place.inner);
		overwrite(place, { inner: { value: 5 }, values: [] }, [["inner", []]]);
		expect(moved).toEqual({ inner: { value: 1 }, values: [1, 2] });
	});
});

describe("a vector replaced in place", () => {
	const layout = { size: 4, align: 4 };

	it("hands its capacity on with its elements", () => {
		const place = made([1, 2], layout, 8);
		const previous = replaceArray(place, made([3], layout, 2));
		expect([capacity(previous), capacity(place)]).toEqual([8, 2]);
		expect([previous, place]).toEqual([[1, 2], [3]]);
	});

	it("swaps capacities", () => {
		const left = made([1], layout, 4);
		const right = made([2, 3], layout, 6);
		swapObjects(left, right);
		expect([left, right]).toEqual([[2, 3], [1]]);
		expect([capacity(left), capacity(right)]).toEqual([6, 4]);
	});
});
