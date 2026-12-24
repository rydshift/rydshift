// Operating-system text for a program that reads the address of text: an `OsStr` a call views of
// other bytes is laid where those bytes lie, so the text `to_str` and `to_string_lossy` give of it
// lies there too, as Rust's views share the bytes they view.

import type { Cow } from "../borrow/cow.ts";
import { layElements, type PlaceAddress, rowPlace } from "../lang/address.ts";
import { cell, PlacedRef, placeOfRef, type Ref } from "../lang/ref.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import { type SliceRange, sliceRange } from "../slice/range.ts";
import { fromUtf8Lossy as heldLossy } from "../string/bytes.ts";
import { bytesOfString, stringOfBytes } from "../string/kept-buffers.ts";
import type { RustString } from "../string/rust-string.ts";
import { bytesPlace } from "../str/placed-made.ts";
import { type TextSource, textOf } from "../str/placed.ts";
import { fromUtf8Lossy as textLossy, fromUtf8Str, type Utf8Error } from "../str/utf8-error.ts";
import type { Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import {
	fromBytes,
	fromRustString,
	intoRustString,
	ofText,
	type OsBytes,
	sliceEncodedBytes,
	splitAt,
	splitAtChecked,
} from "./os-str.ts";

/** `view`, the bytes `offset` into `source`, laid where those lie; the same bytes lie where they do. */
export function viewAt(view: OsBytes, source: readonly number[], offset: number): OsBytes {
	if (view !== source) layElements(view, 1n, 1n, rowPlace(source, 1n, 1n, BigInt(offset)));
	return view;
}

/** Where the first of `bytes` lies. */
function firstPlace(bytes: readonly number[]): PlaceAddress {
	return rowPlace(bytes, 1n, 1n, 0n);
}

/**
 * `OsStr::new` and `AsRef<OsStr>` of text: its UTF-8 bytes, where the text lies. Text handed as a
 * plain string, read off its `Ref` by a caller that views it only for a while, keeps no place.
 */
export function placedOfText(source: TextSource | string): OsBytes {
	if (typeof source === "string") return ofText(source);
	const text = textOf(source);
	const bytes = ofText(text.v);
	const lying = placeOfRef(text);
	if (lying !== undefined) layElements(bytes, 1n, 1n, lying);
	return bytes;
}

/** `OsStr::from_bytes` and `from_encoded_bytes_unchecked`: the bytes a slice views, where they lie. */
export function placedFromBytes(bytes: Slice<number>, lying?: PlaceAddress): OsBytes {
	const place = bytesPlace(bytes, lying);
	const viewed = fromBytes(bytes);
	if (bytes instanceof SliceMut) layElements(viewed, 1n, 1n, place);
	return viewed;
}

/** `to_str`: the text the bytes are, where they lie. */
export function placedToStr(bytes: readonly number[]): Option<Ref<string>> {
	const decoded = fromUtf8Str(bytes.slice());
	return decoded.ok ? some(new PlacedRef(cell(decoded.value), firstPlace(bytes))) : null;
}

/** `TryFrom<&OsStr> for &str`: the text, where the bytes lie, or where they stop being UTF-8. */
export function placedTryIntoStr(bytes: readonly number[]): Result<Ref<string>, Utf8Error> {
	const decoded = fromUtf8Str(bytes.slice());
	return decoded.ok ? ok(new PlacedRef(cell(decoded.value), firstPlace(bytes))) : decoded;
}

/** `to_string_lossy`: text that is all valid borrowed where the bytes lie; any other owned. */
export function placedToStringLossy(bytes: readonly number[]): Cow<Ref<string>, string> {
	const made = textLossy(bytes.slice());
	return made.tag === "Borrowed" ? { tag: "Borrowed", 0: new PlacedRef(cell(made[0]), firstPlace(bytes)) } : made;
}

/** `to_string_lossy` where strings are held with their room. */
export function placedToStringLossyHeld(bytes: readonly number[]): Cow<Ref<string>, RustString> {
	const made = heldLossy(bytes.slice());
	return made.tag === "Borrowed" ? { tag: "Borrowed", 0: new PlacedRef(cell(made[0]), firstPlace(bytes)) } : made;
}

/** `OsStr::split_at`: each half where it lies. */
export function placedSplitAt(bytes: readonly number[], middle: number): [OsBytes, OsBytes] {
	const [before, after] = splitAt(bytes, middle);
	return [viewAt(before, bytes, 0), viewAt(after, bytes, middle)];
}

/** `OsStr::split_at_checked`. */
export function placedSplitAtChecked(bytes: readonly number[], middle: number): Option<[OsBytes, OsBytes]> {
	const halves = splitAtChecked(bytes, middle);
	if (halves === null) return null;
	const [before, after] = halves;
	return [viewAt(before, bytes, 0), viewAt(after, bytes, middle)];
}

/** `OsString::from` and `PathBuf::from` of a `String`: its buffer, where it lies. */
export function placedFromRustString(text: RustString): OsBytes {
	return bytesOfString(fromRustString(text), text);
}

/** `OsString::into_string`: a string where the buffer lies, or the same bytes back. */
export function placedIntoRustString(bytes: OsBytes): Result<RustString, OsBytes> {
	const made = intoRustString(bytes);
	return made.ok ? ok(stringOfBytes(made.value, bytes)) : made;
}

/** `OsStr::slice_encoded_bytes`: the range, where it lies; its bounds are read again once checked. */
export function placedSliceEncodedBytes(bytes: readonly number[], range: SliceRange): OsBytes {
	const sliced = sliceEncodedBytes(bytes, range);
	const [start] = sliceRange(range, bytes.length);
	return viewAt(sliced, bytes, start);
}
