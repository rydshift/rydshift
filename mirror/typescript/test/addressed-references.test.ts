import { describe, expect, it } from "vitest";
import { cell, indexRef, isRef, laidOutElement, type Ref } from "../src/lang/ref.ts";
import { placedPartialEq, placedPartialOrd } from "../src/lang/ref-record.ts";
import type { PartialEq, PartialOrd } from "../src/lang/traits.ts";
import { adapted, address, fixed, kept, laidOut, placeAddress, placed, storage } from "../src/ptr/ptr.ts";
import { elementsObject, elementsPointer, sliceAddress } from "../src/ptr/slices.ts";
import type { SortLayout } from "../src/slice/sort/layout.ts";
import { made } from "../src/vec/capacity.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";

const order = (left: number, right: number) => left < right ? "Less" : left > right ? "Greater" : "Equal";
const NumberEq: PartialEq<number> = { eq: (left, right) => left === right };
const NumberOrd: PartialOrd<number> = { partialCmp: order };

describe("kept references", () => {
	it("keeps a reference it is handed and fixes a value", () => {
		const lying = placed(fixed(3), storage(4n));
		expect(kept(lying)).toBe(lying);
		const made = kept(5);
		expect(isRef(made)).toBe(true);
		expect(made.v).toBe(5);
	});
});

describe("adapted functions", () => {
	it("reads the value at a valued position and keeps a reference at a kept one", () => {
		const handed: unknown[] = [];
		const called = (value: number, reference: Ref<number>, other: string): number => {
			handed.push(value, isRef(reference), other);
			return value + reference.v;
		};
		const made = adapted(called, [0], [1], false);
		expect(made(cell(2), 3, "x")).toBe(5);
		expect(handed).toEqual([2, true, "x"]);
		const lying = placed(fixed(4), storage(4n));
		const seen: Ref<number>[] = [];
		adapted((reference: Ref<number>) => { seen.push(reference); }, [], [0], false)(lying);
		expect(seen).toEqual([lying]);
	});

	it("makes a reference of the value a function gives where its callers keep one", () => {
		const made = adapted(() => 7, [], [], true);
		const given = made();
		expect(isRef(given)).toBe(true);
		if (!isRef(given)) return;
		expect(given.v).toBe(7);
	});

	it("is one function for each adaptation of a function", () => {
		const called = (value: number) => value;
		expect(adapted(called, [0], [], false)).toBe(adapted(called, [0], [], false));
		expect(adapted(called, [0], [], false)).not.toBe(adapted(called, [], [0], false));
	});
});

describe("laid-out elements", () => {
	it("places an element of an array not yet laid out at its index times the size", () => {
		const values = [1, 2, 3];
		const second = laidOutElement(indexRef(values, 1), 4n, 4n);
		const third = laidOutElement(indexRef(values, 2), 4n, 4n);
		expect(address(third) - address(second)).toBe(4n);
		expect(address(indexRef(values, 0))).toBe(address(second) - 4n);
	});

	it("leaves a reference to a place that is no element as it is", () => {
		const made = cell(1);
		expect(laidOutElement(made, 4n, 4n)).toBe(made);
		expect(placeAddress(made)).toBeUndefined();
	});
});

describe("records of placed references", () => {
	it("compares the values of references and of values alike", () => {
		const equal = placedPartialEq(NumberEq);
		expect(equal.eq(fixed(2), 2)).toBe(true);
		expect(equal.eq(fixed(2), fixed(3))).toBe(false);
		const ne = equal.ne;
		expect(ne).toBeDefined();
		if (ne === undefined) return;
		expect(ne(fixed(2), fixed(3))).toBe(true);
	});

	it("orders the values of references", () => {
		const ordered = placedPartialOrd(NumberOrd);
		expect(ordered.partialCmp(fixed(1), fixed(2))).toBe("Less");
		expect(ordered.partialCmp(3, fixed(2))).toBe("Greater");
	});
});

describe("pointers at the elements of a slice", () => {
	const layout = (size: number, align: number): SortLayout =>
		({ size, align, copy: true, freeze: true, dropFree: true, name: "word", identity: null });
	const WORD = layout(4, 4);

	it("is the reference to the first element, where `&slice[0]` lies", () => {
		const values = [1, 2, 3];
		const pointer = elementsPointer(values, WORD);
		expect(pointer.v).toBe(1);
		expect(address(pointer)).toBe(address(indexRef(values, 0)));
		expect(address(pointer)).toBe(sliceAddress(values, WORD));
		const window = new SliceMut(values, 1, 3);
		const second = elementsPointer(window, WORD);
		second.v = 9;
		expect(values[1]).toBe(9);
		expect(address(second) - address(pointer)).toBe(4n);
	});

	it("lies where the variable that holds an array does", () => {
		const lying = storage(8n);
		const values = laidOut([1, 2], 4n, 4n, lying);
		expect(address(elementsPointer(values, WORD))).toBe(lying.address);
		expect(sliceAddress(values, WORD)).toBe(lying.address);
	});

	it("lies at the alignment where a vector allocated nothing or its elements take no bytes", () => {
		expect(address(elementsPointer([], WORD))).toBe(4n);
		expect(address(elementsPointer([undefined, undefined], layout(0, 1)))).toBe(1n);
		expect(sliceAddress([], { size: 8, align: 8 })).toBe(8n);
	});

	it("lies in the room a vector allocated where it holds nothing yet", () => {
		const room = made<number, typeof WORD>([], WORD, 4);
		const pointer = elementsPointer(room, WORD);
		expect(address(pointer)).not.toBe(4n);
		expect(address(pointer)).toBe(sliceAddress(room, WORD));
	});

	it("is the first object, or an object at where it would lie", () => {
		const first = { weight: 1 };
		expect(elementsObject([first], WORD)).toBe(first);
		const none = elementsObject<{ weight: number }>([], WORD);
		expect(address(none)).toBe(4n);
	});
});
