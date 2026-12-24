// C strings for a program that reads the address of text: a `CStr` made of bytes, its bytes before
// the nul, and a C string from a position are laid where their bytes lie, so the text `to_str` and
// `to_string_lossy` give lies there too, as Rust's are views of the same bytes.

import type { Cow } from "../borrow/cow.ts";
import { layElements, type PlaceAddress, rowPlace } from "../lang/address.ts";
import type { Location } from "../lang/location.ts";
import { cell, PlacedRef, type Ref } from "../lang/ref.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { fromUtf8 as heldFromUtf8, fromUtf8Lossy as heldLossy } from "../string/bytes.ts";
import { bytesOfBytes, stringOfBytes } from "../string/kept-buffers.ts";
import type { RustString } from "../string/rust-string.ts";
import { bytesPlace } from "../str/placed-made.ts";
import { fromUtf8Lossy as textLossy, fromUtf8Str, type Utf8Error } from "../str/utf8-error.ts";
import type { Slice } from "../vec/indexing.ts";
import {
	content,
	fromBytesUntilNul,
	fromBytesWithNul,
	fromVecWithNul,
	indexFrom,
	intoBytes,
	intoBytesWithNul,
} from "./c-str.ts";
import {
	type FromBytesUntilNulError,
	type FromBytesWithNulError,
	type FromVecWithNulError,
	IntoStringError,
} from "./errors.ts";

/** `made`, the bytes `offset` into `source`, laid where those lie. */
function laidAt(made: number[], source: readonly number[], offset: number): number[] {
	layElements(made, 1n, 1n, rowPlace(source, 1n, 1n, BigInt(offset)));
	return made;
}

/** Where the first byte of `text` lies. */
function firstPlace(text: readonly number[]): PlaceAddress {
	return rowPlace(text, 1n, 1n, 0n);
}

/** `CStr::from_bytes_with_nul`: the bytes where their one nul ends them, where they lie. */
export function placedFromBytesWithNul(bytes: Slice<number>, lying?: PlaceAddress): Result<number[], FromBytesWithNulError> {
	const made = fromBytesWithNul(bytes);
	if (made.ok) layElements(made.value, 1n, 1n, bytesPlace(bytes, lying));
	return made;
}

/** `CStr::from_bytes_until_nul`: the bytes up to the first nul, with it, where they lie. */
export function placedFromBytesUntilNul(bytes: Slice<number>, lying?: PlaceAddress): Result<number[], FromBytesUntilNulError> {
	const made = fromBytesUntilNul(bytes);
	if (made.ok) layElements(made.value, 1n, 1n, bytesPlace(bytes, lying));
	return made;
}

/** `as_bytes` and `to_bytes`: the bytes before the nul, where they lie. */
export function placedToBytes(text: readonly number[]): number[] {
	return laidAt(content(text), text, 0);
}

/** `Index<RangeFrom<usize>> for CStr`: the C string from `start`, where it lies. */
export function placedIndexFrom(text: number[], range: { readonly start: number | bigint }, at?: Location): number[] {
	return laidAt(indexFrom(text, range, at), text, Number(range.start));
}

/** The record of `Index<RangeFrom<usize>> for CStr`, placed. */
export const PlacedIndexFromCStr = {
	index: (text: number[], range: { readonly start: number | bigint }, at?: Location): number[] => placedIndexFrom(text, range, at),
};

/** `CString::into_bytes`: the bytes before the nul, in the C string's buffer, where it lies. */
export function placedIntoBytes(text: readonly number[]): number[] {
	return bytesOfBytes(intoBytes(text), text);
}

/** `CString::into_bytes_with_nul`: every byte, in the C string's buffer. */
export function placedIntoBytesWithNul(text: readonly number[]): number[] {
	return bytesOfBytes(intoBytesWithNul(text), text);
}

/** `CString::from_vec_with_nul`: the C string, in the vector's buffer. */
export function placedFromVecWithNul(bytes: number[]): Result<number[], FromVecWithNulError> {
	const made = fromVecWithNul(bytes);
	return made.ok ? ok(bytesOfBytes(made.value, bytes)) : made;
}

/** `CString::into_string`: a string in the C string's buffer, or the C string back in the error. */
export function placedIntoRustString(text: readonly number[]): Result<RustString, IntoStringError> {
	const bytes = placedIntoBytes(text);
	const made = heldFromUtf8(bytes);
	if (made.ok) return ok(stringOfBytes(made.value, bytes));
	return err(new IntoStringError(placedIntoBytesWithNul(text), made.error.error));
}

/** `to_str`: the bytes before the nul as text where they lie, or where they stop being UTF-8. */
export function placedToStr(text: readonly number[]): Result<Ref<string>, Utf8Error> {
	const decoded = fromUtf8Str(content(text));
	return decoded.ok ? ok(new PlacedRef(cell(decoded.value), firstPlace(text))) : decoded;
}

/** `to_string_lossy`: text that is all valid borrowed where the bytes lie; any other owned. */
export function placedToStringLossy(text: readonly number[]): Cow<Ref<string>, string> {
	const made = textLossy(content(text));
	return made.tag === "Borrowed" ? { tag: "Borrowed", 0: new PlacedRef(cell(made[0]), firstPlace(text)) } : made;
}

/** `to_string_lossy` where strings are held with their room. */
export function placedToStringLossyHeld(text: readonly number[]): Cow<Ref<string>, RustString> {
	const made = heldLossy(content(text));
	return made.tag === "Borrowed" ? { tag: "Borrowed", 0: new PlacedRef(cell(made[0]), firstPlace(text)) } : made;
}
