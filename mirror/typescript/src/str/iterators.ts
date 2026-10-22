import { type FlatMapIter, TextIter } from "../iter/iter.ts";
import { flatMap } from "../iter/adapters.ts";
import { cloneArray, cloneFlatMap, cloneText } from "../iter/clone.ts";
import { cloneShared } from "../lang/closure.ts";
import type { Clone } from "../lang/traits.ts";
import { escapeDebug as escapeCharacterDebug } from "../char/char.ts";

/** How many bytes UTF-8 takes for `character`. */
function width(character: string): number {
  const code = character.codePointAt(0) ?? 0;
  return code < 0x80 ? 1 : code < 0x800 ? 2 : code < 0x1_0000 ? 3 : 4;
}

/** `str::chars`. */
export function chars(value: string): TextIter<string> {
  const characters = [...value];
  return new TextIter(characters, characters.map(width));
}

/** `str::char_indices`: each character with the byte it starts at. */
export function charIndices(value: string): TextIter<[number, string]> {
  const indexed: Array<[number, string]> = [];
  const widths: number[] = [];
  let byteIndex = 0;
  for (const character of value) {
    const bytes = width(character);
    indexed.push([byteIndex, character]);
    widths.push(bytes);
    byteIndex += bytes;
  }
  return new TextIter(indexed, widths);
}

/** `str::char_indices`, for a crate whose `usize` is a bigint. */
export function charIndicesWide(value: string): TextIter<[bigint, string]> {
  const counted = charIndices(value);
  return new TextIter(counted.items.map<[bigint, string]>(([index, character]) => [BigInt(index), character]), counted.widths);
}

/** `str::escape_debug`: each character as `char::escape_debug` writes it. */
export function escapeDebug(value: string): FlatMapIter<string, Iterable<string>, string> {
  return flatMap<string, Iterable<string>, string>(chars(value), escapeCharacterDebug, "keeps");
}

/** `str::EscapeDebug`, which borrows: its `Clone` asks for nothing. */
export function cloneEscapeDebug(): Clone<FlatMapIter<string, Iterable<string>, string>> {
  return cloneFlatMap(cloneText<string>(), cloneShared<(value: string) => Iterable<string>>(), cloneArray<string>());
}
