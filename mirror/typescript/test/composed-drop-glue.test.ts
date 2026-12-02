import { describe, expect, it } from "vitest";
import { array, laid, structure, tuple } from "../src/slice/sort/compose.ts";
import { REPR_RUST } from "../src/slice/sort/rust-layout.ts";
import type { SortLayout } from "../src/slice/sort/layout.ts";

const BYTE: SortLayout = { size: 1, align: 1, copy: true, freeze: true, dropFree: true, name: "u8", identity: null };
const TEXT: SortLayout = {
	size: 24,
	align: 8,
	copy: false,
	freeze: true,
	dropFree: false,
	name: "alloc::string::String",
	identity: null,
};

describe("whether a composed type has drop glue", () => {
	it("is none of a tuple only where no part has any", () => {
		expect(tuple([BYTE, BYTE]).dropFree).toBe(true);
		expect(tuple([BYTE, TEXT]).dropFree).toBe(false);
		expect(tuple([]).dropFree).toBe(true);
	});

	it("is none of an array of none, whatever it holds", () => {
		expect(array(TEXT, 0).dropFree).toBe(true);
		expect(array(TEXT, 2).dropFree).toBe(false);
		expect(array(BYTE, 2).dropFree).toBe(true);
	});

	it("is what its flag says of a type rustc lays out whatever its parameters, or of a struct", () => {
		const memory = { size: 24, align: 8 };
		expect(laid(memory, false, true, false, ["Vec<", BYTE, ">"]).dropFree).toBe(false);
		expect(laid(memory, true, true, true, ["ManuallyDrop<", TEXT, ">"]).dropFree).toBe(true);
		expect(laid(memory, [TEXT], true, [TEXT], ["Cell<", TEXT, ">"]).dropFree).toBe(false);
		const traits = { repr: REPR_RUST, hidesNiche: false, copy: [BYTE], freeze: true, name: ["Wrapper<u8>"] };
		expect(structure([BYTE], false, { ...traits, dropFree: [BYTE] }).dropFree).toBe(true);
		expect(structure([TEXT], false, { ...traits, dropFree: [TEXT] }).dropFree).toBe(false);
		expect(structure([BYTE], false, { ...traits, dropFree: false }).dropFree).toBe(false);
	});
});
