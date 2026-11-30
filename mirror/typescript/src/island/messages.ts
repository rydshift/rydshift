// The codecs of what only a worker's messages carry: the program's own values on both sides, so
// each is read back as the value it was written from, down to what the runtime keeps beside it
// (a buffer's room, a table's buckets, a cell's borrows), and calls none of the program's code.

import type { Cow } from "../borrow/cow.ts";
import { Reverse } from "../cmp/cmp.ts";
import { built } from "../collections/btree-map/building.ts";
import type { BTreeMap } from "../collections/btree-map/btree-map.ts";
import { BTreeSet } from "../collections/btree-set/btree-set.ts";
import { BinaryHeap } from "../collections/binary-heap/binary-heap.ts";
import { HashMap } from "../collections/hash-map/hash-map.ts";
import type { Group } from "../collections/hash-map/raw/group.ts";
import { readStore, writeStore } from "../collections/hash-map/store/copy.ts";
import { HashSet } from "../collections/hash-set/hash-set.ts";
import { elements, ringOf, type VecDeque, zeroSized } from "../collections/vec-deque/vec-deque.ts";
import { LinkedList, pushBack as pushBackLinkedList } from "../collections/linked-list/linked-list.ts";
import { bufferOf, made } from "../vec/capacity.ts";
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
  ownedVec,
  type Reader,
  readU32,
  readU64,
  readU8,
  readVariant,
  type Wire,
  type Writer,
  writeLength,
  writeU32,
  writeU64,
  writeU8,
  writeVariant,
} from "./wire.ts";

/**
 * What a collection whose keys have no impl of a trait is handed for it: it was never given a
 * key, so nothing asks it.
 */
function unasked(trait: string): never {
  throw new Error(`a collection asked for the ${trait} of keys that have none, and it holds no key`);
}

function unhashed<K>(): Hash<K> {
  return { hash: () => unasked("Hash") };
}

function unequal<K>(): PartialEq<K> {
  return { eq: () => unasked("PartialEq") };
}

function unordered<K>(): Ord<K> {
  return { cmp: () => unasked("Ord") };
}

function uncompared<K>(): PartialOrd<K> {
  return { partialCmp: () => unasked("PartialOrd") };
}

function unbuilt<S>(): BuildHasher<S> {
  return { buildHasher: () => unasked("BuildHasher") };
}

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

export function codecOf<T>(
  wire: Wire<T>,
  hash: Hash<T> | undefined,
  eq: PartialEq<T> | undefined,
  ord: Ord<T> | undefined,
  partialOrd: PartialOrd<T> | undefined,
  build: BuildHasher<T> | undefined,
): MessageCodec<T> {
  return { wire, hash, eq, ord, partialOrd, build };
}

/** A `VecDeque<T>`: its elements in order and its buffer, as a vector's, and where they begin in
 * it, which the deque keeps across the copy as a move keeps it. */
export function vecDeque<T>(element: Wire<T>): Wire<VecDeque<T>> {
  const values = ownedVec(element);
  return {
    encode(writer, deque) {
      values.encode(writer, intoBuffer(deque));
      writeU64(writer, zeroSized(deque) ? deque.zeroHead : BigInt(deque.head));
    },
    decode(reader) {
      const held = values.decode(reader);
      const head = readU64(reader);
      const deque = ringOf(held, 0, bufferOf(held));
      if (zeroSized(deque)) {
        deque.zeroHead = head;
        return deque;
      }
      return ringOf(held, Number(head), bufferOf(held));
    },
  };
}

/** A `LinkedList<T>`: its length, then its elements front to back. */
export function linkedList<T>(element: Wire<T>): Wire<LinkedList<T>> {
  return {
    encode(writer, list) {
      writeLength(writer, list.len);
      for (const value of list) element.encode(writer, value);
    },
    decode(reader) {
      const list = new LinkedList<T>();
      const length = readU32(reader);
      for (let index = 0; index < length; index += 1) pushBackLinkedList(list, element.decode(reader));
      return list;
    },
  };
}

/** The deque's elements in order, in an array that holds its buffer. */
function intoBuffer<T>(deque: VecDeque<T>): T[] {
  const held = elements(deque);
  return deque.buffer === undefined ? held : made(held, deque.buffer.layout, deque.buffer.cap);
}

/** A `BinaryHeap<T>`: its vector, in the order of the heap, which needs no comparison to keep. */
export function binaryHeap<T>(element: Wire<T>, order: PartialOrd<T> | undefined): Wire<BinaryHeap<T>> {
  const values = ownedVec(element);
  return {
    encode(writer, heap) {
      values.encode(writer, heap.values);
    },
    decode(reader) {
      const heap = new BinaryHeap(order ?? uncompared<T>());
      heap.values = values.decode(reader);
      return heap;
    },
  };
}

/** A `HashMap<K, V, S>`: what builds its hashers, then its table, bucket by bucket. */
export function copiedHashMap<K, V, S>(
  key: Wire<K>,
  value: Wire<V>,
  state: Wire<S>,
  keyHash: Hash<K> | undefined,
  keyEq: PartialEq<K> | undefined,
  build: BuildHasher<S> | undefined,
  group: Group,
): Wire<HashMap<K, V, S>> {
  const entry = {
    write(writer: Writer, entryKey: K, entryValue: V): undefined {
      key.encode(writer, entryKey);
      value.encode(writer, entryValue);
    },
    read(reader: Reader): { key: K; value: V } {
      const readKey = key.decode(reader);
      return { key: readKey, value: value.decode(reader) };
    },
  };
  return {
    encode(writer, map) {
      state.encode(writer, map.state);
      writeStore(writer, map.store, entry);
    },
    decode(reader) {
      const kept = state.decode(reader);
      const store = readStore(reader, group, entry);
      return new HashMap(keyHash ?? unhashed<K>(), keyEq ?? unequal<K>(), kept, build ?? unbuilt<S>(), store);
    },
  };
}

/** What a set's map holds for each of its elements. */
const present: Wire<true> = {
  encode() {},
  decode: () => true,
};

/** A `HashSet<T, S>`: the map of its elements. */
export function copiedHashSet<T, S>(
  element: Wire<T>,
  state: Wire<S>,
  hash: Hash<T> | undefined,
  eq: PartialEq<T> | undefined,
  build: BuildHasher<S> | undefined,
  group: Group,
): Wire<HashSet<T, S>> {
  const map = copiedHashMap(element, present, state, hash, eq, build, group);
  return {
    encode(writer, set) {
      map.encode(writer, set.map);
    },
    decode: (reader) => new HashSet(map.decode(reader)),
  };
}

function writePairs<K, V>(writer: Writer, tree: BTreeMap<K, V>, key: Wire<K>, value: Wire<V>): undefined {
  writeLength(writer, tree.length);
  for (const [entryKey, entryValue] of tree) {
    key.encode(writer, entryKey);
    value.encode(writer, entryValue);
  }
}

function readPairs<K, V>(reader: Reader, key: Wire<K>, value: Wire<V>): [K, V][] {
  const length = readU32(reader);
  const pairs: [K, V][] = [];
  for (let index = 0; index < length; index += 1) {
    const readKey = key.decode(reader);
    pairs.push([readKey, value.decode(reader)]);
  }
  return pairs;
}

/** A `BTreeMap<K, V>`: its entries in order, built into a tree as Rust's builds a sorted one. */
export function btreeMap<K, V>(key: Wire<K>, value: Wire<V>, keyOrd: Ord<K> | undefined): Wire<BTreeMap<K, V>> {
  return {
    encode(writer, tree) {
      writePairs(writer, tree, key, value);
    },
    decode: (reader) => built(keyOrd ?? unordered<K>(), readPairs(reader, key, value)),
  };
}

/** A `BTreeSet<T>`: the map of its elements. */
export function btreeSet<T>(element: Wire<T>, ord: Ord<T> | undefined): Wire<BTreeSet<T>> {
  const order = ord ?? unordered<T>();
  return {
    encode(writer, set) {
      writePairs(writer, set.map, element, present);
    },
    decode: (reader) => new BTreeSet(built(order, readPairs(reader, element, present)), order),
  };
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
  encode() {},
  decode: () => new BuildHasherDefault(),
};

/** A `RangeFull`, which holds nothing. */
export const rangeFull: Wire<RangeFull> = {
  encode() {},
  decode: () => newRangeFull(),
};

/** A `Range<T>`: its ends, made a range as the program makes one of its type. */
export function range<T>(element: Wire<T>, make: (start: T, end: T) => Range<T>): Wire<Range<T>> {
  return {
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
    encode(writer, value) {
      element.encode(writer, value.start);
    },
    decode: (reader) => make(element.decode(reader)),
  };
}

/** A `RangeTo<T>`: its end. */
export function rangeTo<T>(element: Wire<T>): Wire<RangeTo<T>> {
  return {
    encode(writer, value) {
      element.encode(writer, value.end);
    },
    decode: (reader) => newRangeTo(element.decode(reader)),
  };
}

/** A `RangeToInclusive<T>`: its end. */
export function rangeToInclusive<T>(element: Wire<T>): Wire<RangeToInclusive<T>> {
  return {
    encode(writer, value) {
      element.encode(writer, value.end);
    },
    decode: (reader) => newRangeToInclusive(element.decode(reader)),
  };
}

/** A `Bound<T>`: the number of its case, then its value. */
export function bound<T>(element: Wire<T>): Wire<Bound<T>> {
  return {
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
