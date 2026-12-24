import { describe, expect, it } from "vitest";
import { cloneText } from "../src/iter/clone.ts";
import { MapIter } from "../src/iter/iter.ts";
import { address, storage } from "../src/ptr/ptr.ts";
import { sliceAddress } from "../src/ptr/slices.ts";
import { charIndicesAsStr, charIndicesOffset, charIndicesOffsetWide } from "../src/str/char-indices.ts";
import { charIndices } from "../src/str/iterators.ts";
import {
	placedCharIndices,
	placedCharIndicesAsStr,
	placedChars,
	placedCharsAsStr,
	placedFromUtf8,
	placedFromUtf8Lossy,
	placedFromUtf8Unchecked,
	placedUtf8ChunkValid,
	placedUtf8Chunks,
} from "../src/str/placed-made.ts";
import { placedText } from "../src/str/placed.ts";
import { RustString } from "../src/string/rust-string.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";

const BYTE = { size: 1, align: 1 };

describe("text made of bytes", () => {
	it("lies where the bytes do, of a whole array and of a range of one", () => {
		const bytes = [...new TextEncoder().encode("made of bytes")];
		const whole = placedFromUtf8(bytes);
		expect(whole.ok && whole.value.v).toBe("made of bytes");
		expect(whole.ok && address(whole.value)).toBe(sliceAddress(bytes, BYTE));
		const tail = placedFromUtf8(new SliceMut(bytes, 5, bytes.length));
		expect(tail.ok && tail.value.v).toBe("of bytes");
		expect(tail.ok && address(tail.value)).toBe(sliceAddress(bytes, BYTE) + 5n);
		const unchecked = placedFromUtf8Unchecked(new SliceMut(bytes, 8, bytes.length));
		expect(unchecked.v).toBe("bytes");
		expect(address(unchecked)).toBe(sliceAddress(bytes, BYTE) + 8n);
	});

	it("lies where an array borrowed whole does", () => {
		const lying = storage(4n);
		const made = placedFromUtf8Unchecked([0x61, 0x62, 0x63, 0x64], lying);
		expect(made.v).toBe("abcd");
		expect(address(made)).toBe(lying.address);
	});

	it("gives where bytes stop being UTF-8, as text that is not", () => {
		const made = placedFromUtf8([0x66, 0xff]);
		expect(made.ok).toBe(false);
		expect(!made.ok && made.error.validUpTo).toBe(1);
	});

	it("is borrowed by a lossy conversion where it is all valid, where the bytes lie", () => {
		const bytes = [0x6f, 0x6b];
		const borrowed = placedFromUtf8Lossy(bytes);
		expect(borrowed.tag === "Borrowed" && borrowed[0].v).toBe("ok");
		expect(borrowed.tag === "Borrowed" && address(borrowed[0])).toBe(sliceAddress(bytes, BYTE));
		const owned = placedFromUtf8Lossy([0x6f, 0xff]);
		expect(owned.tag === "Owned" && owned[0].text).toBe("o\u{fffd}");
	});

	it("lies, each valid run of it, where its bytes do", () => {
		const bytes = [0x61, 0x62, 0xff, 0x63];
		const chunks = placedUtf8Chunks(new SliceMut(bytes, 1, bytes.length));
		const first = chunks.next();
		const second = chunks.next();
		expect(first === null ? null : placedUtf8ChunkValid(first).v).toBe("b");
		expect(first === null ? null : address(placedUtf8ChunkValid(first))).toBe(sliceAddress(bytes, BYTE) + 1n);
		expect(second === null ? null : address(placedUtf8ChunkValid(second))).toBe(sliceAddress(bytes, BYTE) + 3n);
	});
});

describe("what characters have left", () => {
	it("lies past where the text does by the characters given from the front", () => {
		const text = placedText(new RustString("añb€c", 8, 8));
		const start = address(text);
		const characters = placedChars(text);
		expect(address(placedCharsAsStr(characters))).toBe(start);
		characters.next();
		characters.next();
		characters.nextBack();
		const left = placedCharsAsStr(characters);
		expect(left.v).toBe("b€");
		expect(address(left)).toBe(start + 3n);
	});

	it("lies where it did in a clone of the characters", () => {
		const text = placedText(new RustString("añb€c", 8, 8));
		const start = address(text);
		const characters = placedChars(text);
		characters.next();
		characters.next();
		const cloned = cloneText<string>().clone(characters);
		characters.next();
		expect(placedCharsAsStr(cloned).v).toBe("b€c");
		expect(address(placedCharsAsStr(cloned))).toBe(start + 3n);
		expect(address(placedCharsAsStr(characters))).toBe(start + 4n);
		cloned.next();
		expect(address(placedCharsAsStr(cloned))).toBe(start + 4n);
	});

	it("lies in the bytes text made of them is of", () => {
		const bytes = [0x78, 0x79, 0x7a];
		const made = placedFromUtf8(bytes);
		if (!made.ok) throw new Error("the bytes are UTF-8");
		const characters = placedChars(made.value);
		characters.next();
		expect(address(placedCharsAsStr(characters))).toBe(sliceAddress(bytes, BYTE) + 1n);
	});
});

describe("what char_indices has left", () => {
	it("is the text left, and the next character from the front starts at its offset", () => {
		const indices = charIndices("añb€c");
		expect(charIndicesOffset(indices)).toBe(0);
		indices.next();
		indices.next();
		indices.nextBack();
		expect(charIndicesAsStr(indices)).toBe("b€");
		expect(charIndicesOffset(indices)).toBe(3);
		expect(charIndicesOffsetWide(indices)).toBe(3n);
		indices.next();
		indices.next();
		expect(charIndicesAsStr(indices)).toBe("");
		expect(charIndicesOffset(indices)).toBe(7);
	});

	it("keeps its offset in a clone that has nothing left, and through a mapping of it", () => {
		const indices = charIndices("ab");
		indices.next();
		indices.next();
		const cloned = cloneText<[number, string]>().clone(indices);
		expect(charIndicesOffset(cloned)).toBe(2);
		const mapped = new MapIter(charIndices("xy"), (entry: [number, string]) => entry);
		expect(charIndicesAsStr(mapped)).toBe("xy");
	});

	it("lies past where the text does by the characters given from the front", () => {
		const text = placedText(new RustString("añb", 4, 4));
		const indices = placedCharIndices(text);
		indices.next();
		const left = placedCharIndicesAsStr(indices);
		expect(left.v).toBe("ñb");
		expect(address(left)).toBe(address(text) + 1n);
	});
});
