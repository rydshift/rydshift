import { describe, expect, it } from "vitest";
import { address } from "../src/ptr/ptr.ts";
import { rowAddress } from "../src/lang/address.ts";
import { from, withCapacity } from "../src/string/basics.ts";
import { bufferPlace } from "../src/string/buffer.ts";
import { placedFromUtf8, placedFromUtf8Unchecked, placedIntoBytes } from "../src/string/kept-buffers.ts";
import { placedFromRustString, placedIntoRustString, placedToStr } from "../src/path/placed-os-str.ts";
import {
	placedFromVecWithNul,
	placedIntoBytes as placedCIntoBytes,
	placedIntoBytesWithNul,
	placedIntoRustString as placedCIntoRustString,
	placedToStr as placedCToStr,
} from "../src/ffi/placed-c-str.ts";
import { intoCString } from "../src/ffi/errors.ts";
import { intoBoxed, fromBoxed } from "../src/path/os-str.ts";
import { made } from "../src/vec/capacity.ts";
import type { RustString } from "../src/string/rust-string.ts";
import type { Result } from "../src/result/result.ts";

const BYTE = { size: 1, align: 1, copy: true, freeze: true, dropFree: true, name: "u8", identity: null };

/** Where the text of `text` lies. */
function lies(text: RustString): bigint {
	return bufferPlace(text).address;
}

/** Where the elements of `bytes` lie. */
function elements(bytes: readonly number[]): bigint {
	return rowAddress(bytes, 1n, 1n);
}

/** The value `made` holds, which the case makes sure it does. */
function value<T, E>(made: Result<T, E>): T {
	if (!made.ok) throw new Error("the conversion succeeds");
	return made.value;
}

/** The error `made` holds, which the case makes sure it does. */
function error<T, E>(made: Result<T, E>): E {
	if (made.ok) throw new Error("the conversion fails");
	return made.error;
}

describe("a string's buffer handed on", () => {
	it("is where the bytes `into_bytes` gives lie, and the string `from_utf8` makes of them", () => {
		const text = from("kept text");
		const start = lies(text);
		const bytes = placedIntoBytes(text);
		expect(elements(bytes)).toBe(start);
		const again = value(placedFromUtf8(bytes));
		expect(lies(again)).toBe(start);
		expect(elements(placedIntoBytes(again))).toBe(start);
	});

	it("is where `from_utf8_unchecked` makes text, its spare room handed on too", () => {
		const bytes = made([0x6b, 0x65, 0x70, 0x74], BYTE, 9);
		const start = elements(bytes);
		const text = placedFromUtf8Unchecked(bytes);
		expect(text.cap).toBe(9);
		expect(lies(text)).toBe(start);
	});

	it("is given back in the error of bytes that are no UTF-8", () => {
		const bytes = made([0x6b, 0xff], BYTE);
		const start = elements(bytes);
		const given = error(placedFromUtf8(bytes)).bytes;
		expect(given).toBe(bytes);
		expect(elements(given)).toBe(start);
	});

	it("moves once the string made of it outgrows it, as Rust's reallocates", () => {
		const bytes = made([0x61], BYTE);
		const text = value(placedFromUtf8(bytes));
		const start = lies(text);
		expect(start).toBe(elements(bytes));
		text.cap = 8;
		expect(lies(text)).not.toBe(start);
	});

	it("of no room lies where a byte aligns, as Rust's dangling one", () => {
		const empty = withCapacity(0);
		expect(placedIntoBytes(empty)).toEqual([]);
		expect(lies(value(placedFromUtf8(made([], BYTE))))).toBe(1n);
	});
});

describe("operating-system text of a string's buffer", () => {
	it("lies where the string's text did, boxed and unboxed, and the string it becomes again", () => {
		const text = from("dir/kept");
		const start = lies(text);
		const os = placedFromRustString(text);
		const viewed = placedToStr(os);
		if (viewed === null) throw new Error("the text is UTF-8");
		expect(address(viewed)).toBe(start);
		const unboxed = fromBoxed(intoBoxed(os));
		expect(elements(unboxed)).toBe(start);
		expect(lies(value(placedIntoRustString(unboxed)))).toBe(start);
	});

	it("that is no UTF-8 is given back as it was", () => {
		const bytes = made([0x6f, 0xff], BYTE);
		const start = elements(bytes);
		const given = error(placedIntoRustString(bytes));
		expect(given).toBe(bytes);
		expect(elements(given)).toBe(start);
	});
});

describe("a C string's buffer handed on", () => {
	it("lies where the vector `from_vec_with_nul` takes did, and its bytes with and without the nul", () => {
		const bytes = made([0x63, 0x20, 0x74, 0x65, 0x78, 0x74, 0], BYTE);
		const start = elements(bytes);
		const text = value(placedFromVecWithNul(bytes));
		expect(address(value(placedCToStr(text)))).toBe(start);
		expect(elements(placedCIntoBytes(text))).toBe(start);
		expect(placedCIntoBytes(text)).toEqual([0x63, 0x20, 0x74, 0x65, 0x78, 0x74]);
		expect(elements(placedIntoBytesWithNul(text))).toBe(start);
	});

	it("is where the string `into_string` makes lies, or the C string its error gives back", () => {
		const text = value(placedFromVecWithNul(made([0x6f, 0x6b, 0], BYTE)));
		const start = elements(text);
		expect(lies(value(placedCIntoRustString(text)))).toBe(start);
		const invalid = value(placedFromVecWithNul(made([0x63, 0xff, 0], BYTE)));
		const at = elements(invalid);
		const inner = intoCString(error(placedCIntoRustString(invalid)));
		expect(inner).toEqual([0x63, 0xff, 0]);
		expect(elements(placedIntoBytesWithNul(inner))).toBe(at);
	});
});
