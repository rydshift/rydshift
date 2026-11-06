import { type FlatMapIter, TextIter } from "../iter/iter.ts";
import { flatMap } from "../iter/adapters.ts";
import { cloneArray, cloneFlatMap, cloneText } from "../iter/clone.ts";
import { cloneShared } from "../lang/closure.ts";
import type { Clone, Display } from "../lang/traits.ts";
import { failed, type Formatter, OK_UNIT, writeChar } from "../fmt/fmt.ts";
import { escapeDebug as escapeCharacterDebug } from "../char/char.ts";
import { characterLength } from "./utf8.ts";


/** `str::chars`. */
export function chars(value: string): TextIter<string> {
  const characters = [...value];
  return new TextIter(characters, characters.map(characterLength));
}

/** `str::char_indices`: each character with the byte it starts at. */
export function charIndices(value: string): TextIter<[number, string]> {
  const indexed: Array<[number, string]> = [];
  const widths: number[] = [];
  let byteIndex = 0;
  for (const character of value) {
    const bytes = characterLength(character);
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

/** `str::EscapeDebug`'s `Display`, as Rust's: each character a clone has left, unpadded. */
export const DisplayEscapeDebug = {
  fmt: (escape: FlatMapIter<string, Iterable<string>, string>, formatter: Formatter) => {
    const left = cloneEscapeDebug().clone(escape);
    for (let character = left.next(); character !== null; character = left.next()) {
      const written = writeChar(formatter, character);
      if (failed(written)) return written;
    }
    return OK_UNIT;
  },
} satisfies Display<FlatMapIter<string, Iterable<string>, string>>;
