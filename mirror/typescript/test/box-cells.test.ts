import { describe, expect, it } from "vitest";
import { boxed as boxedWire } from "../src/island/boxed.ts";
import { u32 } from "../src/island/codec.ts";
import { finish, Reader, Writer, written } from "../src/island/wire.ts";
import { boxedCell, cell, deref, type Ref, ref } from "../src/lang/ref.ts";
import { boxFromRaw, boxObject, boxOfObject, boxPlace, CellClone, laidBox } from "../src/ptr/boxes.ts";
import { rowAddress } from "../src/lang/address.ts";
import { genericPlace } from "../src/ptr/handed.ts";
import { address, keptGeneric, placedValueGeneric } from "../src/ptr/ptr.ts";

describe("a box that is a cell", () => {
	it("gives up the object in it where the box lies", () => {
		const point = { x: 1 };
		const cell = boxedCell(point);
		const at = boxPlace(cell).address;
		expect(boxObject(cell)).toBe(point);
		expect(address(point)).toBe(at);
	});

	it("gives up the object in it through the place that holds the box", () => {
		const point = { x: 1 };
		let boxed = boxedCell(point);
		const place = ref(() => boxed, (value) => {
			boxed = value;
		});
		expect(boxObject(place)).toBe(point);
		expect(address(point)).toBe(boxPlace(boxed).address);
	});

	it("of a slice lies where its elements do, once those are laid out", () => {
		const slice = [1, 2, 3];
		expect(() => boxPlace(slice)).toThrow("the address of a boxed slice no code laid out");
		expect(laidBox(slice, 4n, 4n)).toBe(slice);
		expect(boxPlace(slice).address).toBe(rowAddress(slice, 4n, 4n));
		const place = boxedCell([4, 5]);
		expect(laidBox(place, 4n, 4n)).toBe(place);
		expect(boxPlace(place.v).address).toBe(rowAddress(place.v, 4n, 4n));
	});

	it("has no place where generic code holds its value", () => {
		expect(() => boxPlace("text")).toThrow("the address of a box held as its value");
	});

	it("is made again of an object's pointer where the object lies", () => {
		const cell = boxedCell({ x: 2 });
		const at = boxPlace(cell).address;
		const object = boxObject(cell);
		const back = boxOfObject(object);
		expect(back.v).toBe(object);
		expect(boxPlace(back).address).toBe(at);
		expect(address(boxObject(back))).toBe(at);
	});

	it("is itself where a pointer generic code made of it is taken back", () => {
		const cell = boxedCell(5);
		expect(boxFromRaw(cell).v).toBe(5);
	});

	it("crosses to an island as what it holds", () => {
		const wire = boxedWire(u32);
		const writer = new Writer();
		wire.encode(writer, boxedCell(9));
		const reader = new Reader(written(writer).slice());
		expect(wire.decode(reader).v).toBe(9);
		finish(reader);
	});

	it("is cloned as a box of its own", () => {
		const held = boxedCell(5);
		const clone = CellClone<number>({ clone: (value) => value + 1 }).clone(held);
		expect(clone.v).toBe(6);
		expect(held.v).toBe(5);
		expect(boxPlace(clone).address).not.toBe(boxPlace(held).address);
	});

	it("is cloned over in the cell it is, what that held dropped", () => {
		const held = boxedCell(5);
		const at = boxPlace(held).address;
		const dropped: number[] = [];
		const record = CellClone<number>({ clone: (value) => value + 1 }, (value) => { dropped.push(value); });
		const variable = cell(held);
		record.cloneFrom?.(variable, boxedCell(8));
		expect(variable.v).toBe(held);
		expect(held.v).toBe(9);
		expect(dropped).toEqual([5]);
		expect(boxPlace(held).address).toBe(at);
	});
});

describe("a reference to a value of a type parameter's", () => {
	it("is an object itself, at its place, and the `Ref` of any other value's", () => {
		const cell = boxedCell({ x: 1 });
		const place = boxPlace(cell);
		const object = placedValueGeneric(cell.v, place);
		expect(object).toBe(cell.v);
		expect(address(cell.v)).toBe(place.address);
		const number = placedValueGeneric(7, place);
		expect(deref(number)).toBe(7);
		expect(genericPlace(number)?.address).toBe(place.address);
	});

	it("refers to a reference the value is, and has no place where none is known", () => {
		const held = boxedCell(3);
		expect(deref<Ref<number>>(placedValueGeneric(held, boxPlace(held)))).toBe(held);
		expect(genericPlace(placedValueGeneric(7))).toBeUndefined();
	});

	it("is what code hands of it, a value the `Ref` of no place", () => {
		const point = { x: 1 };
		const held = boxedCell(3);
		expect(keptGeneric(point)).toBe(point);
		expect(keptGeneric(held)).toBe(held);
		expect(deref(keptGeneric(5))).toBe(5);
	});
});
