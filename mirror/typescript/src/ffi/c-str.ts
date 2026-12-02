// `ffi::CStr` and `ffi::CString`: the bytes of a C string, the nul that ends them last. A
// `CString` owns them in a box, whose room is exactly what they are; a borrow of a C string, and a
// box or a shared pointer of one, is the same bytes.

import type { Cow } from "../borrow/cow.ts";
import type { Location } from "../lang/location.ts";
import { FORMATTED, panic } from "../lang/panic.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { fromUtf8 as heldFromUtf8, fromUtf8Lossy as heldLossy } from "../string/bytes.ts";
import type { RustString } from "../string/rust-string.ts";
import { fromUtf8 as textFromUtf8, fromUtf8Lossy as textLossy, fromUtf8Str, type Utf8Error } from "../str/utf8-error.ts";
import { utf8Bytes } from "../str/utf8.ts";
import { made } from "../vec/capacity.ts";
import { arrayOf, type Slice } from "../vec/indexing.ts";
import { FromBytesUntilNulError, type FromBytesWithNulError, FromVecWithNulError, IntoStringError, NulError } from "./errors.ts";

/** The bytes of a C string, its nul last: a `CStr`, a `CString`, or a box of one. */
export type CBytes = number[];

/** How a vector of bytes is laid out, which a C string's box and vectors are made with. */
export const C_BYTES: SortLayout = { size: 1, align: 1, copy: true, freeze: true, dropFree: true, name: "u8", identity: null };

/** A vector of exactly the room of `bytes`, as a boxed slice holds them. */
function exactly(bytes: number[]): CBytes {
	return made(bytes, C_BYTES, bytes.length);
}

/** The bytes of `text` before its nul. */
export function content(text: readonly number[]): number[] {
	return text.slice(0, text.length - 1);
}

/** `_from_vec_unchecked`: room for the nul reserved exactly, the nul pushed, and the vector boxed,
 * which shrinks it to its bytes. */
function ended(bytes: readonly number[]): CBytes {
	return exactly([...bytes, 0]);
}

/** A `c"..."` literal, whose bytes end with their nul. */
export function literal(bytes: number[]): CBytes {
	return exactly(bytes);
}

/** `CString::new` of what becomes a vector by `Into<Vec<u8>>`: the error gives that vector back
 * as it was made. */
export function newOfVec(bytes: number[]): Result<CBytes, NulError> {
	const position = bytes.indexOf(0);
	return position === -1 ? ok(ended(bytes)) : err(new NulError(position, bytes));
}

/** `CString::new` of a borrow of bytes, which Rust copies into a vector with room for the nul
 * before it looks for one. */
export function newOfSlice(bytes: Slice<number>): Result<CBytes, NulError> {
	const copied = made(arrayOf(bytes).slice(), C_BYTES, bytes.length + 1);
	const position = copied.indexOf(0);
	return position === -1 ? ok(ended(copied)) : err(new NulError(position, copied));
}

/** `CString::new` of a `str`, and `CString::from_str`: its UTF-8 bytes copied as a slice's are. */
export function newOfText(text: string): Result<CBytes, NulError> {
	return newOfSlice(Array.from(utf8Bytes(text)));
}

/** `CString::from_vec_with_nul`: the vector boxed where its one nul ends it. */
export function fromVecWithNul(bytes: number[]): Result<CBytes, FromVecWithNulError> {
	const position = bytes.indexOf(0);
	if (position === -1) return err(new FromVecWithNulError(null, bytes));
	if (position + 1 !== bytes.length) return err(new FromVecWithNulError(position, bytes));
	return ok(exactly(bytes.slice()));
}

/** `CString::from(Vec<NonZero<u8>>)`: the bytes, which hold no nul, ended. */
export function fromNonZero(bytes: readonly number[]): CBytes {
	return ended(bytes);
}

/** `into_bytes` and `From<CString> for Vec<u8>`: the box's vector, its nul popped, which keeps
 * the room it had. */
export function intoBytes(text: readonly number[]): number[] {
	return made(content(text), C_BYTES, text.length);
}

/** `into_bytes_with_nul`: the box's vector. */
export function intoBytesWithNul(text: readonly number[]): number[] {
	return exactly(text.slice());
}

/** `as_bytes` and `to_bytes`: the bytes before the nul. */
export function toBytes(text: readonly number[]): number[] {
	return content(text);
}

/** `as_bytes_with_nul` and `to_bytes_with_nul`. */
export function toBytesWithNul(text: number[]): number[] {
	return text;
}

/** `into_string` and `TryFrom<CString> for String`: the bytes as text, or the C string made
 * again of them beside where they stop being UTF-8. */
export function intoString(text: readonly number[]): Result<string, IntoStringError> {
	const decoded = textFromUtf8(content(text));
	return decoded.ok ? ok(decoded.value) : err(new IntoStringError(ended(decoded.error.bytes), decoded.error.error));
}

/** `into_string` where strings are held with their room: the room `into_bytes` leaves. */
export function intoRustString(text: readonly number[]): Result<RustString, IntoStringError> {
	const decoded = heldFromUtf8(intoBytes(text));
	return decoded.ok ? ok(decoded.value) : err(new IntoStringError(ended(decoded.error.bytes), decoded.error.error));
}

/** `to_str`: the bytes before the nul as text, or where they stop being UTF-8. */
export function toStr(text: readonly number[]): Result<string, Utf8Error> {
	return fromUtf8Str(content(text));
}

/** `to_string_lossy`: the text borrowed where it is all UTF-8, owned with replacements otherwise. */
export function toStringLossy(text: readonly number[]): Cow<string, string> {
	return textLossy(content(text));
}

/** `to_string_lossy` where strings are held with their room. */
export function toStringLossyHeld(text: readonly number[]): Cow<string, RustString> {
	return heldLossy(content(text));
}

/** `to_owned`, a clone, `From<&CStr> for CString` and `Box::from(&CStr)`: a copy of exactly its
 * room. */
export function toOwned(text: readonly number[]): CBytes {
	return exactly(text.slice());
}

/** `into_boxed_c_str`, `Box::from(CString)`, `into_c_string` of a box and `CString::from` of
 * one: the same bytes, whose room is already exactly theirs. */
export function same(text: CBytes): CBytes {
	return text;
}

/** `CString::from(Cow<CStr>)` and `Box::from` of one: what it owns, or a copy of what it borrows. */
export function fromCow(cow: Cow<readonly number[], CBytes>): CBytes {
	return cow.tag === "Owned" ? cow[0] : toOwned(cow[0]);
}

/** `CStr::from_bytes_until_nul`: the bytes up to the first nul, with it. */
export function fromBytesUntilNul(bytes: Slice<number>): Result<number[], FromBytesUntilNulError> {
	const array = arrayOf(bytes);
	const position = array.indexOf(0);
	return position === -1 ? err(new FromBytesUntilNulError()) : ok(array.slice(0, position + 1));
}

/** `CStr::from_bytes_with_nul`: the bytes where their one nul ends them. */
export function fromBytesWithNul(bytes: Slice<number>): Result<number[], FromBytesWithNulError> {
	const array = arrayOf(bytes);
	const position = array.indexOf(0);
	if (position === -1) return err({ tag: "NotNulTerminated" });
	if (position + 1 !== array.length) return err({ tag: "InteriorNul", 0: position });
	return ok(array.slice());
}

/** `Index<RangeFrom<usize>> for CStr`: the C string from `start`, which must fall before the end
 * of its nul, as `to_bytes_with_nul` holds it. `Index::index` tracks its caller, so a start past
 * the nul panics where the C string is indexed, `at`. */
export function indexFrom(text: number[], range: { readonly start: number | bigint }, at?: Location): number[] {
	const start = range.start;
	if (BigInt(start) >= BigInt(text.length)) {
		panic(`index out of bounds: the len is ${text.length} but the index is ${start}`, FORMATTED, "report", at);
	}
	return text.slice(Number(start));
}

/** `count_bytes`: how many bytes come before the nul. */
export function countBytes(text: readonly number[]): number {
	return text.length - 1;
}

/** `is_empty`: whether the first byte is the nul. */
export function isEmpty(text: readonly number[]): boolean {
	return text[0] === 0;
}

/** `Default for CString`, `for &CStr`, `for Box<CStr>` and what `Rc<CStr>`'s holds: no bytes. */
export function empty(): CBytes {
	return exactly([0]);
}
