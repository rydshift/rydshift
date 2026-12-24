// What a `CharIndices` has not given, as text, and where the next character it gives from the front
// starts, as Rust's `as_str` and `offset` read them: past the start of the text by the bytes of the
// characters it has given from the front, however many it has given from the back.
import { frontByte } from "../iter/character-places.ts";
import { type MapIter, TextIter } from "../iter/iter.ts";

/** A text's characters with where each starts, or the mapping of them a program holds them as. */
export type HeldCharIndices<Index, U> = TextIter<[Index, string]> | MapIter<[Index, string], U>;

/** The runtime's characters with where each starts, of what the program holds. */
export function indexedCharacters<Index, U>(indices: HeldCharIndices<Index, U>): TextIter<[Index, string]> {
	if (indices instanceof TextIter) return indices;
	const source = indices.source;
	if (source instanceof TextIter) return source;
	throw new TypeError("rydshift: a mapping of the characters of text that holds no text's characters");
}

/** `CharIndices::as_str`: the text of the characters left, from either end. */
export function charIndicesAsStr<Index, U>(indices: HeldCharIndices<Index, U>): string {
	const characters = indexedCharacters(indices);
	return characters.items.slice(characters.front, characters.back).map((entry) => entry[1]).join("");
}

/** `CharIndices::offset`: the byte the next character from the front starts at. */
export function charIndicesOffset<Index, U>(indices: HeldCharIndices<Index, U>): number {
	return frontByte(indexedCharacters(indices));
}

/** `CharIndices::offset`, for a crate whose `usize` is a bigint. */
export function charIndicesOffsetWide<Index, U>(indices: HeldCharIndices<Index, U>): bigint {
	return BigInt(charIndicesOffset(indices));
}
