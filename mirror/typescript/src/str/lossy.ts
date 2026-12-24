// `<[u8]>::utf8_chunks`: the bytes as runs of valid UTF-8, each followed by the invalid bytes that
// end it, as Rust's `Utf8Chunks` finds them; and `Utf8Chunk`, what each run is.
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import { failed, writeStrFormatter } from "../fmt/fmt.ts";
import { Iter } from "../iter/iter.ts";
import type { Clone, Debug, PartialEq } from "../lang/traits.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { escapeCharDebug } from "../char/char.ts";
import { listOf } from "../iter/debug.ts";
import { DebugStr } from "./records.ts";
import { arrayOf, type Slice } from "../vec/indexing.ts";
import type { PlaceAddress } from "../lang/address.ts";

const decoder = new TextDecoder("utf-8", { ignoreBOM: true });

/** `Utf8Chunk`: a run of valid UTF-8, and the invalid bytes after it, and where the run lies where the program reads that. */
export class Utf8Chunk {
  constructor(readonly valid: string, readonly invalid: number[], readonly lying?: PlaceAddress) {}
}

export const valid = (chunk: Utf8Chunk): string => chunk.valid;

export const invalid = (chunk: Utf8Chunk): number[] => chunk.invalid;

/** `#[derive(Debug)]`: `Utf8Chunk { valid, invalid }`. */
export const DebugUtf8Chunk: Debug<Utf8Chunk> = {
  fmt: (chunk, formatter) => {
    const builder = fieldDebugStruct(debugStruct(formatter, "Utf8Chunk"), "valid", chunk.valid, DebugStr);
    return finishDebugStruct(fieldDebugStruct(builder, "invalid", chunk.invalid, listOf(DebugU8)));
  },
};

export const CloneUtf8Chunk: Clone<Utf8Chunk> = { clone: (chunk) => chunk };

export const PartialEqUtf8Chunk: PartialEq<Utf8Chunk> = {
  eq: (left, right) =>
    left.valid === right.valid && left.invalid.length === right.invalid.length && left.invalid.every((byte, index) => right.invalid[index] === byte),
};

/** `utf8_char_width`. */
function width(byte: number): number {
  if (byte < 0x80) return 1;
  if (byte < 0xc2) return 0;
  if (byte < 0xe0) return 2;
  if (byte < 0xf0) return 3;
  return byte < 0xf5 ? 4 : 0;
}

const isContinuation = (byte: number): boolean => (byte & 0xc0) === 0x80;

/** Whether `second` may follow the lead byte `first` of a sequence of `count` bytes. */
function secondFits(first: number, second: number, count: number): boolean {
  if (count === 3) {
    if (first === 0xe0) return second >= 0xa0 && second <= 0xbf;
    if (first >= 0xe1 && first <= 0xec) return second >= 0x80 && second <= 0xbf;
    if (first === 0xed) return second >= 0x80 && second <= 0x9f;
    return first >= 0xee && first <= 0xef && second >= 0x80 && second <= 0xbf;
  }
  if (first === 0xf0) return second >= 0x90 && second <= 0xbf;
  if (first >= 0xf1 && first <= 0xf3) return second >= 0x80 && second <= 0xbf;
  return first === 0xf4 && second >= 0x80 && second <= 0x8f;
}

/** `Utf8Chunks`: the chunks of what it has left of the bytes, whose first lies at `lying` where the program reads that. */
export class Utf8Chunks extends Iter<Utf8Chunk> {
  constructor(readonly source: readonly number[], public start = 0, readonly lying?: PlaceAddress) {
    super();
  }

  next(): Option<Utf8Chunk> {
    const source = this.source;
    if (this.start >= source.length) return null;
    const at = (offset: number) => source[this.start + offset] ?? 0;
    let index = 0;
    let validUpTo = 0;
    scan: while (this.start + index < source.length) {
      const byte = at(index);
      index += 1;
      if (byte >= 0x80) {
        const count = width(byte);
        if (count === 2) {
          if (!isContinuation(at(index))) break scan;
          index += 1;
        } else if (count === 3 || count === 4) {
          if (!secondFits(byte, at(index), count)) break scan;
          index += 1;
          for (let rest = 2; rest < count; rest += 1) {
            if (!isContinuation(at(index))) break scan;
            index += 1;
          }
        } else {
          break scan;
        }
      }
      validUpTo = index;
    }
    const inspected = source.slice(this.start, this.start + index);
    const lying = this.lying?.at(BigInt(this.start));
    this.start += index;
    return some(new Utf8Chunk(decoder.decode(Uint8Array.from(inspected.slice(0, validUpTo))), inspected.slice(validUpTo), lying));
  }
}

export function utf8Chunks(bytes: Slice<number>): Utf8Chunks {
  return new Utf8Chunks(arrayOf(bytes));
}

export function cloneUtf8Chunks(): Clone<Utf8Chunks> {
  return { clone: (chunks) => new Utf8Chunks(chunks.source, chunks.start, chunks.lying) };
}

/** `Utf8Chunks { source: ".." }`: what it has left, as text where it is valid, each `char` escaped
 * as text's `Debug` escapes it, and each invalid byte as `\xHH`. */
export const DebugUtf8Chunks: Debug<Utf8Chunks> = {
  fmt: (chunks, formatter) => {
    const shown: Debug<Utf8Chunks> = {
      fmt: (left, written) => {
        let text = "\"";
        const rest = new Utf8Chunks(left.source, left.start);
        for (let chunk = rest.next(); chunk !== null; chunk = rest.next()) {
          for (const character of chunk.valid) text += escapeCharDebug(character, "\"");
          for (const byte of chunk.invalid) text += `\\x${byte.toString(16).toUpperCase().padStart(2, "0")}`;
        }
        const opened = writeStrFormatter(written, text);
        if (failed(opened)) return opened;
        return writeStrFormatter(written, "\"");
      },
    };
    return finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Utf8Chunks"), "source", chunks, shown));
  },
};
