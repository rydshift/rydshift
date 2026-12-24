import { describe, expect, it } from "vitest";
import { boxed as boxedWire } from "../src/island/boxed.ts";
import { u32 } from "../src/island/codec.ts";
import { finish, Reader, Writer, written } from "../src/island/wire.ts";
import { boxedCell } from "../src/lang/ref.ts";
import { boxFromRaw, boxObject, boxOfObject, boxPlace } from "../src/ptr/boxes.ts";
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
});
