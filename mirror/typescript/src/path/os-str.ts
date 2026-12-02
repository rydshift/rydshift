// `ffi::OsStr` and `ffi::OsString` on Unix: bytes, which need not be UTF-8. An `OsString` is
// the vector of its bytes, whose room grows as a `Vec<u8>`'s does; an `&OsStr` is the bytes it
// views. Text becomes one by its UTF-8 bytes.

import type { Cow } from "../borrow/cow.ts";
import { FORMATTED, panic } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	OS_STRING_TRUNCATE_BOUNDARY,
	OS_STR_SLICE_END,
	OS_STR_SLICE_RANGE,
	OS_STR_SLICE_START,
	OS_STR_SPLIT_AT_BOUNDARY,
} from "../lang/std-locations.ts";
import { toAsciiUppercase as upperByte, toLowercase as lowerByte } from "../num/ascii.ts";
import type { Option } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import type { SliceRange } from "../slice/range.ts";
import { sliceRange } from "../slice/range.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { fromUtf8 as heldFromUtf8, fromUtf8Lossy as heldLossy, intoBytes } from "../string/bytes.ts";
import type { RustString } from "../string/rust-string.ts";
import { fromUtf8 as textFromUtf8, fromUtf8Lossy as textLossy, fromUtf8Str } from "../str/utf8-error.ts";
import { utf8Bytes } from "../str/utf8.ts";
import { type Count, capacity as bufferCapacity, made, reserved, reservedExactly } from "../vec/capacity.ts";
import { arrayOf, type Slice } from "../vec/indexing.ts";
import {
	reserve as roomReserve,
	reserveExact as roomReserveExact,
	shrinkTo as roomShrinkTo,
	shrinkToFit as roomShrinkToFit,
	tryReserve as roomTryReserve,
	tryReserveExact as roomTryReserveExact,
	withCapacity as roomWithCapacity,
} from "../vec/room.ts";
import type { TryReserveError } from "../collections/try-reserve-error/try-reserve-error.ts";

/** The bytes of an `OsStr`, a `Path`, or what owns them. */
export type OsBytes = number[];

/** How a vector of bytes is laid out, which an `OsString` grows by. */
export const OS_BYTES: SortLayout = { size: 1, align: 1, copy: true, freeze: true, dropFree: true, name: "u8", identity: null };

/** `OsStr::new` of text, and `AsRef<OsStr>` of a `str`: its UTF-8 bytes. */
export function ofText(text: string): OsBytes {
	return Array.from(utf8Bytes(text));
}

/** `OsStr::from_bytes` and `from_encoded_bytes_unchecked`: the bytes a slice views. */
export function fromBytes(bytes: Slice<number>): OsBytes {
	return arrayOf(bytes);
}

/** `OsString::new`. */
export function newOsString(): OsBytes {
	return made([], OS_BYTES, 0);
}

/** `OsString::with_capacity`. */
export function withCapacity(capacity: Count): OsBytes {
	return roomWithCapacity(capacity, OS_BYTES);
}

/** `to_os_string`, and a clone: the bytes, in a vector of exactly their room, as `to_vec` makes one. */
export function toOsString(bytes: readonly number[]): OsBytes {
	return made(bytes.slice(), OS_BYTES, bytes.length);
}

/** `OsString::from` text: `String::from` of it, whose room is exactly its bytes. */
export function fromText(text: string): OsBytes {
	const bytes = ofText(text);
	return made(bytes, OS_BYTES, bytes.length);
}

/** `OsString::from(String)` of a string held with its room: its bytes in that room. */
export function fromRustString(text: RustString): OsBytes {
	return intoBytes(text);
}

/** `OsString::into_string`: the bytes as text, or the bytes back where they are not UTF-8. */
export function intoString(bytes: OsBytes): Result<string, OsBytes> {
	const decoded = textFromUtf8(bytes);
	return decoded.ok ? ok(decoded.value) : err(bytes);
}

/** `into_string` where strings are held with their room, which the vector's becomes. */
export function intoRustString(bytes: OsBytes): Result<RustString, OsBytes> {
	const decoded = heldFromUtf8(bytes);
	return decoded.ok ? ok(decoded.value) : err(bytes);
}

/** `push` and `extend_from_slice`: room reserved for `extra`, then its bytes. */
export function push(bytes: OsBytes, extra: readonly number[]): undefined {
	reserved(bytes, extra.length);
	for (const byte of extra) bytes.push(byte);
	return undefined;
}

/** `push` of text, which pushes its UTF-8 bytes. */
export function pushText(bytes: OsBytes, text: string): undefined {
	return push(bytes, ofText(text));
}

export function clear(bytes: OsBytes): undefined {
	bytes.length = 0;
	return undefined;
}

export function capacity(bytes: readonly number[]): number {
	return bufferCapacity(bytes);
}

export function reserve(bytes: OsBytes, additional: Count): undefined {
	return roomReserve(bytes, additional, OS_BYTES);
}

export function reserveExact(bytes: OsBytes, additional: Count): undefined {
	return roomReserveExact(bytes, additional, OS_BYTES);
}

export function tryReserve(bytes: OsBytes, additional: Count): Result<undefined, TryReserveError> {
	return roomTryReserve(bytes, additional, OS_BYTES);
}

export function tryReserveExact(bytes: OsBytes, additional: Count): Result<undefined, TryReserveError> {
	return roomTryReserveExact(bytes, additional, OS_BYTES);
}

export function shrinkToFit(bytes: OsBytes): undefined {
	return roomShrinkToFit(bytes);
}

export function shrinkTo(bytes: OsBytes, minimum: number): undefined {
	return roomShrinkTo(bytes, minimum);
}

/** `reserve_exact` of a vector the runtime keeps the room of. */
export function reservedExact(bytes: OsBytes, additional: number): undefined {
	return reservedExactly(bytes, additional);
}

/** `into_boxed_os_str`: shrunk to what it holds, as `into_boxed_slice` shrinks it. */
export function intoBoxed(bytes: OsBytes): OsBytes {
	roomShrinkToFit(bytes);
	return bytes;
}

/** `Box::from` of a borrow: a copy, of exactly its room. */
export function boxed(bytes: readonly number[]): OsBytes {
	return toOsString(bytes);
}

/** `From<Cow<OsStr>>` and `into_owned`: the buffer it owns, or a copy of what it borrows. */
export function fromCow(cow: Cow<readonly number[], OsBytes>): OsBytes {
	return cow.tag === "Owned" ? cow[0] : toOsString(cow[0]);
}

/** `From<Cow<OsStr>> for Box<OsStr>`: a copy of what it borrows, or what it owns, shrunk. */
export function boxedCow(cow: Cow<readonly number[], OsBytes>): OsBytes {
	return cow.tag === "Owned" ? intoBoxed(cow[0]) : boxed(cow[0]);
}

/** `into_os_string` of a box, and `From<Box<OsStr>>`: the vector of the box's room. */
export function fromBoxed(bytes: OsBytes): OsBytes {
	return made(bytes, OS_BYTES, bytes.length);
}

export function len(bytes: readonly number[]): number {
	return bytes.length;
}

export function isEmpty(bytes: readonly number[]): boolean {
	return bytes.length === 0;
}

/** `to_str`: the bytes as text where they are UTF-8. */
export function toStr(bytes: readonly number[]): Option<string> {
	const decoded = fromUtf8Str(bytes.slice());
	return decoded.ok ? decoded.value : null;
}

/** `TryFrom<&OsStr> for &str`: the text, or where it stops being UTF-8. */
export function tryIntoStr(bytes: readonly number[]): ReturnType<typeof fromUtf8Str> {
	return fromUtf8Str(bytes.slice());
}

/** `to_string_lossy`: the text borrowed where it is all UTF-8, owned with replacements otherwise. */
export function toStringLossy(bytes: readonly number[]): Cow<string, string> {
	return textLossy(bytes.slice());
}

/** `to_string_lossy` where strings are held with their room. */
export function toStringLossyHeld(bytes: readonly number[]): Cow<string, RustString> {
	return heldLossy(bytes.slice());
}

export function isAscii(bytes: readonly number[]): boolean {
	return bytes.every((byte) => byte < 0x80);
}

export function makeAsciiLowercase(bytes: OsBytes): undefined {
	for (let index = 0; index < bytes.length; index += 1) bytes[index] = lowerByte(bytes[index] ?? 0);
	return undefined;
}

export function makeAsciiUppercase(bytes: OsBytes): undefined {
	for (let index = 0; index < bytes.length; index += 1) bytes[index] = upperByte(bytes[index] ?? 0);
	return undefined;
}

/** `to_ascii_lowercase`, a new vector of exactly the room of the bytes, as `<[u8]>::to_ascii_lowercase`. */
export function toAsciiLowercase(bytes: readonly number[]): OsBytes {
	return made(bytes.map(lowerByte), OS_BYTES, bytes.length);
}

export function toAsciiUppercase(bytes: readonly number[]): OsBytes {
	return made(bytes.map(upperByte), OS_BYTES, bytes.length);
}

export function eqIgnoreAsciiCase(left: readonly number[], right: readonly number[]): boolean {
	return left.length === right.length && left.every((byte, index) => lowerByte(byte) === lowerByte(right[index] ?? 0));
}

/** Whether every byte of `bytes` is UTF-8. */
function valid(bytes: readonly number[]): boolean {
	return fromUtf8Str(bytes.slice()).ok;
}

/**
 * `Slice::try_check_public_boundary`: whether `index` is a boundary of the bytes, which it is at
 * either end, beside an ASCII byte, or where UTF-8 starts after it or ends before it.
 */
function isBoundary(bytes: readonly number[], index: number): boolean {
	if (index === 0 || index === bytes.length) return true;
	if (index > bytes.length) return false;
	if ((bytes[index - 1] ?? 0) < 0x80 || (bytes[index] ?? 0) < 0x80) return true;
	const after = bytes.slice(index, index + 4);
	const decoded = fromUtf8Str(after);
	if (decoded.ok || decoded.error.validUpTo !== 0) return true;
	for (let length = 2; length <= Math.min(4, index); length += 1) {
		if (valid(bytes.slice(index - length, index))) return true;
	}
	return false;
}

/** `check_public_boundary`, which panics at `at`, where its caller called it. */
function checkBoundary(bytes: readonly number[], index: number, at: Location): undefined {
	if (!isBoundary(bytes, index)) panic(`byte index ${index} is not an OsStr boundary`, FORMATTED, "report", at);
	return undefined;
}

/** `OsString::truncate` (unstable `os_string_truncate`): a length past the end is ignored. */
export function truncate(bytes: OsBytes, length: number): undefined {
	if (length > bytes.length) return undefined;
	checkBoundary(bytes, length, stdAt(OS_STRING_TRUNCATE_BOUNDARY));
	bytes.length = length;
	return undefined;
}

/** `OsStr::split_at` (unstable `os_str_split_at`). */
export function splitAt(bytes: readonly number[], middle: number): [OsBytes, OsBytes] {
	checkBoundary(bytes, middle, stdAt(OS_STR_SPLIT_AT_BOUNDARY));
	return [bytes.slice(0, middle), bytes.slice(middle)];
}

/** `OsStr::split_at_checked`. */
export function splitAtChecked(bytes: readonly number[], middle: number): Option<[OsBytes, OsBytes]> {
	return isBoundary(bytes, middle) ? [bytes.slice(0, middle), bytes.slice(middle)] : null;
}

/** `OsStr::slice_encoded_bytes` (unstable `os_str_slice`): the range checked, then each end. */
export function sliceEncodedBytes(bytes: readonly number[], range: SliceRange): OsBytes {
	const [start, end] = sliceRange(range, bytes.length, stdAt(OS_STR_SLICE_RANGE));
	checkBoundary(bytes, start, stdAt(OS_STR_SLICE_START));
	checkBoundary(bytes, end, stdAt(OS_STR_SLICE_END));
	return bytes.slice(start, end);
}

/** Bytes compared as `[u8]`'s `Ord` compares them. */
export function compareBytes(left: readonly number[], right: readonly number[]): -1 | 0 | 1 {
	const shared = Math.min(left.length, right.length);
	for (let index = 0; index < shared; index += 1) {
		const ours = left[index] ?? 0;
		const theirs = right[index] ?? 0;
		if (ours !== theirs) return ours < theirs ? -1 : 1;
	}
	return left.length === right.length ? 0 : left.length < right.length ? -1 : 1;
}

export function equalBytes(left: readonly number[], right: readonly number[]): boolean {
	return left.length === right.length && left.every((byte, index) => byte === right[index]);
}

/** `Clone::clone_from` and `ToOwned::clone_into`: cleared, then extended, keeping its room. */
export function cloneInto(source: readonly number[], target: OsBytes): undefined {
	target.length = 0;
	return push(target, source);
}
