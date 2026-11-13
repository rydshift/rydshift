// The codecs of the library's iterators a worker's message carries: what each has left, with what
// a collect of it reads of where its elements were, as a move of one hands them on.
import { type Access, ArrayIter } from "../iter/iter.ts";
import type { Buffer } from "../vec/capacity.ts";
import { panic } from "../lang/panic.ts";
import { of, type Reader, readU32, readU64, readU8, type Wire, type Writer, writeLength, writeU64, writeU8 } from "./wire.ts";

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
			const count = readU32(reader);
			const values: T[] = [];
			for (let index = 0; index < count; index += 1) values.push(element.decode(reader));
			const buffer = readBuffer(reader);
			const direct = readU8(reader) === 1;
			const reading = ACCESSES[readU8(reader)];
			if (reading === undefined) return panic("rydshift: a worker's message holds an iterator that reads its elements in no way there is");
			const made = new ArrayIter(values, dropValue, reading);
			made.buffer = buffer;
			made.direct = direct;
			made.dequeBuffer = readBuffer(reader);
			made.dequeHead = readU64(reader);
			return made;
		},
	});
}
