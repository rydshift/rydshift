// The codecs of the standard library's values a worker's message carries beside its collections:
// locks, errors, times, addresses and the rest, each read back as the value it was written from.

import { BorrowError, BorrowMutError } from "../cell/cell.ts";
import { CaseMapping } from "../char/case.ts";
import { CharTryFromError, ParseCharError, TryFromCharError } from "../char/convert.ts";
import { ParseBoolError } from "../bool/bool.ts";
import type { Poll } from "../future/future.ts";
import { DefaultHasher } from "../hash/sip.ts";
import { Location } from "../lang/location.ts";
import { Discriminant } from "../mem/discriminant/discriminant.ts";
import { AssertUnwindSafe } from "../lang/unwind.ts";
import { ParseFloatError, type ParseFloatErrorKind } from "../num/float/parse.ts";
import { ParseIntError, type ParseIntErrorKind, TryFromIntError, type TryFromIntErrorKind } from "../num/integer/errors.ts";
import {
  I128,
  I128Number,
  I16,
  I32,
  I64,
  I64Number,
  I8,
  Isize,
  IsizeNumber,
  IsizeWide,
  U128,
  U128Number,
  U16,
  U32,
  U64,
  U64Number,
  U8,
  Usize,
  UsizeNumber,
  UsizeWide,
} from "../num/integer/index.ts";
import { exactSize, layoutSize, type RustLayout } from "../slice/sort/rust-layout.ts";
import { TryFromSliceError } from "../slice/try-from-slice-error.ts";
import { FromUtf8Error, Utf8Error } from "../str/utf8-error.ts";
import { DecodeUtf16Error } from "../str/utf16.ts";
import { Utf8Chunk } from "../str/lossy.ts";
import type { AtomicCell } from "../sync/atomic/atomic.ts";
import type { TryLockError } from "../sync/sync.ts";
import { Mutex, PoisonError, RwLock } from "../sync/sync.ts";
import { AccessError } from "../thread/local.ts";
import { TryReserveError } from "../collections/try-reserve-error/try-reserve-error.ts";
import { Instant, SystemTime, SystemTimeError } from "../time/points.ts";
import { u128, u16, u32, u8 } from "./codec.ts";
import { duration } from "./messages.ts";
import {
	names,
	option,
	type Reader,
	readU32,
	readU64,
	readU8,
	readVariant,
	type Wire,
	type Writer,
	writeU32,
	writeU64,
	writeU8,
	writeVariant,
} from "./wire.ts";
import { ownedVec, vec } from "./runs.ts";
import { text } from "./text-wire.ts";

/** A signed integer of any width, as its sign and the bytes of its magnitude. */
function writeWide(writer: Writer, value: bigint): undefined {
  writeU8(writer, value < 0n ? 1 : 0);
  let magnitude = value < 0n ? -value : value;
  const words: bigint[] = [];
  do {
    words.push(BigInt.asUintN(64, magnitude));
    magnitude >>= 64n;
  } while (magnitude > 0n);
  writeU32(writer, words.length);
  for (const word of words) writeU64(writer, word);
}

function readWide(reader: Reader): bigint {
  const negative = readU8(reader) === 1;
  const count = readU32(reader);
  let magnitude = 0n;
  for (let index = 0; index < count; index += 1) magnitude |= readU64(reader) << BigInt(64 * index);
  return negative ? -magnitude : magnitude;
}

function flag(writer: Writer, value: boolean): undefined {
  writeU8(writer, value ? 1 : 0);
}

function flagged(reader: Reader): boolean {
  return readU8(reader) === 1;
}

/** A value made anew on the other side, which holds nothing of its own. */
function made<T>(make: () => T): Wire<T> {
  return { encode() { return; }, decode: make };
}

/** A value that cannot be made, which no message ever holds. */
export const never: Wire<never> = {
  encode() {
    throw new Error("a value of a type that has none crossed in a message");
  },
  decode() {
    throw new Error("a message holds a value of a type that has none");
  },
};

/** A `Mutex<T>`: whether it is locked and poisoned, then its value. */
export function mutex<T>(held: Wire<T>): Wire<Mutex<T>> {
  return {
    encode(writer, value) {
      flag(writer, value.locked);
      flag(writer, value.poisoned);
      held.encode(writer, value.value);
    },
    decode(reader) {
      const locked = flagged(reader);
      const poisoned = flagged(reader);
      const lock = new Mutex(held.decode(reader));
      lock.locked = locked;
      lock.poisoned = poisoned;
      return lock;
    },
  };
}

/** A `RwLock<T>`: its readers, whether it is written and poisoned, then its value. */
export function rwLock<T>(held: Wire<T>): Wire<RwLock<T>> {
  return {
    encode(writer, value) {
      writeU32(writer, value.readers);
      flag(writer, value.writing);
      flag(writer, value.poisoned);
      held.encode(writer, value.value);
    },
    decode(reader) {
      const readers = readU32(reader);
      const writing = flagged(reader);
      const poisoned = flagged(reader);
      const lock = new RwLock(held.decode(reader));
      lock.readers = readers;
      lock.writing = writing;
      lock.poisoned = poisoned;
      return lock;
    },
  };
}

export function poisonError<T>(held: Wire<T>): Wire<PoisonError<T>> {
  return {
    encode(writer, value) {
      held.encode(writer, value.value);
    },
    decode: (reader) => new PoisonError(held.decode(reader)),
  };
}

export function tryLockError<T>(held: Wire<T>): Wire<TryLockError<T>> {
  const poisoned = poisonError(held);
  return {
    encode(writer, value) {
      if (value.tag === "Poisoned") {
        writeVariant(writer, 0);
        poisoned.encode(writer, value[0]);
      } else {
        writeVariant(writer, 1);
      }
    },
    decode(reader) {
      const variant = readVariant(reader);
      if (variant === 0) return { tag: "Poisoned", 0: poisoned.decode(reader) };
      if (variant === 1) return { tag: "WouldBlock" };
      throw new Error(`variant ${variant} names no case of a TryLockError`);
    },
  };
}

/** Where this side's clock starts, in nanoseconds since the epoch, to the microsecond it is read to. */
function origin(): bigint {
  return BigInt(Math.round(performance.timeOrigin * 1000)) * 1000n;
}

/** An `Instant`: the time it names, which each side's clock counts from where it started. */
export const instant: Wire<Instant> = {
  encode(writer, value) {
    writeWide(writer, value.ticks + origin());
  },
  decode: (reader) => new Instant(readWide(reader) - origin()),
};

export const systemTime: Wire<SystemTime> = {
  encode(writer, value) {
    writeWide(writer, value.unixNanos);
  },
  decode: (reader) => new SystemTime(readWide(reader)),
};

export const systemTimeError: Wire<SystemTimeError> = {
  encode(writer, value) {
    duration.encode(writer, value.difference);
  },
  decode: (reader) => new SystemTimeError(duration.decode(reader)),
};

/** A `DefaultHasher`: its keys, its state and what it has taken. */
export const defaultHasher: Wire<DefaultHasher> = {
  encode(writer, value) {
    for (const word of [value.k0, value.k1, value.state.v0, value.state.v1, value.state.v2, value.state.v3, value.tail]) {
      writeU64(writer, word);
    }
    writeU64(writer, BigInt(value.length));
    writeU32(writer, value.waiting);
  },
  decode(reader) {
    const hasher = new DefaultHasher();
    hasher.k0 = readU64(reader);
    hasher.k1 = readU64(reader);
    hasher.state = { v0: readU64(reader), v1: readU64(reader), v2: readU64(reader), v3: readU64(reader) };
    hasher.tail = readU64(reader);
    hasher.length = Number(readU64(reader));
    hasher.waiting = readU32(reader);
    return hasher;
  },
};

export const borrowError: Wire<BorrowError> = made(() => new BorrowError());
export const borrowMutError: Wire<BorrowMutError> = made(() => new BorrowMutError());
export const accessError: Wire<AccessError> = made(() => new AccessError());
/** A `TryReserveError`, whose one kind the runtime reports is a capacity overflow. */
export const tryReserveError: Wire<TryReserveError> = made(() => new TryReserveError());
export const tryFromCharError: Wire<TryFromCharError> = made(() => new TryFromCharError());
export const charTryFromError: Wire<CharTryFromError> = made(() => new CharTryFromError());
export const tryFromSliceError: Wire<TryFromSliceError> = made(() => new TryFromSliceError());
export const parseBoolError: Wire<ParseBoolError> = made(() => new ParseBoolError());

const parseIntKinds = names<ParseIntErrorKind>(["Empty", "InvalidDigit", "PosOverflow", "NegOverflow", "Zero"]);
const tryFromIntKinds = names<TryFromIntErrorKind>(["PosOverflow", "NegOverflow", "Zero"]);
const parseFloatKinds = names<ParseFloatErrorKind>(["Empty", "Invalid"]);
const parseCharKinds = names<"EmptyString" | "TooManyChars">(["EmptyString", "TooManyChars"]);

export const parseIntError: Wire<ParseIntError> = {
  encode(writer, value) {
    parseIntKinds.encode(writer, value.kind);
  },
  decode: (reader) => new ParseIntError(parseIntKinds.decode(reader)),
};

export const tryFromIntError: Wire<TryFromIntError> = {
  encode(writer, value) {
    tryFromIntKinds.encode(writer, value.kind);
  },
  decode: (reader) => new TryFromIntError(tryFromIntKinds.decode(reader)),
};

export const parseFloatError: Wire<ParseFloatError> = {
  encode(writer, value) {
    parseFloatKinds.encode(writer, value.kind);
  },
  decode: (reader) => new ParseFloatError(parseFloatKinds.decode(reader)),
};

export const parseCharError: Wire<ParseCharError> = {
  encode(writer, value) {
    parseCharKinds.encode(writer, value.kind);
  },
  decode: (reader) => new ParseCharError(parseCharKinds.decode(reader)),
};

/** A `DecodeUtf16Error`: the surrogate no other pairs with. */
export const decodeUtf16Error: Wire<DecodeUtf16Error> = {
  encode(writer, value) {
    u16.encode(writer, value.code);
  },
  decode: (reader) => new DecodeUtf16Error(u16.decode(reader)),
};

const invalidBytes = vec(u8);

/** A `Utf8Chunk`: its valid text, then its invalid bytes. */
export const utf8Chunk: Wire<Utf8Chunk> = {
  encode(writer, value) {
    text.encode(writer, value.valid);
    invalidBytes.encode(writer, value.invalid);
  },
  decode(reader) {
    const valid = text.decode(reader);
    return new Utf8Chunk(valid, invalidBytes.decode(reader));
  },
};

const errorLength = option(u8);

export const utf8Error: Wire<Utf8Error> = {
  encode(writer, value) {
    writeU64(writer, BigInt(value.validUpTo));
    errorLength.encode(writer, value.errorLen);
  },
  decode(reader) {
    const validUpTo = Number(readU64(reader));
    return new Utf8Error(validUpTo, errorLength.decode(reader));
  },
};

const errorBytes = ownedVec(u8);

export const fromUtf8Error: Wire<FromUtf8Error> = {
  encode(writer, value) {
    errorBytes.encode(writer, value.bytes);
    utf8Error.encode(writer, value.error);
  },
  decode(reader) {
    const bytes = errorBytes.decode(reader);
    return new FromUtf8Error(bytes, utf8Error.decode(reader));
  },
};

export function poll<T>(held: Wire<T>): Wire<Poll<T>> {
  return {
    encode(writer, value) {
      if (value.tag === "Ready") {
        writeVariant(writer, 0);
        held.encode(writer, value[0]);
      } else {
        writeVariant(writer, 1);
      }
    },
    decode(reader) {
      const variant = readVariant(reader);
      if (variant === 0) return { tag: "Ready", 0: held.decode(reader) };
      if (variant === 1) return { tag: "Pending" };
      throw new Error(`variant ${variant} names no case of a Poll`);
    },
  };
}

/** An atomic: its value, made an atomic of its type as the program makes one. */
export function atomic<T>(held: Wire<T>, make: (value: T) => AtomicCell<T>): Wire<AtomicCell<T>> {
  return {
    encode(writer, value) {
      held.encode(writer, value.value);
    },
    decode: (reader) => make(held.decode(reader)),
  };
}

export function assertUnwindSafe<T>(held: Wire<T>): Wire<AssertUnwindSafe<T>> {
  return {
    encode(writer, value) {
      held.encode(writer, value[0]);
    },
    decode: (reader) => new AssertUnwindSafe(held.decode(reader)),
  };
}

/** A `ToLowercase` or `ToUppercase`: its characters and how far each end has come. */
export const caseMapping: Wire<CaseMapping> = {
  encode(writer, value) {
    writeU32(writer, value.characters.length);
    for (const character of value.characters) text.encode(writer, character);
    writeU32(writer, value.front);
    writeU32(writer, value.back);
  },
  decode(reader) {
    const count = readU32(reader);
    const characters: string[] = [];
    for (let index = 0; index < count; index += 1) characters.push(text.decode(reader));
    const mapping = new CaseMapping(characters);
    mapping.front = readU32(reader);
    mapping.back = readU32(reader);
    return mapping;
  },
};

/** A `MaybeUninit<T>`: whether it holds a value, and the value it holds. */
export function maybeUninit<T>(held: Wire<T>): Wire<T | undefined> {
  return {
    encode(writer, value) {
      if (value === undefined) {
        writeU8(writer, 0);
        return;
      }
      writeU8(writer, 1);
      held.encode(writer, value);
    },
    decode: (reader) => (readU8(reader) === 0 ? undefined : held.decode(reader)),
  };
}

/** A `TransmuteFrom` assumption: four flags. */
export const assume: Wire<[boolean, boolean, boolean, boolean]> = {
  encode(writer, value) {
    for (const part of value) flag(writer, part);
  },
  decode: (reader) => [flagged(reader), flagged(reader), flagged(reader), flagged(reader)],
};

/** A `Layout`: its size and its alignment, all of it the program reads. */
export const layout: Wire<RustLayout> = {
  encode(writer, value) {
    writeU64(writer, exactSize(value.size));
    writeU64(writer, BigInt(value.align));
  },
  decode(reader) {
    const size = layoutSize(readU64(reader));
    return { size, align: Number(readU64(reader)) };
  },
};

/** A `Location<'static>`: its file, line and column. */
export const location: Wire<Location> = {
  encode(writer, value) {
    text.encode(writer, value.file);
    writeU32(writer, value.line);
    writeU32(writer, value.column);
  },
  decode(reader) {
    const file = text.decode(reader);
    const line = readU32(reader);
    return new Location(file, line, readU32(reader));
  },
};

/** The integers a discriminant is one of, each holding the records a discriminant of it keeps. */
const discriminantIntegers = [
  I8, I16, I32, I64, I64Number, I128, I128Number, Isize, IsizeNumber, IsizeWide,
  U8, U16, U32, U64, U64Number, U128, U128Number, Usize, UsizeNumber, UsizeWide,
];

/** A `mem::Discriminant`: which integer it is, whether that is held as a `bigint`, and its value. */
export const discriminant: Wire<Discriminant> = {
  encode(writer, value) {
    const position = discriminantIntegers.findIndex((integer) => integer.Debug === value.debug);
    if (position < 0) throw new Error("rydshift: a discriminant of none of Rust's integers");
    writeU8(writer, position);
    writeU8(writer, typeof value.value === "bigint" ? 1 : 0);
    writeWide(writer, BigInt(value.value));
  },
  decode(reader) {
    const integer = discriminantIntegers[readU8(reader)];
    if (integer === undefined) throw new Error("rydshift: a discriminant of none of Rust's integers");
    const wide = readU8(reader) === 1;
    const value = readWide(reader);
    return new Discriminant(wide ? value : Number(value), integer.Debug, integer.Hash);
  },
};
