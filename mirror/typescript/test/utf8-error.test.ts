import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter } from "../src/fmt/fmt.ts";
import type { Debug, Display } from "../src/lang/traits.ts";
import { FromUtf8Error, I32, Str, Utf8Error } from "../src/index.ts";
import { ParseIntError } from "../src/num/integer/errors.ts";
import { DebugParseIntError } from "../src/num/integer/errors.ts";

function written<T>(value: T, record: Debug<T> | Display<T>, alternate = false): string {
	const formatter = new Formatter({ ...new Formatter().spec, alternate });
	record.fmt(value, formatter);
	return toStringFormatter(formatter);
}

describe("UTF-8 conversions", () => {
	it("keeps a leading byte order mark", () => {
		expect(Str.fromUtf8([0xef, 0xbb, 0xbf, 0x61])).toEqual({ ok: true, value: "﻿a" });
		expect(Str.fromUtf8Str([0xef, 0xbb, 0xbf])).toEqual({ ok: true, value: "﻿" });
		expect(Str.fromUtf8Lossy([0xef, 0xbb, 0xbf, 0x62])).toEqual({ tag: "Borrowed", 0: "﻿b" });
	});

	it("decodes caller-guaranteed UTF-8 without a result", () => {
		expect(Str.fromUtf8Unchecked([0x72, 0xc3, 0xa9])).toBe("ré");
	});

	it("says where the bytes stop being UTF-8, as Rust does", () => {
		const cases: [number[], number, number | null][] = [
			[[0x61, 0x80], 1, 1],
			[[0x61, 0xc3], 1, null],
			[[0xe2, 0x82], 0, null],
			[[0xe2, 0x41], 0, 1],
			[[0xe2, 0x82, 0x41], 0, 2],
			[[0xed, 0xa0, 0x80], 0, 1],
			[[0xf4, 0x90, 0x80, 0x80], 0, 1],
			[[0xc0, 0xaf], 0, 1],
			[[0xf0, 0x9f, 0x98], 0, null],
		];
		for (const [bytes, validUpTo, errorLen] of cases) {
			const result = Str.fromUtf8Str(bytes);
			expect(result.ok).toBe(false);
			if (!result.ok) {
				expect(Utf8Error.validUpTo(result.error)).toBe(validUpTo);
				expect(Utf8Error.errorLen(result.error)).toBe(errorLen);
			}
		}
	});

	it("writes the errors as Rust's Display and Debug do", () => {
		const result = Str.fromUtf8([0x6f, 0x6b, 0xff, 0x21]);
		expect(result.ok).toBe(false);
		if (result.ok) return;
		expect(written(result.error, FromUtf8Error.Display)).toBe("invalid utf-8 sequence of 1 bytes from index 2");
		expect(written(result.error, FromUtf8Error.Debug)).toBe(
			"FromUtf8Error { bytes: [111, 107, 255, 33], error: Utf8Error { valid_up_to: 2, error_len: Some(1) } }",
		);
		const incomplete = Str.fromUtf8Str([0xe2, 0x82]);
		if (!incomplete.ok) {
			expect(written(incomplete.error, Utf8Error.Display)).toBe("incomplete utf-8 byte sequence from index 0");
			expect(written(incomplete.error, Utf8Error.Debug, true)).toBe(
				"Utf8Error {\n    valid_up_to: 0,\n    error_len: None,\n}",
			);
		}
		expect(FromUtf8Error.intoBytes(result.error)).toEqual([0x6f, 0x6b, 0xff, 0x21]);
		const copy = FromUtf8Error.Clone.clone(result.error);
		expect(FromUtf8Error.PartialEq.eq(copy, result.error)).toBe(true);
		expect(FromUtf8Error.asBytes(copy)).not.toBe(FromUtf8Error.asBytes(result.error));
	});

	it("replaces what is not UTF-8 by the longest piece", () => {
		expect(Str.fromUtf8Lossy([0x61, 0xff, 0x62, 0xe2, 0x82])).toEqual({ tag: "Owned", 0: "a�b�" });
		expect(Str.fromUtf8Lossy([0xe2, 0x41])).toEqual({ tag: "Owned", 0: "�A" });
	});
});

describe("ParseIntError", () => {
	it("writes its Debug as the struct it is, compact or pretty", () => {
		const error = new ParseIntError("InvalidDigit");
		expect(written(error, DebugParseIntError)).toBe("ParseIntError { kind: InvalidDigit }");
		expect(written(error, DebugParseIntError, true)).toBe("ParseIntError {\n    kind: InvalidDigit,\n}");
		expect(written(3, I32.Debug)).toBe("3");
	});
});
