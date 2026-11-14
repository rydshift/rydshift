// The codec of an iterator that gives up a collection's elements, in a worker's message: what it
// has left, with what a collect of it reads of where its elements were, as a move of one hands
// them on, and where a clone made it, how that clone cloned them.
import { type Lent, ListIter } from "../../collections/linked-list/records.ts";
import { type Access, ArrayIter, UncountedIter } from "../../iter/iter.ts";
import type { Location } from "../../lang/location.ts";
import { panic } from "../../lang/panic.ts";
import type { Buffer } from "../../vec/capacity.ts";
import { location } from "../values.ts";
import { of, type Reader, readU32, readU64, readU8, type Wire, type Writer, writeLength, writeU64, writeU8 } from "../wire.ts";

/** How a list's iterator lends its elements, by the byte each crosses as, after the other kinds. */
const LENTS: readonly Lent[] = ["Iter", "IterMut", "IntoIter"];

// Which of the runtime's iterators of what it has left one is, by the byte it crosses as: a list's
// follow, by how they lend.
const PLAIN = 0;
const UNCOUNTED = 1;
const LISTED = 2;

/** The kind of `value`, which a copy of it is made as. */
function kindOf<T>(value: ArrayIter<T>): number {
	if (value instanceof ListIter) return LISTED + LENTS.indexOf(value.lent);
	return value instanceof UncountedIter ? UNCOUNTED : PLAIN;
}

/** An iterator of the kind `kind` of `values`, which drops what it holds by `dropValue`. */
function madeOf<T>(kind: number, values: T[], dropValue: ((value: T) => void) | undefined, reading: Access): ArrayIter<T> {
	if (kind === PLAIN) return new ArrayIter(values, dropValue, reading);
	if (kind === UNCOUNTED) return new UncountedIter(values, dropValue);
	const lent = LENTS[kind - LISTED];
	if (lent === undefined) return panic(`rydshift: a worker's message holds an iterator of no kind there is (${kind})`);
	return new ListIter(values, lent, dropValue);
}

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

type Cloned = ArrayIter<unknown>["cloned"];

/** How the clone that made an iterator cloned its elements, where one made it. */
function writeCloned(writer: Writer, cloned: Cloned): undefined {
	if (cloned === undefined) {
		writeU8(writer, 0);
		return;
	}
	writeU8(writer, cloned.elements ? 2 : 1);
	writeU8(writer, cloned.site === undefined ? 0 : 1);
	if (cloned.site !== undefined) location.encode(writer, cloned.site);
}

function readCloned(reader: Reader): Cloned {
	const made = readU8(reader);
	if (made === 0) return undefined;
	const site: Location | undefined = readU8(reader) === 1 ? location.decode(reader) : undefined;
	return { site, elements: made === 2 };
}

/**
 * An iterator that gives up a collection's elements: those it has left, the buffer of the vector
 * or deque it gave them up of, and how it reads them. `dropValue` drops what it still holds.
 */
export function arrayIter<T>(element: Wire<T>, dropValue: ((value: T) => void) | undefined): Wire<ArrayIter<T>> {
	return of<ArrayIter<T>>({
		encode(writer, value) {
			writeU8(writer, kindOf(value));
			const left = value.values.slice(value.front, value.back);
			writeLength(writer, left.length);
			for (const entry of left) element.encode(writer, entry.value);
			writeBuffer(writer, value.buffer);
			writeU8(writer, value.direct ? 1 : 0);
			writeU8(writer, ACCESSES.indexOf(value.reading));
			writeBuffer(writer, value.dequeBuffer);
			writeU64(writer, value.dequeHead);
			writeCloned(writer, value.cloned);
		},
		decode(reader) {
			const kind = readU8(reader);
			const count = readU32(reader);
			const values: T[] = [];
			for (let index = 0; index < count; index += 1) values.push(element.decode(reader));
			const buffer = readBuffer(reader);
			const direct = readU8(reader) === 1;
			const reading = ACCESSES[readU8(reader)];
			if (reading === undefined) return panic("rydshift: a worker's message holds an iterator that reads its elements in no way there is");
			const made = madeOf(kind, values, dropValue, reading);
			made.buffer = buffer;
			made.direct = direct;
			made.dequeBuffer = readBuffer(reader);
			made.dequeHead = readU64(reader);
			made.cloned = readCloned(reader);
			return made;
		},
	});
}
