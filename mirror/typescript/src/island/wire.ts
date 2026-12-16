import { elementParts, type Lent, optionParts, type Parted, resultParts } from "./parts.ts";
import type { Island } from "./island.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import type { RustLayout } from "../slice/sort/rust-layout.ts";
import { bufferOf, made } from "../vec/capacity.ts";
import type { Slice } from "../vec/indexing.ts";

/**
 * How a value that is more than one value of the machine crosses to an island: as bytes,
 * little-endian, in the order the island's own half of the codec reads them. A number is
 * its bytes; a `bool` one byte; a `char` its scalar in four; text its length in bytes and its
 * UTF-8; a sequence its length and its elements; an array its elements alone; an `Option` or
 * a `Result` one byte for the case and then the value.
 */
export interface Wire<T, Input = T> extends Encoder<Input>, Parted {
  decode(reader: Reader): T;
  /**
   * Lets go of what the program handed the island of the value of the shared allocation `link`
   * names, as the allocation's last strong reference is let go of.
   */
  letGo?(link: bigint): undefined;
}


/** How a value that crosses to an island and never comes back is written. */
export interface Encoder<T> {
  encode(writer: Writer, value: T): undefined;
}

/** The bytes a call hands an island, written from the front. */
export class Writer {
  bytes: Uint8Array<ArrayBuffer> = new Uint8Array(64);
  view: DataView<ArrayBuffer> = new DataView(this.bytes.buffer);
  length = 0;
  /** How deep the values being written are lent for the call by shared references. */
  lending = 0;
  /**
   * The island of the cell whose value is being written, and whether the cell moves: a mutable
   * reference within it crosses as the place it refers to (`changing.ts`).
   */
  cell: { island: Island; moving: boolean } | undefined = undefined;
  /** The link of the allocation the island then shares that what is being written is in. */
  sharing: bigint | undefined = undefined;
  /** How many cells, shared allocations and values the island keeps were written. */
  parts = 0;
  /**
   * Whether what is written was lent and is the island's from now on: the references in it are
   * handed over, and its bytes are read by nothing.
   */
  handing = false;
  /** Lent references to each allocation whose value is being written that the value holds, by link. */
  inside = new Map<bigint, { strong: number; weak: number }>();
  /** Whether the news was read since the writing began. */
  settled = false;
  /** What reads back each place the parameter being written lends to be changed. */
  changes: Change[] = [];
  /** Each place the parameter being written lends to be changed, and its codec. */
  lent: Lent[] = [];
}

/** Reads what the island left of one place back into it. */
export type Change = (reader: Reader) => void;

/**
 * Makes room for `count` more bytes and gives where they start. The room may be a new buffer,
 * so nothing of the writer is read until this has returned: only the functions below write.
 */
function reserve(writer: Writer, count: number): number {
  const start = writer.length;
  const needed = start + count;
  if (needed > writer.bytes.length) {
    const grown = new Uint8Array(Math.max(needed, writer.bytes.length * 2));
    grown.set(writer.bytes.subarray(0, start));
    writer.bytes = grown;
    writer.view = new DataView(grown.buffer);
  }
  writer.length = needed;
  return start;
}

/** Writes by `write` what moves to the island, whatever holds it: nothing of it is lent or shared. */
export function moved(writer: Writer, write: () => void): undefined {
  const { lending, sharing } = writer;
  writer.lending = 0;
  writer.sharing = undefined;
  write();
  writer.lending = lending;
  writer.sharing = sharing;
}

/** A writer of bytes of their own that are part of what `writer` writes, handed over as it is. */
export function within(writer: Writer): Writer {
  const part = new Writer();
  part.lending = writer.lending;
  part.sharing = writer.sharing;
  part.handing = writer.handing;
  part.inside = writer.inside;
  return part;
}

/** What has been written so far. */
export function written(writer: Writer): Uint8Array<ArrayBuffer> {
  return writer.bytes.subarray(0, writer.length);
}

/** The bytes an island answered a call with, read from the front. */
export class Reader {
  view: DataView;
  at = 0;
  /** How deep the values being read are shown by shared references, held by the other side. */
  showing = 0;
  /** How many cells, shared allocations and values the island keeps were read. */
  parts = 0;
  /** The island of the cell whose value is being read. */
  cell: Island | undefined = undefined;

  constructor(public bytes: Uint8Array) {
    this.view = new DataView(bytes.buffer, bytes.byteOffset, bytes.byteLength);
  }
}

/**
 * `value` as the value of a cell of `island` crosses, where the cell moves or not: a mutable
 * reference within it crosses as the place it refers to (`changing.ts`).
 */
export function celled<T, Input>(island: Island, value: Wire<T, Input>, moving: boolean): Wire<T, Input> {
  return {
    ...value,
    encode(writer: Writer, written: Input): undefined {
      const outer = writer.cell;
      writer.cell = { island, moving };
      try {
        value.encode(writer, written);
      } finally {
        writer.cell = outer;
      }
    },
    decode(reader: Reader): T {
      const outer = reader.cell;
      reader.cell = island;
      try {
        return value.decode(reader);
      } finally {
        reader.cell = outer;
      }
    },
  };
}

/** Reads the rest of what `reader` reads from a copy, as a call into the island may write where it is. */
export function detach(reader: Reader): undefined {
  reader.bytes = reader.bytes.slice();
  reader.view = new DataView(reader.bytes.buffer);
}

/** Steps over `count` bytes and gives where they start. */
export function take(reader: Reader, count: number): number {
  const start = reader.at;
  if (start + count > reader.bytes.length) {
    throw new Error("the island's answer ends inside a value");
  }
  reader.at = start + count;
  return start;
}

export function writeU8(writer: Writer, value: number): undefined {
  const start = reserve(writer, 1);
  writer.view.setUint8(start, value);
}

export function writeI8(writer: Writer, value: number): undefined {
  const start = reserve(writer, 1);
  writer.view.setInt8(start, value);
}

export function writeU16(writer: Writer, value: number): undefined {
  const start = reserve(writer, 2);
  writer.view.setUint16(start, value, true);
}

export function writeI16(writer: Writer, value: number): undefined {
  const start = reserve(writer, 2);
  writer.view.setInt16(start, value, true);
}

export function writeU32(writer: Writer, value: number): undefined {
  const start = reserve(writer, 4);
  writer.view.setUint32(start, value, true);
}

export function writeI32(writer: Writer, value: number): undefined {
  const start = reserve(writer, 4);
  writer.view.setInt32(start, value, true);
}

export function writeU64(writer: Writer, value: bigint): undefined {
  const start = reserve(writer, 8);
  writer.view.setBigUint64(start, value, true);
}

export function writeI64(writer: Writer, value: bigint): undefined {
  const start = reserve(writer, 8);
  writer.view.setBigInt64(start, value, true);
}

export function writeF32(writer: Writer, value: number): undefined {
  const start = reserve(writer, 4);
  writer.view.setFloat32(start, value, true);
}

export function writeF64(writer: Writer, value: number): undefined {
  const start = reserve(writer, 8);
  writer.view.setFloat64(start, value, true);
}

export function writeBytes(writer: Writer, bytes: Uint8Array): undefined {
  const start = reserve(writer, bytes.length);
  writer.bytes.set(bytes, start);
}

/** The next `count` bytes, as a copy the reader no longer holds. */
export function readBytes(reader: Reader, count: number): Uint8Array<ArrayBuffer> {
  const start = take(reader, count);
  return reader.bytes.slice(start, start + count);
}

export function readU8(reader: Reader): number {
  return reader.view.getUint8(take(reader, 1));
}
export function readI8(reader: Reader): number {
  return reader.view.getInt8(take(reader, 1));
}
export function readU16(reader: Reader): number {
  return reader.view.getUint16(take(reader, 2), true);
}
export function readI16(reader: Reader): number {
  return reader.view.getInt16(take(reader, 2), true);
}
export function readU32(reader: Reader): number {
  return reader.view.getUint32(take(reader, 4), true);
}
export function readI32(reader: Reader): number {
  return reader.view.getInt32(take(reader, 4), true);
}
export function readU64(reader: Reader): bigint {
  return reader.view.getBigUint64(take(reader, 8), true);
}
export function readI64(reader: Reader): bigint {
  return reader.view.getBigInt64(take(reader, 8), true);
}
export function readF32(reader: Reader): number {
  return reader.view.getFloat32(take(reader, 4), true);
}
export function readF64(reader: Reader): number {
  return reader.view.getFloat64(take(reader, 8), true);
}

/** Checks that every byte was read: an answer is the values asked for and nothing more. */
export function finish(reader: Reader): undefined {
  const left = reader.bytes.length - reader.at;
  if (left !== 0) {
    throw new Error(
      `${left} bytes are left after the last value of the island's answer`,
    );
  }
}

/**
 * The codec of a value of several parts, which says itself how each part crosses. This only
 * names the type, so that what is written in `wire` is checked against it.
 */
export function of<T>(wire: Wire<T>): Wire<T> {
  return wire;
}

/** The length of a text or a sequence, which goes before it. */
export function writeLength(writer: Writer, length: number): undefined {
  if (length > 0xFFFF_FFFF) {
    throw new Error(`a length of ${length} is too long to cross to an island`);
  }
  writeU32(writer, length);
}

const encoder = new TextEncoder();

/** A `str`. */
export const text: Wire<string> = {
  encode(writer, value) {
    // Text in a Rust program is Unicode, and this is not text one can be handed.
    if (!value.isWellFormed()) {
      throw new Error(
        "a string with half of a surrogate pair is not text an island can read",
      );
    }
    const bytes = encoder.encode(value);
    writeLength(writer, bytes.length);
    writeBytes(writer, bytes);
  },
  decode(reader) {
    const length = readU32(reader);
    const start = take(reader, length);
    return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(
      reader.bytes.subarray(start, start + length),
    );
  },
};

function encodeText(writer: Writer, value: string): number {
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
  const length = readU32(reader);
  const start = take(reader, length);
  return new TextDecoder("utf-8", { fatal: true, ignoreBOM: true }).decode(
    reader.bytes.subarray(start, start + length),
  );
}

/** An owned `String` held as JavaScript text. */
export const string: Wire<string> = {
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

/** A value of no bytes. */
export const unit: Wire<undefined> = {
  encode() { return; },
  decode: () => undefined,
};

/** What a set's map holds for each of its elements, which crosses as nothing. */
export const present: Wire<true> = {
  encode() { return; },
  decode: () => true,
};

/** A slice. */
export function vec<T, Input = T>(element: Wire<T, Input>): Wire<T[], Slice<Input>> {
  return {
    ...elementParts(element),
    encode(writer, value) {
      writeLength(writer, value.length);
      for (const item of value) element.encode(writer, item);
    },
    decode(reader) {
      const length = readU32(reader);
      const value: T[] = [];
      for (let index = 0; index < length; index += 1) {
        value.push(element.decode(reader));
      }
      return value;
    },
  };
}

const U64_MAX = (1n << 64n) - 1n;

/**
 * An owned `Vec<T>`: its elements, then its capacity and the layout of its elements, which its
 * growth reads. A vector made where nothing handed its layout keeps no cap, and crosses as one
 * of no more room than it holds and no layout, an alignment of 0, which no type has.
 */
export function ownedVec<T>(element: Wire<T>): Wire<T[]> {
  return {
    ...elementParts(element),
    encode(writer, value) {
      writeLength(writer, value.length);
      for (const item of value) element.encode(writer, item);
      const buffer = bufferOf(value);
      if (buffer === undefined) {
        writeU64(writer, BigInt(value.length));
        writeU64(writer, 0n);
        writeU64(writer, 0n);
        return;
      }
      writeU64(writer, buffer.layout.size === 0 ? U64_MAX : BigInt(buffer.cap));
      writeU64(writer, BigInt(buffer.layout.size));
      writeU64(writer, BigInt(buffer.layout.align));
    },
    decode(reader) {
      const length = readU32(reader);
      const value: T[] = [];
      for (let index = 0; index < length; index += 1) {
        value.push(element.decode(reader));
      }
      const cap = readU64(reader);
      const layout: RustLayout = {
        size: Number(readU64(reader)),
        align: Number(readU64(reader)),
      };
      return layout.align === 0 ? value : made(value, layout, cap);
    },
  };
}

/** An array of `length` elements, which is no part of its bytes. */
export function array<T, Input = T>(element: Wire<T, Input>, length: number): Wire<T[], Slice<Input>> {
  return {
    ...elementParts(element),
    encode(writer, value) {
      if (value.length !== length) {
        throw new Error(
          `an array of ${value.length} elements crosses where one of ${length} does`,
        );
      }
      for (const item of value) element.encode(writer, item);
    },
    decode(reader) {
      const value: T[] = [];
      for (let index = 0; index < length; index += 1) {
        value.push(element.decode(reader));
      }
      return value;
    },
  };
}

export function option<T, Input = T>(payload: Wire<T, Input>): Wire<Option<T>, Option<Input>> {
  return {
    ...optionParts(payload),
    encode(writer, value) {
      if (value === null) {
        writeU8(writer, 0);
        return;
      }
      writeU8(writer, 1);
      payload.encode(writer, unwrapSome<Input>(value));
    },
    decode(reader) {
      const tag = readU8(reader);
      if (tag === 0) return null;
      if (tag === 1) return some(payload.decode(reader));
      throw new Error(
        `the byte ${tag} of the island's answer names no case of an Option`,
      );
    },
  };
}

export function result<T, E, ValueInput = T, ErrorInput = E>(
  value: Wire<T, ValueInput>,
  error: Wire<E, ErrorInput>,
): Wire<Result<T, E>, Result<ValueInput, ErrorInput>> {
  return {
    ...resultParts(value, error),
    encode(writer, outcome) {
      if (outcome.ok) {
        writeU8(writer, 0);
        value.encode(writer, outcome.value);
        return;
      }
      writeU8(writer, 1);
      error.encode(writer, outcome.error);
    },
    decode(reader) {
      const tag = readU8(reader);
      if (tag === 0) return ok(value.decode(reader));
      if (tag === 1) return err(error.decode(reader));
      throw new Error(
        `the byte ${tag} of the island's answer names no case of a Result`,
      );
    },
  };
}

/** An enum whose variants have no fields: its name in the program, its number on the way. */
export function names<T extends string>(variants: readonly T[]): Wire<T> {
  return {
    encode(writer, value) {
      const index = variants.indexOf(value);
      if (index < 0) {
        throw new Error(
          `\`${value}\` is no variant of the enum that crosses here`,
        );
      }
      writeVariant(writer, index);
    },
    decode(reader) {
      const index = readVariant(reader);
      const name = variants[index];
      if (name === undefined) {
        throw new Error(
          `the island's answer names variant ${index} of an enum that has ${variants.length}`,
        );
      }
      return name;
    },
  };
}

/** The value of an enum, read by whatever reads the variant the bytes name. */
export function variant<T>(
  reader: Reader,
  variants: readonly ((reader: Reader) => T)[],
): T {
  const index = readVariant(reader);
  const read = variants[index];
  if (read === undefined) {
    throw new Error(
      `the island's answer names variant ${index} of an enum that has ${variants.length}`,
    );
  }
  return read(reader);
}

/** The number of an enum's variant, which goes before the variant's fields. */
export function writeVariant(writer: Writer, index: number): undefined {
  writeU32(writer, index);
}

export function readVariant(reader: Reader): number {
  return readU32(reader);
}
