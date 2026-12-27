import { describe, expect, it } from "vitest";
import { arg } from "../src/fmt/arguments.ts";
import { DisplayBool } from "../src/bool/bool.ts";
import { DisplayChar } from "../src/char/char.ts";
import { DisplayStr } from "../src/str/records.ts";
import { Display as DisplayI32 } from "../src/num/integer/namespaces/i32.ts";
import { of } from "../src/iter/sources.ts";
import { Iter } from "../src/iter/iter.ts";
import type { OptionType } from "../src/option/index.ts";
import { cell } from "../src/lang/ref.ts";
import {
	capacity,
	clear,
	collectChars,
	collectStrings,
	collectStrs,
	concat,
	concatBorrowed,
	format,
	from,
	fromUtf8Unchecked,
	fromUtf8Lossy,
	insert,
	insertStr,
	join,
	joinBorrowed,
	lentStr,
	new as newString,
	push,
	pushStr,
	replace,
	replacen,
	reserve,
	reserveExact,
	shrinkTo,
	shrinkToFit,
	splitOff,
	extendStrs,
	toLowercase,
	toString,
	toUppercase,
	unspecialized,
	withCapacity,
} from "../src/string/namespaces/rust-string.ts";
import { made } from "../src/vec/capacity.ts";

class FoldOnlyStrings extends Iter<string> {
	next(): OptionType<string> { throw new Error("next must not be called"); }
	override fold<Accumulated>(initial: Accumulated, folder: (accumulated: Accumulated, value: string) => Accumulated): Accumulated {
		return folder(folder(initial, "ab"), "c");
	}
}

describe("RustString capacity", () => {
	it("uses RawVec byte growth for the parity fixture operations", () => {
		let ascii = newString();
		const asciiCaps: number[] = [];
		for (const character of "abcdefghijklmnopq") {
			ascii = push(ascii, character);
			asciiCaps.push(capacity(ascii));
		}
		expect(asciiCaps).toEqual([8, 8, 8, 8, 8, 8, 8, 8, 16, 16, 16, 16, 16, 16, 16, 16, 32]);

		let mixed = newString();
		const mixedCaps: number[] = [];
		for (const character of "aé€🦀abcdefghi") {
			mixed = push(mixed, character);
			mixedCaps.push(capacity(mixed));
		}
		expect(mixedCaps).toEqual([8, 8, 8, 16, 16, 16, 16, 16, 16, 16, 32, 32, 32]);

		let roomy = withCapacity(3);
		expect(capacity(roomy)).toBe(3);
		roomy = reserve(roomy, 1);
		expect(capacity(roomy)).toBe(3);
		roomy = pushStr(roomy, "ab");
		expect(capacity(roomy)).toBe(3);
		roomy = reserve(roomy, 20);
		expect(capacity(roomy)).toBe(22);
		roomy = reserveExact(roomy, 40);
		expect(capacity(roomy)).toBe(42);
		roomy = shrinkTo(roomy, 20);
		expect(capacity(roomy)).toBe(20);
		roomy = shrinkToFit(roomy);
		expect(capacity(roomy)).toBe(2);
		roomy = insert(roomy, 1, "🦀");
		expect(capacity(roomy)).toBe(8);
		roomy = insertStr(roomy, 0, "€");
		expect(capacity(roomy)).toBe(16);
		expect(capacity(clear(roomy))).toBe(16);
	});

	it("matches capacities of collections and newly made text", () => {
		expect([collectChars(of(Array(7).fill("a"))).cap, collectStrs(of(["a", "bc", "def"])).cap,
			collectStrs(of(Array(10).fill("a"))).cap, collectStrings(of([withCapacity(20), from("abc")])).cap])
			.toEqual([8, 8, 16, 20]);
		const text = "a-b-c-d-e-f-g-h-i-j";
		expect([replace(text, "-", "+").cap, replace(text, "-", "==").cap,
			replace(text, "-b", "").cap, replace(text, (character) => character === "-", "+").cap,
			replace(text, ["a", "b"], "xyz").cap, replacen(text, "-", "+", 2).cap])
			.toEqual([19, 38, 17, 32, 23, 32]);
		expect([toUppercase("hello").cap, toUppercase("straße").cap, toLowercase("ΣΑΣ ΟΔΟΣ").cap,
			toUppercase("abcdefghijklmnopqrstuvwxyzß").cap, toLowercase("İ").cap]).toEqual([5, 7, 15, 28, 8]);
		expect([join(["ab", "c", "def"], "--").cap, concat(["ab", "c"]).cap,
			join([from("x"), from("yz")], " ").cap]).toEqual([10, 3, 4]);
		const borrowing = { borrow: (value: { text: string }) => value.text };
		expect(joinBorrowed([{ text: "a" }, { text: "b" }], "/", borrowing).text).toBe("a/b");
		expect(concatBorrowed([{ text: "a" }, { text: "b" }], borrowing).text).toBe("ab");
		const emptyPattern = replace("🦀", "", "-");
		expect([emptyPattern.text, emptyPattern.cap]).toEqual(["-🦀-", 8]);
	});

	it("writes lossy UTF-8 by chunks", () => {
		const bytes = [...Array(11).fill(0xff), ...Array(9).fill(0x61)];
		const lossy = fromUtf8Lossy(bytes);
		if (lossy.tag !== "Owned") throw new Error("lossy text that replaced bytes is borrowed");
		expect([lossy[0].text, lossy[0].len, lossy[0].cap]).toEqual(["�".repeat(11) + "a".repeat(9), 42, 80]);
		expect(fromUtf8Lossy([0x63, 0x6c, 0x65, 0x61, 0x6e])).toEqual({ tag: "Borrowed", 0: "clean" });
	});

	it("keeps the vector buffer of unchecked UTF-8", () => {
		const text = fromUtf8Unchecked(made([0x63, 0x61, 0x66, 0xc3, 0xa9], { size: 1, align: 1 }, 9));
		expect([text.text, text.len, text.cap]).toEqual(["café", 5, 9]);
	});

	it("splits what it holds off into a buffer of its size, and extends through the for_each that folds", () => {
		const source = pushStr(withCapacity(20), "abc");
		const [head, tail] = splitOff(source, 0);
		expect([head.cap, tail.cap]).toEqual([20, 3]);
		const extended = cell(newString());
		extendStrs(extended, new FoldOnlyStrings());
		expect(extended.v.text).toBe("abc");
		const target = cell(source);
		lentStr(target).v = "xyz";
		expect([target.v.text, target.v.len, target.v.cap]).toEqual(["xyz", 3, 20]);
	});

	it("grows through each formatter write and specializes ToString", () => {
		const number = arg(5, DisplayI32.fmt);
		expect([
			format({ pieces: ["abc"], args: [] }).cap,
			format({ pieces: ["", ""], args: [number] }).cap,
			format({ pieces: ["x", "y"], args: [number] }).cap,
			format({ pieces: ["", "0123456789abcdefgh"], args: [number] }).cap,
		]).toEqual([3, 8, 4, 36]);
		expect([toString(5, DisplayI32).cap, toString(-5, DisplayI32).cap,
			toString("é", DisplayChar).cap, toString(true, DisplayBool).cap,
			toString("abc", DisplayStr).cap]).toEqual([10, 11, 2, 4, 3]);
		expect(toString(5, unspecialized(DisplayI32)).cap).toBe(8);
	});

	it("rejects capacity overflow", () => {
		expect(() => reserve(newString(), 2 ** 64)).toThrow("capacity overflow");
	});
});
