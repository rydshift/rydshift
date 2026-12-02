// `<[u8]>::escape_ascii`: each byte as `ascii::escape_default` writes it, flattened as Rust's
// `EscapeAscii` flattens them, which writes the escape as its `Display`; and a byte's own escape,
// `ascii::escape_default` and `u8::escape_ascii`, which is the array of what it writes.
import { debugStruct, finishNonExhaustiveDebugStruct } from "../fmt/builders.ts";
import { type Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import { flatMap } from "../iter/adapters.ts";
import { cloneArray, cloneFlatMap } from "../iter/clone.ts";
import type { ArrayIter, FlatMapIter } from "../iter/iter.ts";
import { of } from "../iter/sources.ts";
import { cloneShared } from "../lang/closure.ts";
import type { Clone, Debug, Display } from "../lang/traits.ts";
import { arrayOf, type Slice } from "./indexing.ts";

/** What `ascii::escape_default` writes of `byte`. */
function escapedByte(byte: number): string {
  switch (byte) {
    case 0x09:
      return "\\t";
    case 0x0d:
      return "\\r";
    case 0x0a:
      return "\\n";
    case 0x5c:
      return "\\\\";
    case 0x27:
      return "\\'";
    case 0x22:
      return "\\\"";
  }
  return byte >= 0x20 && byte <= 0x7e ? String.fromCharCode(byte) : `\\x${byte.toString(16).padStart(2, "0")}`;
}

/** `ascii::escape_default` and `u8::escape_ascii`: the bytes that escape `byte`. */
export function asciiEscapeDefault(byte: number): ArrayIter<number> {
  return of([...escapedByte(byte)].map((character) => character.charCodeAt(0)));
}

/** What `escape_ascii` makes each byte into. */
export const escapeByte = (byte: number): Iterable<number> => asciiEscapeDefault(byte);

/** `ascii::EscapeDefault`'s `Display`: what it has left, unpadded. */
export const DisplayAsciiEscape: Display<ArrayIter<number>> = {
  fmt: (escape, formatter) =>
    writeStrFormatter(
      formatter,
      escape.values
        .slice(escape.front, escape.back)
        .map((entry) => String.fromCharCode(entry.value))
        .join(""),
    ),
};

/** `EscapeDefault { .. }`. */
export const DebugAsciiEscape: Debug<ArrayIter<number>> = {
  fmt: (_escape, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "EscapeDefault")),
};

export type EscapeAscii = FlatMapIter<number, Iterable<number>, number>;

export function escapeAscii(bytes: Slice<number>): EscapeAscii {
  return flatMap<number, Iterable<number>, number>(of(arrayOf(bytes)), escapeByte, "keeps");
}

/** `EscapeAscii`, which borrows: its `Clone` asks for nothing. */
export function cloneEscapeAscii(): Clone<EscapeAscii> {
  return cloneFlatMap(cloneArray<number>(), cloneShared<(value: number) => Iterable<number>>(), cloneArray<number>());
}

/** What it has left, through a clone of it, as text. */
export const DisplayEscapeAscii: Display<EscapeAscii> = {
  fmt: (escape, formatter: Formatter) => {
    const left = cloneEscapeAscii().clone(escape);
    let text = "";
    for (let byte = left.next(); byte !== null; byte = left.next()) text += String.fromCharCode(byte);
    return writeStrFormatter(formatter, text);
  },
};

/** `EscapeAscii { .. }`. */
export const DebugEscapeAscii: Debug<EscapeAscii> = {
  fmt: (_escape, formatter) => finishNonExhaustiveDebugStruct(debugStruct(formatter, "EscapeAscii")),
};

/** The ASCII lowercase of `byte`. */
const lowerAscii = (byte: number): number => (byte >= 0x41 && byte <= 0x5a ? byte | 0x20 : byte);

/** `<[u8]>::eq_ignore_ascii_case`: as long as `other`, and equal to it byte by byte as each byte's
 * ASCII lowercase. */
export function eqIgnoreAsciiCase(bytes: Slice<number>, other: Slice<number>): boolean {
  const left = arrayOf(bytes);
  const right = arrayOf(other);
  return left.length === right.length && left.every((byte, index) => lowerAscii(byte) === lowerAscii(right[index] ?? -1));
}
