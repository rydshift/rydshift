import { describe, expect, it } from "vitest";
import { CloneComponents } from "../src/path/records.ts";
import { fromText, ofText } from "../src/path/os-str.ts";
import {
	placedFromBytes,
	placedOfText,
	placedSliceEncodedBytes,
	placedSplitAt,
	placedSplitAtChecked,
	placedToStr,
	placedToStringLossy,
	placedToStringLossyHeld,
	placedTryIntoStr,
} from "../src/path/placed-os-str.ts";
import {
	placedAncestors,
	placedComponentBytes,
	placedComponents,
	placedExtension,
	placedFileName,
	placedFilePrefix,
	placedFileStem,
	placedIter,
	placedParent,
	placedStripPrefix,
	placedTrimPrefix,
	placedTrimTrailingSep,
} from "../src/path/placed-paths.ts";
import {
	placedFromBytesUntilNul,
	placedFromBytesWithNul,
	PlacedIndexFromCStr,
	placedToBytes,
	placedToStr as placedCToStr,
	placedToStringLossy as placedCToStringLossy,
} from "../src/ffi/placed-c-str.ts";
import { literal } from "../src/ffi/c-str.ts";
import { address, storage } from "../src/ptr/ptr.ts";
import { sliceAddress } from "../src/ptr/slices.ts";
import { literalText, placedText } from "../src/str/placed.ts";
import { RustString } from "../src/string/rust-string.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";
import type { Ref } from "../src/lang/ref.ts";
import type { OsBytes } from "../src/path/os-str.ts";

const BYTE = { size: 1, align: 1 };

/** The text `to_str` gives of `bytes`, which must be UTF-8. */
function text(bytes: OsBytes | null): Ref<string> {
	if (bytes === null) throw new Error("the path has the part");
	const made = placedToStr(bytes);
	if (made === null) throw new Error("the bytes are UTF-8");
	return made;
}

describe("operating-system text viewed of text", () => {
	it("lies where the text does, a literal's and a string's", () => {
		const lying = storage(12n);
		const written = literalText("dir/file.txt", lying);
		expect(address(text(placedOfText(written)))).toBe(lying.address);
		const owned = new RustString("a/b", 3, 8);
		const viewed = placedOfText(owned);
		expect(text(viewed).v).toBe("a/b");
		expect(address(text(viewed))).toBe(address(placedText(owned)));
	});

	it("keeps no place of text read off its reference", () => {
		expect(placedOfText("plain")).toEqual(ofText("plain"));
	});

	it("gives the text of an owned buffer where its elements lie", () => {
		const buffer = fromText("x/y");
		expect(address(text(buffer))).toBe(sliceAddress(buffer, BYTE));
	});

	it("gives none, an error or an owned string where the bytes are not UTF-8", () => {
		expect(placedToStr([0x66, 0xff])).toBe(null);
		const tried = placedTryIntoStr([0xff]);
		expect(tried.ok).toBe(false);
		const owned = placedToStringLossy([0x6f, 0xff]);
		expect(owned.tag === "Owned" && owned[0]).toBe("o\u{fffd}");
	});

	it("is borrowed by a lossy conversion, and tried, where the bytes lie", () => {
		const bytes = placedOfText(literalText("ok", storage(2n)));
		const borrowed = placedToStringLossy(bytes);
		expect(borrowed.tag === "Borrowed" && address(borrowed[0])).toBe(address(text(bytes)));
		const held = placedToStringLossyHeld(bytes);
		expect(held.tag === "Borrowed" && held[0].v).toBe("ok");
		const tried = placedTryIntoStr(bytes);
		expect(tried.ok && address(tried.value)).toBe(address(text(bytes)));
	});
});

describe("operating-system text viewed of bytes", () => {
	it("lies where the bytes do, of a whole array, a range of one and an array borrowed whole", () => {
		const bytes = [0x61, 0x62, 0x63, 0x64];
		expect(address(text(placedFromBytes(bytes)))).toBe(sliceAddress(bytes, BYTE));
		const tail = placedFromBytes(new SliceMut(bytes, 2, 4));
		expect(text(tail).v).toBe("cd");
		expect(address(text(tail))).toBe(sliceAddress(bytes, BYTE) + 2n);
		const lying = storage(2n);
		expect(address(text(placedFromBytes([0x78, 0x79], lying)))).toBe(lying.address);
	});

	it("is split and sliced where each part lies", () => {
		const lying = storage(6n);
		const bytes = placedOfText(literalText("ab/cde", lying));
		const [before, after] = placedSplitAt(bytes, 2);
		expect(address(text(before))).toBe(lying.address);
		expect(address(text(after))).toBe(lying.address + 2n);
		const checked = placedSplitAtChecked(bytes, 3);
		expect(checked === null ? null : address(text(checked[1]))).toBe(lying.address + 3n);
		const sliced = placedSliceEncodedBytes(bytes, { start: 4, end: 6 });
		expect(text(sliced).v).toBe("de");
		expect(address(text(sliced))).toBe(lying.address + 4n);
	});
});

describe("the parts of a path", () => {
	const lying = storage(16n);
	const path = placedOfText(literalText("/dir/stem.tar.gz", lying));

	it("lie where they do in the path", () => {
		expect(address(text(placedParent(path)))).toBe(lying.address);
		expect(text(placedFileName(path)).v).toBe("stem.tar.gz");
		expect(address(text(placedFileName(path)))).toBe(lying.address + 5n);
		expect(address(text(placedFileStem(path)))).toBe(lying.address + 5n);
		expect(address(text(placedFilePrefix(path)))).toBe(lying.address + 5n);
		expect(text(placedExtension(path)).v).toBe("gz");
		expect(address(text(placedExtension(path)))).toBe(lying.address + 14n);
	});

	it("left past a prefix lie where they do, trimmed of separators at the end", () => {
		const trailing = storage(7n);
		const bytes = placedOfText(literalText("a/b/c//", trailing));
		const stripped = placedStripPrefix(bytes, ofText("a"));
		expect(stripped.ok && text(stripped.value).v).toBe("b/c");
		expect(stripped.ok && address(text(stripped.value))).toBe(trailing.address + 2n);
		expect(placedStripPrefix(bytes, ofText("b")).ok).toBe(false);
		expect(address(text(placedTrimPrefix(bytes, ofText("a/b"))))).toBe(trailing.address + 4n);
		expect(placedTrimPrefix(bytes, ofText("x"))).toBe(bytes);
		const trimmed = placedTrimTrailingSep(bytes);
		expect(text(trimmed).v).toBe("a/b/c");
		expect(address(text(trimmed))).toBe(trailing.address);
	});

	it("as components lie where they do, from either end, in a clone and as what is left", () => {
		const components = placedComponents(path);
		expect(components.next()?.tag).toBe("RootDir");
		const named = components.next();
		expect(named !== null && named.tag === "Normal" ? address(text(named[0])) : null).toBe(lying.address + 1n);
		const cloned = CloneComponents.clone(components);
		const last = cloned.nextBack();
		expect(last !== null && last.tag === "Normal" ? address(text(last[0])) : null).toBe(lying.address + 5n);
		expect(address(text(components.asPath()))).toBe(lying.address + 5n);
	});

	it("as an iterator lie where they do, a root as its literal, the same each time", () => {
		const parts = placedIter(path);
		const root = parts.next();
		expect(root).toBe(placedComponentBytes({ tag: "RootDir" }));
		expect(address(text(parts.next()))).toBe(lying.address + 1n);
		expect(address(text(parts.clone().next()))).toBe(lying.address + 5n);
		expect(address(text(parts.asPath()))).toBe(lying.address + 5n);
	});

	it("as ancestors each lie where the path starts", () => {
		const ancestors = placedAncestors(path);
		expect(ancestors.next()).toBe(path);
		expect(address(text(ancestors.clone().next()))).toBe(lying.address);
		expect(text(ancestors.next()).v).toBe("/dir");
		expect(address(text(ancestors.next()))).toBe(lying.address);
		expect(ancestors.next()).toBe(null);
	});
});

describe("a C string's text", () => {
	it("lies where the bytes it was made of do", () => {
		const bytes = [0x68, 0x69, 0x00];
		const made = placedFromBytesWithNul(new SliceMut(bytes, 0, 3));
		if (!made.ok) throw new Error("the bytes end with their one nul");
		const viewed = placedCToStr(made.value);
		expect(viewed.ok && viewed.value.v).toBe("hi");
		expect(viewed.ok && address(viewed.value)).toBe(sliceAddress(bytes, BYTE));
		const lying = storage(4n);
		const until = placedFromBytesUntilNul([0x61, 0x00, 0x62, 0x00], lying);
		const untilText = until.ok ? placedCToStr(until.value) : null;
		expect(untilText !== null && untilText.ok && address(untilText.value)).toBe(lying.address);
		expect(placedFromBytesWithNul([0x61, 0x00, 0x62]).ok).toBe(false);
	});

	it("lies where the C string does, from a position, and its bytes before the nul", () => {
		const cString = literal([0x61, 0xc3, 0xb1, 0x00]);
		const lies = sliceAddress(cString, BYTE);
		const whole = placedCToStr(cString);
		expect(whole.ok && address(whole.value)).toBe(lies);
		expect(sliceAddress(placedToBytes(cString), BYTE)).toBe(lies);
		const from = PlacedIndexFromCStr.index(cString, { start: 1 });
		const fromText = placedCToStr(from);
		expect(fromText.ok && fromText.value.v).toBe("ñ");
		expect(fromText.ok && address(fromText.value)).toBe(lies + 1n);
		const lossy = placedCToStringLossy(cString);
		expect(lossy.tag === "Borrowed" && address(lossy[0])).toBe(lies);
		const invalid = placedCToStr(literal([0xff, 0x00]));
		expect(invalid.ok).toBe(false);
	});
});
