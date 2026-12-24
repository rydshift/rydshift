import { describe, expect, it } from "vitest";
import { address, storage, wrapping, wrappingText } from "../src/ptr/ptr.ts";
import { sliceAddress, wrappingSlice } from "../src/ptr/slices.ts";
import type { SortLayout } from "../src/slice/sort/layout.ts";
import { literalText } from "../src/str/placed.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";

const WORD: SortLayout = { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "u32", identity: null };

describe("a pointer made one to a struct that ends in what it points at", () => {
	it("of a slice, lies where the slice's first element does", () => {
		const words = [1, 2, 3, 4];
		const tail = new SliceMut(words, 1, 4);
		const made = wrappingSlice({ marker: undefined, words: tail }, tail, WORD);
		expect(address(made)).toBe(sliceAddress(tail, WORD));
		expect(address(made) - sliceAddress(words, WORD)).toBe(4n);
		expect(made.words).toBe(tail);
	});

	it("of text, reads and writes the text where it lies", () => {
		const lying = storage(4n);
		const text = literalText("name", lying);
		const made = wrappingText({ outer: { name: "" } }, text, ["outer", "name"]);
		expect(made.outer.name).toBe("name");
		made.outer.name = "NAME";
		expect(text.v).toBe("NAME");
		expect(address(made)).toBe(lying.address);
	});

	it("of text, refuses a path to no struct", () => {
		const text = literalText("name", storage(4n));
		expect(() => wrappingText({ name: "" }, text, [])).toThrow();
		expect(() => wrappingText({ name: "" }, text, ["missing", "name"])).toThrow();
	});

	it("of a trait object, lies where the object's data does", () => {
		const data = { side: 2 };
		const object = { data, vtable: {} };
		const made = wrapping({ shown: object }, object);
		expect(address(made)).toBe(address(data));
	});
});
