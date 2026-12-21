import { describe, expect, it } from "vitest";
import { unwrapSome } from "../src/option/option.ts";
import { address, storage } from "../src/ptr/ptr.ts";
import type { RangeBounds } from "../src/ops/range.ts";
import {
	literalText,
	placedGetRange,
	placedSliceRange,
	placedSplitOnce,
	placedStripPrefix,
	placedText,
	placedTrim,
	placedTrimEnd,
	placedTrimStart,
} from "../src/str/placed.ts";
import { RustString } from "../src/string/rust-string.ts";

const from = (start: number): RangeBounds<number> => ({ start, end: null, inclusive: false, exhausted: false });

describe("placed text", () => {
	it("lies in the buffer of its string, the same wherever it is borrowed", () => {
		const owned = new RustString("naïve", 6, 6);
		const text = placedText(owned);
		expect(text.v).toBe("naïve");
		expect(address(placedText(owned))).toBe(address(text));
		const tail = placedSliceRange(text, from(1));
		expect(tail.v).toBe("aïve");
		expect(address(tail)).toBe(address(text) + 1n);
		expect(address(placedSliceRange(owned, from(1)))).toBe(address(tail));
	});

	it("moves where its string is given another capacity", () => {
		const owned = new RustString("ab", 2, 2);
		const before = address(placedText(owned));
		owned.cap = 8;
		expect(address(placedText(owned))).not.toBe(before);
	});

	it("lies at the alignment of a byte where its string has no capacity", () => {
		expect(address(placedText(new RustString("", 0, 0)))).toBe(1n);
	});

	it("keeps where a literal lies", () => {
		const lying = storage(3n);
		expect(address(literalText("abc", lying))).toBe(lying.address);
	});

	it("places what trimming, stripping and splitting leave", () => {
		const text = placedText(new RustString("  a b  ", 7, 7));
		const start = address(text);
		expect(address(placedTrim(text))).toBe(start + 2n);
		expect(address(placedTrimStart(text))).toBe(start + 2n);
		expect(address(placedTrimEnd(text))).toBe(start);
		const stripped = placedStripPrefix(text, "  a");
		expect(stripped === null ? null : address(unwrapSome(stripped))).toBe(start + 3n);
		const halves = placedSplitOnce(text, "b");
		expect(halves === null ? null : address(unwrapSome(halves)[1])).toBe(start + 5n);
		const got = placedGetRange(text, from(4));
		expect(got === null ? null : unwrapSome(got).v).toBe("b  ");
	});
});
