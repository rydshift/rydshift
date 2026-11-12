import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import { unwrapSome } from "../src/option/option.ts";
import { Char, CharTryFromError, ParseCharError, Str, Range, TryFromCharError } from "../src/index.ts";

describe("UTF-8 strings and chars", () => {
	it("uses UTF-8 byte offsets", () => {
		expect(Str.len("aé🦀")).toBe(7);
		expect(Str.slice("aé🦀", 1, 3)).toBe("é");
		expect(unwrapSome(Str.find("aé🦀", "🦀"))).toBe(3);
		expect([...Str.charIndices("aé🦀")]).toEqual([[0, "a"], [1, "é"], [3, "🦀"]]);
		expect(() => Str.slice("aé", 2, 3)).toThrow("start byte index 2 is not a char boundary; it is inside 'é' (bytes 1..3 of string)");
		expect(() => Str.slice("abc", 0, 4)).toThrow("end byte index 4 is out of bounds for string of length 3");
	});

	it("supports patterns and pure String mutation", () => {
		expect([...Str.split("a,b,c", ",", "str")]).toEqual(["a", "b", "c"]);
		expect(Str.trimMatches("xyxyhelloxy", "xy")).toBe("hello");
		expect(Str.remove("aéz", 1)).toEqual(["az", "é"]);
		expect(Str.drain("aéz", 1, 3)).toEqual(["az", "é"]);
		expect(Str.replace("ab", "", ".")).toBe(".a.b.");
		expect([...Str.matchIndices("aéa", "a", "str")]).toEqual([[0, "a"], [3, "a"]]);
		expect([...Str.splitInclusive("a,b,", ",", "str")]).toEqual(["a,", "b,"]);
		expect([...Str.rsplit("ababa", "aba", "str")]).toEqual(["", "ab"]);
		expect([...Str.rmatchIndices("ababa", "aba", "str")]).toEqual([[2, "aba"]]);
		expect(Str.splitOff("aéz", 3)).toEqual(["aé", "z"]);
		expect(Str.pop("a🦀")).toEqual(["a", "🦀"]);
		expect(Str.sliceRange("aéz", Range.new(1, 3))).toBe("é");
	});

	it("converts UTF-8 bytes and char scalar values", () => {
		expect(Str.asBytes("éA")).toEqual([0xc3, 0xa9, 0x41]);
		expect(Str.fromUtf8([0xc3, 0xa9])).toEqual({ ok: true, value: "é" });
		expect(Str.fromUtf8([0xff])).toEqual({
			ok: false,
			error: { bytes: [0xff], error: { validUpTo: 0, errorLen: 1 } },
		});
		expect(Char.toU32("🦀")).toBe(0x1f980);
		expect(Char.fromU32(0x1f980)).toBe("🦀");
		expect(Char.fromU32(0xd800)).toBeNull();
		expect([...Char.toUppercase("ß")]).toEqual(["S", "S"]);
		expect(Char.isWhitespace("\u0085")).toBe(true);
		expect(Char.isWhitespace("\ufeff")).toBe(false);
	});

	it("converts to a char from a byte, a scalar value and a string, or says why not", () => {
		expect(Char.fromU8(0xe9)).toBe("\u00e9");
		expect(Char.tryFromU32(0x1f980)).toEqual({ ok: true, value: "\ud83e\udd80" });
		const surrogate = Char.tryFromU32(0xd800);
		const outOfRange = Char.tryFromU32(0x110000);
		expect(surrogate.ok).toBe(false);
		expect(outOfRange.ok).toBe(false);
		if (surrogate.ok) throw new Error("a surrogate is not a char");
		const tryFromFormatter = new Formatter();
		CharTryFromError.Display.fmt(surrogate.error, tryFromFormatter);
		expect(toStringFormatter(tryFromFormatter)).toBe("converted integer out of range for `char`");
		expect(Char.tryIntoInteger({ ok: true, value: 255 })).toEqual({ ok: true, value: 255 });
		const tooLarge = Char.tryIntoInteger({ ok: false, error: undefined });
		if (tooLarge.ok) throw new Error("an integer cast that failed converts nothing");
		const tryIntoFormatter = new Formatter();
		TryFromCharError.Display.fmt(tooLarge.error, tryIntoFormatter);
		expect(toStringFormatter(tryIntoFormatter)).toBe("unicode code point out of range");

		expect(Char.fromStr("\ud83e\udd80")).toEqual({ ok: true, value: "\ud83e\udd80" });
		const empty = Char.fromStr("");
		const long = Char.fromStr("ab");
		if (empty.ok || long.ok) throw new Error("neither string is one char");
		const emptyFormatter = new Formatter();
		ParseCharError.Display.fmt(empty.error, emptyFormatter);
		expect(toStringFormatter(emptyFormatter)).toBe("cannot parse char from empty string");
		const longFormatter = new Formatter();
		ParseCharError.Debug.fmt(long.error, longFormatter);
		expect(toStringFormatter(longFormatter)).toBe("ParseCharError { kind: TooManyChars }");
	});

	it("escapes Debug strings and chars like Rust", () => {
		const stringFormatter = new Formatter();
		Str.Debug.fmt('a"b\n\u001f', stringFormatter);
		expect(toStringFormatter(stringFormatter)).toBe('"a\\"b\\n\\u{1f}"');
		const spacedFormatter = new Formatter();
		Str.Debug.fmt("a b", spacedFormatter);
		expect(toStringFormatter(spacedFormatter)).toBe('"a b"');
		const charFormatter = new Formatter();
		Char.Debug.fmt("'", charFormatter);
		expect(toStringFormatter(charFormatter)).toBe("'\\''");
		expect(Char.lenUtf8("🦀")).toBe(4);
		expect([...Char.escapeDebug('"')]).toEqual(["\\", '"']);
		expect([...Str.escapeDebug("'\"")]).toEqual(["\\", "'", "\\", '"']);
		const controlFormatter = new Formatter();
		Char.Debug.fmt("\u007f", controlFormatter);
		expect(toStringFormatter(controlFormatter)).toBe("'\\u{7f}'");
	});
});

describe("string iterators' size hints, as Rust's", () => {
  it("bounds the characters left by the bytes left", () => {
    const characters = Str.chars("aé€😀");
    expect(characters.sizeHint()).toEqual([3, 10]);
    characters.next();
    characters.nextBack();
    expect(characters.sizeHint()).toEqual([2, 5]);
    expect(Str.charIndices("ab").sizeHint()).toEqual([1, 2]);
  });
  it("knows the bytes exactly and nothing of what a search finds", () => {
    expect(Str.bytes("é").sizeHint()).toEqual([2, 2]);
    expect(Str.split("a,b", ",", "str").sizeHint()).toEqual([0, null]);
    expect(Str.lines("a\nb").sizeHint()).toEqual([0, null]);
  });
  it("escapes each character as char::escape_debug does, quotes included", () => {
    expect([...Str.escapeDebug("'\"\ń")].join("")).toBe("\\'\\\"\\n\\u{301}");
  });
});
