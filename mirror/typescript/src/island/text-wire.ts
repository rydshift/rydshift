// The codecs of text: a `str`, and an owned `String` with the capacity it keeps beside it. Text
// crosses after a byte that says whether it is in an allocation the island keeps a copy of, and if
// so which and where in it (`rydshift_island`'s `wire/allocations.rs`): JavaScript text is in no
// allocation of its own, and the island copies none of it, so it is always the first.

import { textLength } from "../str/utf8.ts";
import { RustString } from "../string/rust-string.ts";
import { textParts } from "./parts.ts";
import { readU32, readU64, readU8, take, type Reader, type Wire, writeBytes, writeLength, writeU64, writeU8, type Writer } from "./wire.ts";

const encoder = new TextEncoder();

/** A `str`. */
export const text: Wire<string> = {
  ...textParts,
  encode(writer, value) {
    encodeText(writer, value);
  },
  decode(reader) {
    return decodeText(reader);
  },
};

/** The byte before text in no allocation the island keeps a copy of. */
const UNPLACED = 0;
/** The byte before text in one, which the allocation and where in it follow. */
const PLACED = 1;

function encodeText(writer: Writer, value: string): number {
  if (!value.isWellFormed()) {
    throw new Error(
      "a string with half of a surrogate pair is not text an island can read",
    );
  }
  const bytes = encoder.encode(value);
  writeU8(writer, UNPLACED);
  writeLength(writer, bytes.length);
  writeBytes(writer, bytes);
  return bytes.length;
}

function decodeText(reader: Reader): string {
  const placement = readU8(reader);
  if (placement === PLACED) {
    readU64(reader);
    readU64(reader);
  } else if (placement !== UNPLACED) {
    throw new Error(`the island's answer says ${placement} of where text is`);
  }
  const length = readU32(reader);
  const start = take(reader, length);
  return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(
    reader.bytes.subarray(start, start + length),
  );
}

/** An owned `String` held as JavaScript text. */
export const string: Wire<string> = {
  ...textParts,
  encode(writer, value) {
    const length = encodeText(writer, value);
    writeU64(writer, BigInt(length));
  },
  decode(reader) {
    const value = decodeText(reader);
    readU64(reader);
    return value;
  },
};

/** An owned `String` whose Rust capacity the program observes. */
export const rustString: Wire<RustString> = {
  ...textParts,
  encode(writer, value) {
    encodeText(writer, value.text);
    writeU64(writer, BigInt(value.cap));
  },
  decode(reader) {
    const value = decodeText(reader);
    const cap = Number(readU64(reader));
    return new RustString(value, textLength(value), cap);
  },
};
