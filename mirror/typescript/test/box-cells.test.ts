import { describe, expect, it } from "vitest";
import { boxed as boxedWire } from "../src/island/boxed.ts";
import { u32 } from "../src/island/codec.ts";
import { finish, Reader, Writer, written } from "../src/island/wire.ts";
import { boxedCell, cell } from "../src/lang/ref.ts";
import { boxFromRaw, boxObject, boxOfObject, boxPlace, CellClone } from "../src/ptr/boxes.ts";
import { address } from "../src/ptr/ptr.ts";

describe("a box that is a cell", () => {
	it("gives up the object in it where the box lies", () => {
		const point = { x: 1 };
		const cell = boxedCell(point);
		const at = boxPlace(cell).address;
		expect(boxObject(cell)).toBe(point);
		expect(address(point)).toBe(at);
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
