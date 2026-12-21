// Text whose address the program reads: a reference to it is the `Ref` of where its first byte
// lies, in the buffer of the string it is of, in storage of a literal's own, or past the start of
// the text it was cut from by the bytes before it. A string's buffer is storage as large as its
// capacity, and other storage once the string grows or shrinks its capacity, as Rust's moves when
// it reallocates; a string of no capacity lies at the alignment of a byte, as Rust's dangling one.
import { fixedPlace, PlaceAddress, reserved } from "../lang/address.ts";
import type { Location } from "../lang/location.ts";
import { cell, PlacedRef, placeOfRef, type Ref } from "../lang/ref.ts";
import type { RangeBounds } from "../ops/range.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Integer } from "../num/integer/spec.ts";
import { tryIndexedRange } from "../slice/range.ts";
import { RustString } from "../string/rust-string.ts";
import {
	rsplitOnce,
	splitOnce,
	stripPrefix,
	stripSuffix,
	trimEnd,
	trimMatches,
	trimStart,
} from "./operations.ts";
import { get, indexedText, slice, type StrPattern, trimEndPattern, trimStartPattern } from "./str.ts";
import { textLength } from "./utf8.ts";

/** The buffer each string lies in, and the capacity it was reserved for. */
const buffers = new WeakMap<RustString, { readonly cap: number; readonly storage: object }>();

/** Where the buffer of `owner` lies. */
function bufferPlace(owner: RustString): PlaceAddress {
	if (owner.cap === 0) return fixedPlace(1n);
	const known = buffers.get(owner);
	if (known !== undefined && known.cap === owner.cap) return new PlaceAddress(known.storage, 0n);
	const storage = {};
	reserved(storage, BigInt(owner.cap));
	buffers.set(owner, { cap: owner.cap, storage });
	return new PlaceAddress(storage, 0n);
}

/** What a placed text call is handed: a reference to text, or a string, however borrowed. */
export type TextSource = Ref<string> | RustString | Ref<RustString>;

/** `source` as a reference to the text it holds: a string's is its whole buffer. */
function textOf(source: TextSource): Ref<string> {
	if (source instanceof RustString) return stringText(source);
	return isTextRef(source) ? source : stringText(source.v);
}

function isTextRef(reference: Ref<string> | Ref<RustString>): reference is Ref<string> {
	return typeof reference.v === "string";
}

/** The text of `owner`, where its buffer lies. */
export function stringText(owner: RustString | Ref<RustString>): Ref<string> {
	const string = owner instanceof RustString ? owner : owner.v;
	return new PlacedRef(cell(string.text), bufferPlace(string));
}

/** `text`, `start` bytes into `source`, where that lies. */
function piece(source: Ref<string>, start: number, text: string): Ref<string> {
	const lying = placeOfRef(source);
	return lying === undefined ? cell(text) : new PlacedRef(cell(text), lying.at(BigInt(start)));
}

/** `text`, which ends where `source` does. */
function endPiece(source: Ref<string>, text: string): Ref<string> {
	return piece(source, textLength(source.v) - textLength(text), text);
}

/** A literal, `text`, which lies at `lying`, storage reserved for it once. */
export function literalText(text: string, lying: PlaceAddress): Ref<string> {
	return new PlacedRef(cell(text), lying);
}

/** `&*source`: the text itself, where it lies. */
export function placedText(source: TextSource): Ref<string> {
	return textOf(source);
}

/** `&source[range]`, or its panic. */
export function placedSliceRange(source: TextSource, range: RangeBounds<Integer>, at?: Location): Ref<string> {
	const text = textOf(source);
	const [start, end] = indexedText(text.v, range, at);
	return piece(text, start, slice(text.v, start, end, at));
}

/** `source.get(range)`. */
export function placedGetRange(source: TextSource, range: RangeBounds<Integer>): Option<Ref<string>> {
	const text = textOf(source);
	const bounds = tryIndexedRange(range, textLength(text.v));
	if (bounds === null) return null;
	const got = get(text.v, bounds[0], bounds[1]);
	return got === null ? null : some(piece(text, Number(bounds[0]), unwrapSome(got)));
}

export function placedTrim(source: TextSource): Ref<string> {
	const text = textOf(source);
	return piece(text, textLength(text.v) - textLength(trimStart(text.v)), trimEnd(trimStart(text.v)));
}

export function placedTrimStart(source: TextSource): Ref<string> {
	const text = textOf(source);
	return endPiece(text, trimStart(text.v));
}

export function placedTrimEnd(source: TextSource): Ref<string> {
	const text = textOf(source);
	return piece(text, 0, trimEnd(text.v));
}

export function placedTrimMatches(source: TextSource, pattern: StrPattern): Ref<string> {
	const text = textOf(source);
	const started = trimStartPattern(text.v, pattern);
	return piece(text, textLength(text.v) - textLength(started), trimMatches(text.v, pattern));
}

export function placedTrimStartMatches(source: TextSource, pattern: StrPattern): Ref<string> {
	const text = textOf(source);
	return endPiece(text, trimStartPattern(text.v, pattern));
}

export function placedTrimEndMatches(source: TextSource, pattern: StrPattern): Ref<string> {
	const text = textOf(source);
	return piece(text, 0, trimEndPattern(text.v, pattern));
}

export function placedStripPrefix(source: TextSource, prefix: StrPattern): Option<Ref<string>> {
	const text = textOf(source);
	const stripped = stripPrefix(text.v, prefix);
	return stripped === null ? null : some(endPiece(text, unwrapSome(stripped)));
}

export function placedStripSuffix(source: TextSource, suffix: StrPattern): Option<Ref<string>> {
	const text = textOf(source);
	const stripped = stripSuffix(text.v, suffix);
	return stripped === null ? null : some(piece(text, 0, unwrapSome(stripped)));
}

/** The two pieces of `source` either side of a match, each where it lies. */
function placedHalves(source: Ref<string>, halves: Option<[string, string]>): Option<[Ref<string>, Ref<string>]> {
	if (halves === null) return null;
	const [before, after] = unwrapSome(halves);
	return some([piece(source, 0, before), endPiece(source, after)]);
}

export function placedSplitOnce(source: TextSource, pattern: StrPattern): Option<[Ref<string>, Ref<string>]> {
	const text = textOf(source);
	return placedHalves(text, splitOnce(text.v, pattern));
}

export function placedRsplitOnce(source: TextSource, pattern: StrPattern): Option<[Ref<string>, Ref<string>]> {
	const text = textOf(source);
	return placedHalves(text, rsplitOnce(text.v, pattern));
}
