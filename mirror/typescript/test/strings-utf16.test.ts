import { describe, expect, it } from "vitest";
import { charIndices } from "../src/str/iterators.ts";
import { find, get, isCharBoundary, slice } from "../src/str/str.ts";
import { insert } from "../src/str/mutation.ts";
import { measureInUtf16, textLength } from "../src/str/utf8.ts";

// The measure is the program's, set once by its modules, so these run in order: bytes first.
describe("text measured in UTF-16 code units", () => {
	const text = "héllo 🦀!";

	it("is measured in UTF-8 bytes by default, as Rust measures it", () => {
		expect(textLength(text)).toBe(12);
		expect(find(text, "🦀")).toEqual(7);
	});

	it("measures, searches, slices and changes text in code units once the program says so", () => {
		measureInUtf16();
		expect(textLength(text)).toBe(9);
		expect(find(text, "🦀")).toEqual(6);
		expect(slice(text, 1, 5)).toBe("éllo");
		expect(insert(text, 6, "a")).toBe("héllo a🦀!");
		expect([...charIndices(text).items].map(([index]) => index)).toEqual([0, 1, 2, 3, 4, 5, 6, 8]);
	});

	it("finds no boundary inside a character of two code units", () => {
		expect(isCharBoundary(text, 6)).toBe(true);
		expect(isCharBoundary(text, 7)).toBe(false);
		expect(get(text, 6, 7)).toBe(null);
		expect(() => slice(text, 0, 7)).toThrow("not a char boundary");
	});
});
