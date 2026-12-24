// Text the standard library makes of what is no text, for a program that reads the address of text:
// what `from_utf8`, `from_utf8_lossy` and `utf8_chunks` make of bytes lies where the bytes do, and
// what characters have left of text lies past where the text does by the bytes of those given from
// the front.
import type { Cow } from "../borrow/cow.ts";
import { charactersSource, frontByte, placeCharacters } from "../iter/character-places.ts";
import type { TextIter } from "../iter/iter.ts";
import { layElements, type PlaceAddress, rowPlace } from "../lang/address.ts";
import { cell, PlacedRef, type Ref } from "../lang/ref.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import { fromUtf8Lossy } from "../string/bytes.ts";
import type { RustString } from "../string/rust-string.ts";
import { arrayOf, type Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import { charIndicesAsStr, type HeldCharIndices, indexedCharacters } from "./char-indices.ts";
import { charIndices, charIndicesWide, chars, charsAsStr } from "./iterators.ts";
import { type Utf8Chunk, Utf8Chunks } from "./lossy.ts";
import { piece, type TextSource, textOf } from "./placed.ts";
import { fromUtf8Str, fromUtf8Unchecked, type Utf8Error } from "./utf8-error.ts";

/** Where the first of `bytes` lies, in the array that keeps them: an array's at `lying`, its place. */
export function bytesPlace(bytes: Slice<number>, lying?: PlaceAddress): PlaceAddress {
	const [array, start] = bytes instanceof SliceMut ? [bytes.array, bytes.start] : [bytes, 0];
	if (lying !== undefined) layElements(array, 1n, 1n, lying);
	return rowPlace(array, 1n, 1n, BigInt(start));
}

/** `str::from_utf8`: the text `bytes` are, where they lie, or where they stop being UTF-8. */
export function placedFromUtf8(bytes: Slice<number>, lying?: PlaceAddress): Result<Ref<string>, Utf8Error> {
	const decoded = fromUtf8Str(bytes);
	return decoded.ok ? ok(new PlacedRef(cell(decoded.value), bytesPlace(bytes, lying))) : decoded;
}

/** `str::from_utf8_unchecked`, whose caller guarantees valid UTF-8: the text, where the bytes lie. */
export function placedFromUtf8Unchecked(bytes: Slice<number>, lying?: PlaceAddress): Ref<string> {
	return new PlacedRef(cell(fromUtf8Unchecked(bytes)), bytesPlace(bytes, lying));
}

/** `String::from_utf8_lossy`: text that is all valid is borrowed where the bytes lie; any other is owned. */
export function placedFromUtf8Lossy(bytes: Slice<number>, lying?: PlaceAddress): Cow<Ref<string>, RustString> {
	const made = fromUtf8Lossy(bytes);
	return made.tag === "Borrowed" ? { tag: "Borrowed", 0: new PlacedRef(cell(made[0]), bytesPlace(bytes, lying)) } : made;
}

/** `<[u8]>::utf8_chunks`: each run of valid UTF-8 lies where its bytes do. */
export function placedUtf8Chunks(bytes: Slice<number>, lying?: PlaceAddress): Utf8Chunks {
	return new Utf8Chunks(arrayOf(bytes), 0, bytesPlace(bytes, lying));
}

/** `Utf8Chunk::valid`: the run's text, where its bytes lie. */
export function placedUtf8ChunkValid(chunk: Utf8Chunk): Ref<string> {
	return chunk.lying === undefined ? cell(chunk.valid) : new PlacedRef(cell(chunk.valid), chunk.lying);
}

/** What `characters` has left, `left`, where it lies in the text they go over. */
function placedLeft<T>(characters: TextIter<T>, left: string): Ref<string> {
	const source = charactersSource(characters);
	return source === undefined ? cell(left) : piece(source, frontByte(characters), left);
}

/** `str::chars` of `source`, which keeps where the text it goes over lies. */
export function placedChars(source: TextSource): TextIter<string> {
	const text = textOf(source);
	const characters = chars(text.v);
	placeCharacters(characters, text);
	return characters;
}

/** `Chars::as_str`: the text of the characters left, where it lies in the text they go over. */
export function placedCharsAsStr(characters: TextIter<string>): Ref<string> {
	return placedLeft(characters, charsAsStr(characters));
}

/** `str::char_indices` of `source`, which keeps where the text it goes over lies. */
export function placedCharIndices(source: TextSource): TextIter<[number, string]> {
	const text = textOf(source);
	const indices = charIndices(text.v);
	placeCharacters(indices, text);
	return indices;
}

/** `str::char_indices` of `source`, for a crate whose `usize` is a bigint. */
export function placedCharIndicesWide(source: TextSource): TextIter<[bigint, string]> {
	const text = textOf(source);
	const indices = charIndicesWide(text.v);
	placeCharacters(indices, text);
	return indices;
}

/** `CharIndices::as_str`: the text of the characters left, where it lies in the text they go over. */
export function placedCharIndicesAsStr<Index, U>(indices: HeldCharIndices<Index, U>): Ref<string> {
	const characters = indexedCharacters(indices);
	return placedLeft(characters, charIndicesAsStr(characters));
}
