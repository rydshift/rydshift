// The codecs of the library's iterators a worker's message carries: what each has left, with what
// a collect of it reads of where its elements were, as a move of one hands them on; an adapter as
// its source and its own state, made again as its clone is (`iter/clone.ts`).
import { type Lent, ListIter } from "../collections/linked-list/records.ts";
import { enumerate, enumerateWide } from "../iter/adapters.ts";
import {
	type Access,
	ArrayIter,
	ChainIter,
	type DoubleEndedIter,
	type EnumerateIter,
	type Iter,
	Peekable,
	RevIter,
	SkipIter,
	StepByIter,
	TakeIter,
} from "../iter/iter.ts";
import type { Buffer } from "../vec/capacity.ts";
import { panic } from "../lang/panic.ts";
import { of, option, type Reader, readU32, readU64, readU8, type Wire, type Writer, writeLength, writeU64, writeU8 } from "./wire.ts";

/** How a list's iterator lends its elements, by the byte each crosses as, after none. */
const LENTS: readonly Lent[] = ["Iter", "IterMut", "IntoIter"];

/** The ways an iterator reads its elements, by the byte each crosses as. */
const ACCESSES: readonly Access[] = ["sequential", "positional", "coercible"];

const U64_MAX = (1n << 64n) - 1n;

/** A vector's buffer, where there is one: its room and its elements' layout. */
function writeBuffer(writer: Writer, buffer: Buffer | undefined): undefined {
	if (buffer === undefined) {
		writeU8(writer, 0);
		return;
	}
	writeU8(writer, 1);
	writeU64(writer, Number.isFinite(buffer.cap) ? BigInt(buffer.cap) : U64_MAX);
	writeU64(writer, BigInt(buffer.layout.size));
	writeU64(writer, BigInt(buffer.layout.align));
}

function readBuffer(reader: Reader): Buffer | undefined {
	if (readU8(reader) === 0) return undefined;
	const cap = readU64(reader);
	const size = Number(readU64(reader));
	const align = Number(readU64(reader));
	return { cap: cap === U64_MAX ? Number.POSITIVE_INFINITY : Number(cap), layout: { size, align } };
}

/**
 * An iterator that gives up a collection's elements: those it has left, the buffer of the vector
 * or deque it gave them up of, and how it reads them. `dropValue` drops what it still holds.
 */
export function arrayIter<T>(element: Wire<T>, dropValue: ((value: T) => void) | undefined): Wire<ArrayIter<T>> {
	return of<ArrayIter<T>>({
		encode(writer, value) {
			// A list's iterator says how it lends its elements.
			writeU8(writer, value instanceof ListIter ? LENTS.indexOf(value.lent) + 1 : 0);
			const left = value.values.slice(value.front, value.back);
			writeLength(writer, left.length);
			for (const entry of left) element.encode(writer, entry.value);
			writeBuffer(writer, value.buffer);
			writeU8(writer, value.direct ? 1 : 0);
			writeU8(writer, ACCESSES.indexOf(value.reading));
			writeBuffer(writer, value.dequeBuffer);
			writeU64(writer, value.dequeHead);
		},
		decode(reader) {
			const listed = readU8(reader);
			const count = readU32(reader);
			const values: T[] = [];
			for (let index = 0; index < count; index += 1) values.push(element.decode(reader));
			const buffer = readBuffer(reader);
			const direct = readU8(reader) === 1;
			const reading = ACCESSES[readU8(reader)];
			if (reading === undefined) return panic("rydshift: a worker's message holds an iterator that reads its elements in no way there is");
			const lent = listed === 0 ? undefined : LENTS[listed - 1];
			const made = lent === undefined ? new ArrayIter(values, dropValue, reading) : new ListIter(values, lent, dropValue);
			made.buffer = buffer;
			made.direct = direct;
			made.dequeBuffer = readBuffer(reader);
			made.dequeHead = readU64(reader);
			return made;
		},
	});
}

/** A count an adapter holds, which no iterator takes past `usize`. */
function writeCount(writer: Writer, count: number): undefined {
	writeU64(writer, BigInt(count));
}

function readCount(reader: Reader): number {
	return Number(readU64(reader));
}

// Which iterator of the runtime's a stepped one is, by the byte it crosses as.
const ELEMENTS = 0;
const TAKE = 1;
const SKIP = 2;
const STEP_BY = 3;
const REV = 4;
const PEEKABLE = 5;
const CHAIN = 6;

/** Whether `value` is an iterator that steps from the back, which a `Rev`'s source is. */
function isDoubleEnded<T>(value: Iter<T>): value is Iter<T> & DoubleEndedIter<T> {
	return typeof Reflect.get(value, "nextBack") === "function";
}

/**
 * An iterator that yields items of `item`'s codec, whichever of the runtime's it is: what gives up
 * a collection's elements, or an adapter of one that yields what its source does, written as
 * its own state and then its source's. `dropItem` drops what one of them drops of its items.
 */
export function steppedIter<T>(item: Wire<T>, dropItem: ((value: T) => void) | undefined): Wire<Iter<T>> {
	const elements = arrayIter(item, dropItem);
	const cached = option(item);
	const wire: Wire<Iter<T>> = of<Iter<T>>({
		encode(writer, value) {
			if (value instanceof ArrayIter) {
				writeU8(writer, ELEMENTS);
				elements.encode(writer, value);
			} else if (value instanceof TakeIter) {
				writeU8(writer, TAKE);
				writeCount(writer, value.remaining);
				wire.encode(writer, value.source);
			} else if (value instanceof SkipIter) {
				writeU8(writer, SKIP);
				writeCount(writer, value.skipping);
				wire.encode(writer, value.source);
			} else if (value instanceof StepByIter) {
				writeU8(writer, STEP_BY);
				writeCount(writer, value.step);
				writeU8(writer, value.first ? 1 : 0);
				wire.encode(writer, value.source);
			} else if (value instanceof RevIter) {
				writeU8(writer, REV);
				wire.encode(writer, value.source);
			} else if (value instanceof Peekable) {
				writeU8(writer, PEEKABLE);
				writeU8(writer, value.hasCached ? 1 : 0);
				if (value.hasCached) cached.encode(writer, value.cached);
				wire.encode(writer, value.source);
			} else if (value instanceof ChainIter) {
				writeU8(writer, CHAIN);
				for (const half of [value.first, value.second]) {
					writeU8(writer, half === null ? 0 : 1);
					if (half !== null) wire.encode(writer, half);
				}
			} else {
				return panic("rydshift: a worker's message holds an iterator whose source is one no copy is written of");
			}
		},
		decode(reader) {
			const stepped = readU8(reader);
			if (stepped === ELEMENTS) return elements.decode(reader);
			if (stepped === TAKE) {
				const remaining = readCount(reader);
				return new TakeIter(wire.decode(reader), remaining);
			}
			if (stepped === SKIP) {
				const skipping = readCount(reader);
				return new SkipIter(wire.decode(reader), skipping, dropItem);
			}
			if (stepped === STEP_BY) {
				const step = readCount(reader);
				const first = readU8(reader) === 1;
				const made = new StepByIter(wire.decode(reader), step, dropItem);
				made.first = first;
				return made;
			}
			if (stepped === REV) {
				const source = wire.decode(reader);
				if (!isDoubleEnded(source)) return panic("rydshift: a worker's message holds a reversed iterator of one that steps from the front alone");
				return new RevIter(source);
			}
			if (stepped === PEEKABLE) {
				const hasCached = readU8(reader) === 1;
				const peeked = hasCached ? cached.decode(reader) : null;
				const made = new Peekable(wire.decode(reader), dropItem);
				made.hasCached = hasCached;
				made.cached = peeked;
				return made;
			}
			if (stepped === CHAIN) {
				const half = (): Iter<T> | null => (readU8(reader) === 1 ? wire.decode(reader) : null);
				const first = half();
				return new ChainIter(first, half());
			}
			return panic(`rydshift: a worker's message holds an iterator of no kind there is (${stepped})`);
		},
	});
	return wire;
}

/** `Enumerate<I>`: the count of its next item, then its source, which yields `item`'s. */
export function enumerateIter<T>(item: Wire<T>, dropItem: ((value: T) => void) | undefined): Wire<EnumerateIter<T>> {
	const source = steppedIter(item, dropItem);
	return of<EnumerateIter<T>>({
		encode(writer, value) {
			writeCount(writer, value.index);
			source.encode(writer, value.source);
		},
		decode(reader) {
			const index = readCount(reader);
			const made = enumerate(source.decode(reader));
			made.index = index;
			return made;
		},
	});
}

/** `Enumerate<I>` of a crate that holds `usize` as a bigint. */
export function enumerateWideIter<T>(item: Wire<T>, dropItem: ((value: T) => void) | undefined): Wire<EnumerateIter<T, bigint>> {
	const source = steppedIter(item, dropItem);
	return of<EnumerateIter<T, bigint>>({
		encode(writer, value) {
			writeCount(writer, value.index);
			source.encode(writer, value.source);
		},
		decode(reader) {
			const index = readCount(reader);
			const made = enumerateWide(source.decode(reader));
			made.index = index;
			return made;
		},
	});
}
