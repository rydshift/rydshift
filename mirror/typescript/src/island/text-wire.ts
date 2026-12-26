// The codecs of text: a `str`, and an owned `String` with the capacity it keeps beside it. Text
// crosses after a byte that says whether it is in an allocation the island keeps a copy of, and if
// so which and where in it (`rydshift_island`'s `wire/allocations.rs`). JavaScript text is in no
// allocation of its own: only text a crate that reads its addresses places, lent to a function
// that reads addresses, crosses with where it lies, so the island reads it where it read it before.
// Text of the island's own it lends a program that reads addresses lies where the island says.

import { fixedPlace, placedAllocation, placePart } from "../lang/address.ts";
import { cell, PlacedRef, placeOfRef, type Ref } from "../lang/ref.ts";
import { boxedText as boxedTextOf } from "../str/boxed-text.ts";
import { stringText } from "../str/placed.ts";
import { textLength } from "../str/utf8.ts";
import { RustString, StringBuffer } from "../string/rust-string.ts";
import { textParts } from "./parts.ts";
import { readU32, readU64, take, type Reader, type Wire, writeBytes, writeLength, writeU64, writeU8, type Writer } from "./wire.ts";
import { readTextPlacement, UNPLACED, writePlaced } from "./runs.ts";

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

function encodeText(writer: Writer, value: string): number {
  writeU8(writer, UNPLACED);
  return writeTextBytes(writer, value);
}

function writeTextBytes(writer: Writer, value: string): number {
  if (!value.isWellFormed()) {
    throw new Error(
      "a string with half of a surrogate pair is not text an island can read",
    );
  }
  const bytes = encoder.encode(value);
  writeLength(writer, bytes.length);
  writeBytes(writer, bytes);
  return bytes.length;
}

function decodeText(reader: Reader): string {
  readTextPlacement(reader);
  return readTextBytes(reader);
}

function readTextBytes(reader: Reader): string {
  const length = readU32(reader);
  const start = take(reader, length);
  return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(
    reader.bytes.subarray(start, start + length),
  );
}

/**
 * A `&str` of a crate that reads the addresses of text, the `Ref` of where it lies. Lent by a call
 * of a function that reads addresses, it crosses with the allocation it lies in and where there;
 * text the island gives back from its copy of one is the program's own text there.
 */
export const placedText: Wire<Ref<string>> = {
  ...textParts,
  encode(writer, value) {
    const lying = placeOfRef(value);
    const allocation = lying === undefined ? undefined : placedAllocation(lying);
    if (!writer.placesText || lying === undefined || allocation === undefined) {
      encodeText(writer, value.v);
      return;
    }
    writePlaced(writer, lying.storage, allocation, lying.offset);
    writeTextBytes(writer, value.v);
    const lent = writer.lentTexts.get(allocation);
    if (lent === undefined) writer.lentTexts.set(allocation, [value]);
    else lent.push(value);
  },
  decode(reader) {
    const placement = readTextPlacement(reader);
    const value = readTextBytes(reader);
    if (placement === undefined) return cell(value);
    if (typeof placement === "bigint") return new PlacedRef(cell(value), fixedPlace(placement));
    const [allocation, offset] = placement;
    const end = offset + BigInt(textLength(value));
    for (const lent of reader.lent.lentTexts.get(allocation) ?? []) {
      const lying = placeOfRef(lent);
      if (lying === undefined) continue;
      if (lying.offset <= offset && end <= lying.offset + BigInt(textLength(lent.v))) {
        return new PlacedRef(cell(value), lying.at(offset - lying.offset));
      }
    }
    return cell(value);
  },
};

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
    // One behind a shared reference is read where its buffer is.
    if (writer.placesText) placedText.encode(writer, stringText(value));
    else encodeText(writer, value.text);
    writeU64(writer, BigInt(value.cap));
  },
  decode(reader) {
    const placement = readTextPlacement(reader);
    const value = readTextBytes(reader);
    const cap = Number(readU64(reader));
    const buffer = typeof placement === "bigint" ? islandBuffer(placement, cap) : undefined;
    return new RustString(value, textLength(value), cap, buffer);
  },
};

/**
 * A `Box<str>` of a crate that reads where text lies, the cell of its text. It crosses as its text,
 * which the island owns a box of its own of, and one the island gives is a buffer of its own here.
 */
export const boxedText: Wire<Ref<string>> = {
  encode(writer, value) {
    encodeText(writer, value.v);
  },
  decode(reader) {
    return boxedTextOf(decodeText(reader));
  },
};

/** The buffer of a string of the island's own it lends, of `cap` bytes, which lies at `at`. */
function islandBuffer(at: bigint, cap: number): StringBuffer {
  const storage = {};
  placePart(storage, fixedPlace(at));
  const buffer = new StringBuffer();
  buffer.storage = storage;
  buffer.cap = cap;
  return buffer;
}
