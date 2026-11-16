// The codec of a stepped iterator in a worker's message: whichever of the runtime's it is, what
// gives up or lends a collection's elements, what steps through text, a source that repeats a
// value, or an adapter of those, written
// as its own state and then its sources', and made again as its clone is (`iter/clone.ts`).
import {
	type Access,
	ArrayIter,
	BoxedIter,
	ChainIter,
	CycleIter,
	type FuseEnd,
	FuseIter,
	type Iter,
	isDoubleEnded,
	Peekable,
	RepeatIter,
	RepeatNIter,
	RevIter,
	SkipIter,
	StepByIter,
	TakeIter,
	TextIter,
} from "../../iter/iter.ts";
import { panic } from "../../lang/panic.ts";
import { of, option, type Reader, readU32, readU8, type Wire, type Writer, writeLength, writeU8 } from "../wire.ts";
import { arrayIter } from "./array.ts";
import { steppedClone } from "./clone.ts";
import { itemClone, type Items, readCount, writeCount } from "./items.ts";

// Which iterator of the runtime's a stepped one is, by the byte it crosses as.
const ELEMENTS = 0;
const TAKE = 1;
const SKIP = 2;
const STEP_BY = 3;
const REV = 4;
const PEEKABLE = 5;
const CHAIN = 6;
const FUSE = 7;
const REPEAT = 8;
const REPEAT_N = 9;
const CYCLE = 10;
const TEXT = 11;
const ADAPTED = 12;
const BOXED = 13;

const FUSE_ENDS: readonly FuseEnd[] = ["drops", "keeps"];

/** What a fuse knows of its source's type, by the byte each way of reading crosses as. */
const READINGS: readonly Access[] = ["sequential", "positional", "coercible"];

/** An iterator one of a chain's halves or a fuse holds, where it still holds one. */
function writeHeld<T>(writer: Writer, wire: Wire<Iter<T>>, held: Iter<T> | null): undefined {
	writeU8(writer, held === null ? 0 : 1);
	if (held !== null) wire.encode(writer, held);
}

function readHeld<T>(reader: Reader, wire: Wire<Iter<T>>): Iter<T> | null {
	return readU8(reader) === 1 ? wire.decode(reader) : null;
}

/**
 * A stepped iterator that yields `items`: one that gives up or lends a collection's elements,
 * one of text, `repeat` and `repeat_n`, or an adapter of those. `items` says how its items cross, drop and clone, and
 * which adapters whose sources yield other items may be among them.
 */
export function steppedIter<T>(items: Items<T>): Wire<Iter<T>> {
	const elements = arrayIter(items.wire, items.drop);
	const cached = option(items.wire);
	const wire: Wire<Iter<T>> = of<Iter<T>>({
		encode(writer, value) {
			// An adapter whose sources the compiler composed the codecs of comes first: a chain of
			// two whose items cross alike is one.
			const index = items.adapted.findIndex((adapted) => adapted.holds(value));
			const adapted = items.adapted[index];
			if (adapted !== undefined) {
				writeU8(writer, ADAPTED);
				writeU8(writer, index);
				adapted.write(writer, value);
			} else if (value instanceof BoxedIter) {
				writeU8(writer, BOXED);
				wire.encode(writer, value.source);
			} else if (value instanceof ArrayIter) {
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
				writeHeld(writer, wire, value.first);
				writeHeld(writer, wire, value.second);
			} else if (value instanceof FuseIter) {
				writeU8(writer, FUSE);
				writeU8(writer, FUSE_ENDS.indexOf(value.end));
				writeU8(writer, value.trusted ? 1 : 0);
				writeU8(writer, READINGS.indexOf(value.reading));
				writeU8(writer, value.effects ? 1 : 0);
				writeHeld(writer, wire, value.source);
			} else if (value instanceof RepeatIter) {
				writeU8(writer, REPEAT);
				items.wire.encode(writer, value.value);
			} else if (value instanceof RepeatNIter) {
				writeU8(writer, REPEAT_N);
				const held = value.held;
				writeU8(writer, held === null ? 0 : 1);
				if (held !== null) {
					writeCount(writer, held.remaining);
					items.wire.encode(writer, held.value);
				}
			} else if (value instanceof CycleIter) {
				writeU8(writer, CYCLE);
				wire.encode(writer, value.original);
				wire.encode(writer, value.running);
			} else if (value instanceof TextIter) {
				// What it has left of the text: each item, and how many bytes of it each is.
				writeU8(writer, TEXT);
				writeLength(writer, value.back - value.front);
				for (let index = value.front; index < value.back; index += 1) {
					const item = value.items[index];
					const width = value.widths[index];
					if (item === undefined || width === undefined) return panic("rydshift: a text's iterator holds less than it has left");
					items.wire.encode(writer, item);
					writeU8(writer, width);
				}
			} else {
				return panic("rydshift: a worker's message holds an iterator whose source is one no copy is written of");
			}
		},
		decode(reader) {
			const stepped = readU8(reader);
			switch (stepped) {
				case ELEMENTS:
					return elements.decode(reader);
				case TAKE: {
					const remaining = readCount(reader);
					return new TakeIter(wire.decode(reader), remaining);
				}
				case SKIP: {
					const skipping = readCount(reader);
					return new SkipIter(wire.decode(reader), skipping, items.drop);
				}
				case STEP_BY: {
					const step = readCount(reader);
					const first = readU8(reader) === 1;
					const made = new StepByIter(wire.decode(reader), step, items.drop);
					made.first = first;
					return made;
				}
				case REV: {
					const source = wire.decode(reader);
					if (!isDoubleEnded(source)) return panic("rydshift: a worker's message holds a reversed iterator of one that steps from the front alone");
					return new RevIter(source);
				}
				case PEEKABLE: {
					const hasCached = readU8(reader) === 1;
					const peeked = hasCached ? cached.decode(reader) : null;
					const made = new Peekable(wire.decode(reader), items.drop);
					made.hasCached = hasCached;
					made.cached = peeked;
					return made;
				}
				case CHAIN: {
					const first = readHeld(reader, wire);
					return new ChainIter(first, readHeld(reader, wire));
				}
				case FUSE: {
					const end = FUSE_ENDS[readU8(reader)];
					const trusted = readU8(reader) === 1;
					const reading = READINGS[readU8(reader)];
					const effects = readU8(reader) === 1;
					if (end === undefined || reading === undefined) return panic("rydshift: a worker's message holds a fuse of no kind there is");
					return new FuseIter(readHeld(reader, wire), end, { trusted, reading, effects });
				}
				case REPEAT:
					return new RepeatIter(items.wire.decode(reader), itemClone(items), items.drop);
				case REPEAT_N: {
					const held = readU8(reader) === 1;
					const remaining = held ? readCount(reader) : 0;
					const value = held ? { value: items.wire.decode(reader), remaining } : null;
					return new RepeatNIter(value, itemClone(items), items.drop);
				}
				case CYCLE: {
					const original = wire.decode(reader);
					return new CycleIter(original, wire.decode(reader), steppedClone(items));
				}
				case TEXT: {
					const count = readU32(reader);
					const left: T[] = [];
					const widths: number[] = [];
					for (let index = 0; index < count; index += 1) {
						left.push(items.wire.decode(reader));
						widths.push(readU8(reader));
					}
					return new TextIter(left, widths);
				}
				case BOXED:
					return new BoxedIter(wire.decode(reader));
				case ADAPTED: {
					const adapted = items.adapted[readU8(reader)];
					if (adapted === undefined) return panic("rydshift: a worker's message holds an adapter of no kind its items have");
					return adapted.read(reader);
				}
				default:
					return panic(`rydshift: a worker's message holds an iterator of no kind there is (${stepped})`);
			}
		},
	});
	return wire;
}
