// How far into the text it was made of an iterator of characters is, as Rust's `Chars` and
// `CharIndices` know it, and, for a program that reads the address of text, where that text lies:
// what it has left starts past the text's start by the bytes it has given from the front.
import type { Ref } from "../lang/ref.ts";
import type { TextIter } from "./iter.ts";

/** The text each iterator of characters goes over, where the program reads where it lies. */
const sources = new WeakMap<object, Ref<string>>();

/** The byte of that text each iterator's first character starts at, where it is not the first. */
const starts = new WeakMap<object, number>();

/** `characters` goes over the text of `source`. */
export function placeCharacters<T>(characters: TextIter<T>, source: Ref<string>): void {
	sources.set(characters, source);
}

/** The text `characters` goes over, where it was placed. */
export function charactersSource<T>(characters: TextIter<T>): Ref<string> | undefined {
	return sources.get(characters);
}

/** How many bytes the characters `characters` has given from the front take. */
export function bytesGiven<T>(characters: TextIter<T>): number {
	return characters.widths.slice(0, characters.front).reduce((total, width) => total + width, 0);
}

/** The byte of the text it was made of that the next character from the front starts at. */
export function frontByte<T>(characters: TextIter<T>): number {
	return (starts.get(characters) ?? 0) + bytesGiven(characters);
}

/** `cloned`, a clone of what `characters` has left, is as far into the same text. */
export function carryCharacters<T>(characters: TextIter<T>, cloned: TextIter<T>): void {
	starts.set(cloned, frontByte(characters));
	const source = sources.get(characters);
	if (source !== undefined) sources.set(cloned, source);
}
