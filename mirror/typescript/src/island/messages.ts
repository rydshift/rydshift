// The codecs of what a worker's messages carry beyond collections: the program's own values on
// both sides, so each is read back as the value it was written from, down to what the runtime
// keeps beside it, as a cell's borrows, and calls none of the program's code.

import { keyedParts, variantParts } from "./parts.ts";
import type { Cow } from "../borrow/cow.ts";
import { Reverse } from "../cmp/cmp.ts";
import { Cell, RefCell } from "../cell/cell.ts";
import { fromOnce, type Kind, LazyCell, newOnce, OnceCell } from "../cell/once.ts";
import type { BuildHasher } from "../hash/build.ts";
import { BuildHasherDefault } from "../hash/build.ts";
import { RandomState } from "../hash/random.ts";
import type { Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Bound } from "../ops/bound.ts";
import type { Range, RangeFrom, RangeFull, RangeInclusive, RangeTo, RangeToInclusive } from "../ops/range-types.ts";
import { RangeInclusiveImpl } from "../ops/range.ts";
import { newRangeFull, newRangeTo, newRangeToInclusive } from "../ops/range_records.ts";
import { Duration } from "../time/duration.ts";
import {
  readU32,
  readU64,
  readU8,
  readVariant,
  type Wire,
  writeU32,
  writeU64,
  writeU8,
  writeVariant,
} from "./wire.ts";

/**
 * The codec of a type generic code is handed for a worker's messages, with the records of it a
 * collection keyed by it keeps, where it has them.
 */
export interface MessageCodec<T> {
  readonly wire: Wire<T>;
  readonly hash: Hash<T> | undefined;
  readonly eq: PartialEq<T> | undefined;
  readonly ord: Ord<T> | undefined;
  readonly partialOrd: PartialOrd<T> | undefined;
  readonly build: BuildHasher<T> | undefined;
}

/** The codec of what `wire` decodes, whose records may be of a type it is one of. */
export function codecOf<T>(
  wire: Wire<T>,
  hash: Hash<NoInfer<T>> | undefined,
  eq: PartialEq<NoInfer<T>> | undefined,
  ord: Ord<NoInfer<T>> | undefined,
  partialOrd: PartialOrd<NoInfer<T>> | undefined,
  build: BuildHasher<NoInfer<T>> | undefined,
): MessageCodec<T> {
  return { wire, hash, eq, ord, partialOrd, build };
}

/** A `Cell<T>`: its value. */
export function cell<T>(held: Wire<T>): Wire<Cell<T>> {
  return {
    encode(writer, value) {
      held.encode(writer, value.value);
    },
    decode: (reader) => new Cell(held.decode(reader)),
  };
}

/** A `OnceCell<T>` or a `OnceLock<T>`: whether it holds a value, and the value. */
function once<T>(held: Wire<T>, kind: Kind): Wire<OnceCell<T>> {
  return {
    encode(writer, value) {
      writeU8(writer, value.slot.full ? 1 : 0);
      if (value.slot.full) held.encode(writer, value.slot.value);
    },
    decode: (reader) => (readU8(reader) === 1 ? fromOnce(held.decode(reader), kind) : newOnce(kind)),
  };
}

export function onceCell<T>(held: Wire<T>): Wire<OnceCell<T>> {
  return once(held, "cell");
}

export function onceLock<T>(held: Wire<T>): Wire<OnceCell<T>> {
  return once(held, "lock");
}

/**
 * A `LazyCell<T, F>` or a `LazyLock<T, F>`: the function that makes its value while it has not,
 * the value once made, or that the function panicked.
 */
function lazy<T>(held: Wire<T>, make: Wire<() => T>, kind: Kind): Wire<LazyCell<T>> {
	return {
		encode(writer, value) {
			const state = value.state;
			if (state.tag === "uninit") {
				writeU8(writer, 0);
				make.encode(writer, state.make);
			} else if (state.tag === "init") {
				writeU8(writer, 1);
				held.encode(writer, state.value);
			} else {
				writeU8(writer, 2);
			}
		},
		decode(reader) {
			const tag = readU8(reader);
			if (tag === 0) return new LazyCell<T>({ tag: "uninit", make: make.decode(reader) }, kind);
			if (tag === 1) return new LazyCell<T>({ tag: "init", value: held.decode(reader) }, kind);
			return new LazyCell<T>({ tag: "poisoned" }, kind);
		},
	};
}

export function lazyCell<T>(held: Wire<T>, make: Wire<() => T>): Wire<LazyCell<T>> {
	return lazy(held, make, "cell");
}

export function lazyLock<T>(held: Wire<T>, make: Wire<() => T>): Wire<LazyCell<T>> {
	return lazy(held, make, "lock");
}

/** A `RefCell<T>`: its borrows, as its bytes count them, and its value. */
export function refCell<T>(held: Wire<T>): Wire<RefCell<T>> {
  return {
    encode(writer, value) {
      writeU32(writer, value.sharedBorrows);
      writeU8(writer, value.mutableBorrowed ? 1 : 0);
      held.encode(writer, value.value);
    },
    decode(reader) {
      const sharedBorrows = readU32(reader);
      const mutableBorrowed = readU8(reader) === 1;
      const value = new RefCell(held.decode(reader));
      value.sharedBorrows = sharedBorrows;
      value.mutableBorrowed = mutableBorrowed;
      return value;
    },
  };
}

/** A `Reverse<T>`: its value. */
export function reverse<T>(held: Wire<T>): Wire<Reverse<T>> {
  return {
    ...keyedParts([["0", held]]),
    encode(writer, value) {
      held.encode(writer, value[0]);
    },
    decode: (reader) => new Reverse(held.decode(reader)),
  };
}

/** A `Duration`: its seconds and its nanoseconds. */
export const duration: Wire<Duration> = {
  encode(writer, value) {
    writeU64(writer, value.secs);
    writeU32(writer, value.nanos);
  },
  decode(reader) {
    const secs = readU64(reader);
    return new Duration(secs, readU32(reader));
  },
};

/** A `RandomState`: its keys. */
export const randomState: Wire<RandomState> = {
  encode(writer, value) {
    writeU64(writer, value.k0);
    writeU64(writer, value.k1);
  },
  decode(reader) {
    const k0 = readU64(reader);
    return new RandomState(k0, readU64(reader));
  },
};

/** A `BuildHasherDefault<H>`, which holds nothing. */
export const buildHasherDefault: Wire<BuildHasherDefault> = {
  encode() { return; },
  decode: () => new BuildHasherDefault(),
};

/** A `RangeFull`, which holds nothing. */
export const rangeFull: Wire<RangeFull> = {
  encode() { return; },
  decode: () => newRangeFull(),
};

/** A `Range<T>`: its ends, made a range as the program makes one of its type. */
export function range<T>(element: Wire<T>, make: (start: T, end: T) => Range<T>): Wire<Range<T>> {
  return {
    ...keyedParts([["start", element], ["end", element]]),
    encode(writer, value) {
      element.encode(writer, value.start);
      element.encode(writer, value.end);
    },
    decode(reader) {
      const start = element.decode(reader);
      return make(start, element.decode(reader));
    },
  };
}

/** A `RangeInclusive<T>`: its ends and whether it is exhausted. */
export function rangeInclusive<T>(
  element: Wire<T>,
  make: (start: T, end: T) => RangeInclusive<T>,
): Wire<RangeInclusive<T>> {
  return {
    ...keyedParts([["start", element], ["end", element]]),
    encode(writer, value) {
      element.encode(writer, value.start);
      element.encode(writer, value.end);
      writeU8(writer, value.exhausted ? 1 : 0);
    },
    decode(reader) {
      const start = element.decode(reader);
      const made = make(start, element.decode(reader));
      if (readU8(reader) === 0) return made;
      if (!(made instanceof RangeInclusiveImpl)) throw new Error("an inclusive range of the runtime's has no exhausted copy");
      return made.exhaustedCopy();
    },
  };
}

/** A `RangeFrom<T>`: its start. */
export function rangeFrom<T>(element: Wire<T>, make: (start: T) => RangeFrom<T>): Wire<RangeFrom<T>> {
  return {
    ...keyedParts([["start", element]]),
    encode(writer, value) {
      element.encode(writer, value.start);
    },
    decode: (reader) => make(element.decode(reader)),
  };
}

/** A `RangeTo<T>`: its end. */
export function rangeTo<T>(element: Wire<T>): Wire<RangeTo<T>> {
  return {
    ...keyedParts([["end", element]]),
    encode(writer, value) {
      element.encode(writer, value.end);
    },
    decode: (reader) => newRangeTo(element.decode(reader)),
  };
}

/** A `RangeToInclusive<T>`: its end. */
export function rangeToInclusive<T>(element: Wire<T>): Wire<RangeToInclusive<T>> {
  return {
    ...keyedParts([["end", element]]),
    encode(writer, value) {
      element.encode(writer, value.end);
    },
    decode: (reader) => newRangeToInclusive(element.decode(reader)),
  };
}

/** A `Bound<T>`: the number of its case, then its value. */
export function bound<T>(element: Wire<T>): Wire<Bound<T>> {
  return {
    ...variantParts({ Included: [["0", element]], Excluded: [["0", element]], Unbounded: [] }),
    encode(writer, value) {
      if (value.tag === "Included") {
        writeVariant(writer, 0);
        element.encode(writer, value[0]);
      } else if (value.tag === "Excluded") {
        writeVariant(writer, 1);
        element.encode(writer, value[0]);
      } else {
        writeVariant(writer, 2);
      }
    },
    decode(reader) {
      const variant = readVariant(reader);
      if (variant === 0) return { tag: "Included", 0: element.decode(reader) };
      if (variant === 1) return { tag: "Excluded", 0: element.decode(reader) };
      if (variant === 2) return { tag: "Unbounded" };
      throw new Error(`variant ${variant} names no case of a Bound`);
    },
  };
}

/** A `Cow<B>`: borrowed or owned, then what it borrows or owns. */
export function cow<B, O>(borrowed: Wire<B>, owned: Wire<O>): Wire<Cow<B, O>> {
  return {
    encode(writer, value) {
      if (value.tag === "Borrowed") {
        writeVariant(writer, 0);
        borrowed.encode(writer, value[0]);
      } else {
        writeVariant(writer, 1);
        owned.encode(writer, value[0]);
      }
    },
    decode(reader) {
      const variant = readVariant(reader);
      if (variant === 0) return { tag: "Borrowed", 0: borrowed.decode(reader) };
      if (variant === 1) return { tag: "Owned", 0: owned.decode(reader) };
      throw new Error(`variant ${variant} names no case of a Cow`);
    },
  };
}
