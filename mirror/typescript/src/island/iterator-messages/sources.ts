// The codecs of the iterators an `Items` may be made by that are neither adapters of the
// runtime's own stepped iterators nor of a program's function: an iterator of the program's, one
// generic code is handed the codec of, a map's keys or values among other iterators, text's
// UTF-16 units and what they decode to, a byte slice's UTF-8 chunks, and a slice's runs.
import { MapHalf } from "../../collections/map-half.ts";
import { cloneRecord } from "../../iter/clone.ts";
import { type Iter, RecordIter, TextIter } from "../../iter/iter.ts";
import { panic } from "../../lang/panic.ts";
import type { Clone } from "../../lang/traits.ts";
import { type Decoded, DecodeUtf16, EncodeUtf16 } from "../../str/utf16.ts";
import { type Utf8Chunk, Utf8Chunks } from "../../str/lossy.ts";
import { ChunkBy, chunkBy as chunkSlice, cloneChunkBy } from "../../vec/chunk-by.ts";
import { arrayOf, type Slice } from "../../vec/indexing.ts";
import { SliceWindows, WINDOWINGS, windowsOf } from "../../vec/windows.ts";
import { cloneSlicePieces, Pieces, piecesOf } from "../../vec/pieces.ts";
import { u16 } from "../codec.ts";
import { text } from "../text-wire.ts";
import { of, option, type Reader, readU16, readU32, readU8, type Wire, type Writer, writeLength, writeU16, writeU8 } from "../wire.ts";
import { steppedClone } from "./clone.ts";
import { type Adapted, type Items, readCount, writeCount } from "./items.ts";
import { steppedIter } from "./stepped.ts";

function unheld(kind: string): never {
	return panic(`rydshift: a worker's message holds as ${kind} an iterator of another kind`);
}

function writeFlag(writer: Writer, flag: boolean): undefined {
	writeU8(writer, flag ? 1 : 0);
}

function readFlag(reader: Reader): boolean {
	return readU8(reader) === 1;
}

/** A codec that writes nothing and reads `value`: a function of the runtime's own, the same on both sides. */
export function fixed<T>(value: T): Wire<T> {
	return of<T>({ encode: () => undefined, decode: () => value });
}

/**
 * An iterator of the program's, which the runtime steps through its record: the iterator, by the
 * codec of its type, made again as `make` makes one of it.
 */
export function programIter<I, T>(wire: Wire<I>, make: (iterator: I) => RecordIter<I, T>, clone: Clone<I> | undefined): Adapted<T> {
	return {
		holds: (value) => value instanceof RecordIter,
		write(writer, value) {
			if (!(value instanceof RecordIter)) return unheld("an iterator of the program's");
			wire.encode(writer, value.value);
		},
		read: (reader) => make(wire.decode(reader)),
		clone: (value, at) => {
			if (!(value instanceof RecordIter)) return undefined;
			if (clone === undefined) return panic("rydshift: a worker's message holds a cycle of an iterator of the program's the compiler kept no clone of");
			return cloneRecord<I, T>(clone).clone(value, at);
		},
	};
}

/**
 * An iterator whose type generic code is handed the codec of, which is the only iterator an
 * `Items` handed it may be made by.
 */
export function handedIter<T>(wire: Wire<Iter<T>>, clone: Clone<Iter<T>> | undefined): Adapted<T> {
	return {
		holds: () => true,
		write: (writer, value) => wire.encode(writer, value),
		read: (reader) => wire.decode(reader),
		clone: (value, at) => clone?.clone(value, at),
	};
}

/** A map's keys or values by value, among the iterators an `Items` may be made by. */
export function mapHalfIter<K, V, T>(wire: Wire<MapHalf<K, V, T>>): Adapted<T> {
	return {
		holds: (value) => value instanceof MapHalf,
		write(writer, value) {
			if (!(value instanceof MapHalf)) return unheld("a map's half");
			wire.encode(writer, value);
		},
		read: (reader) => wire.decode(reader),
		clone: () => undefined,
	};
}

/** What a text's iterator of its characters has left: each character, and how many bytes of it each is. */
const characters = of<TextIter<string>>({
	encode(writer, value) {
		writeLength(writer, value.back - value.front);
		for (let index = value.front; index < value.back; index += 1) {
			const item = value.items[index];
			const width = value.widths[index];
			if (item === undefined || width === undefined) return panic("rydshift: a text's iterator holds less than it has left");
			text.encode(writer, item);
			writeU8(writer, width);
		}
	},
	decode(reader) {
		const count = readU32(reader);
		const left: string[] = [];
		const widths: number[] = [];
		for (let index = 0; index < count; index += 1) {
			left.push(text.decode(reader));
			widths.push(readU8(reader));
		}
		return new TextIter(left, widths);
	},
});

/** `EncodeUtf16`: the characters it has left, and the low surrogate it holds back, or none. */
export function encodedUtf16(): Adapted<number> {
	return {
		holds: (value) => value instanceof EncodeUtf16,
		write(writer, value) {
			if (!(value instanceof EncodeUtf16)) return unheld("text's UTF-16 units");
			characters.encode(writer, value.characters);
			writeU16(writer, value.extra);
		},
		read(reader) {
			const left = characters.decode(reader);
			return new EncodeUtf16(left, readU16(reader));
		},
		clone: (value) => {
			if (!(value instanceof EncodeUtf16)) return undefined;
			const left = value.characters;
			return new EncodeUtf16(new TextIter(left.items.slice(left.front, left.back), left.widths.slice(left.front, left.back)), value.extra);
		},
	};
}

const heldUnit = option(u16);

/** `DecodeUtf16<I>`: the unit it read ahead, where it holds one, then its source of units. */
export function decodedUtf16(units: Items<number>): Adapted<Decoded> {
	const wire = steppedIter(units);
	return {
		holds: (value) => value instanceof DecodeUtf16,
		write(writer, value) {
			if (!(value instanceof DecodeUtf16)) return unheld("a decoding of UTF-16");
			heldUnit.encode(writer, value.buf);
			wire.encode(writer, value.units);
		},
		read(reader) {
			const held = heldUnit.decode(reader);
			return new DecodeUtf16(wire.decode(reader), held);
		},
		clone: (value, at) => (value instanceof DecodeUtf16 ? new DecodeUtf16(steppedClone(units).clone(value.units, at), value.buf) : undefined),
	};
}

/** `Utf8Chunks`: the bytes it has left. */
export function utf8Chunks(): Adapted<Utf8Chunk> {
	return {
		holds: (value) => value instanceof Utf8Chunks,
		write(writer, value) {
			if (!(value instanceof Utf8Chunks)) return unheld("a byte slice's UTF-8 chunks");
			const left = value.source.slice(value.start);
			writeLength(writer, left.length);
			for (const byte of left) writeU8(writer, byte);
		},
		read(reader) {
			const count = readU32(reader);
			const bytes: number[] = [];
			for (let index = 0; index < count; index += 1) bytes.push(readU8(reader));
			return new Utf8Chunks(bytes);
		},
		clone: (value) => (value instanceof Utf8Chunks ? new Utf8Chunks(value.source, value.start) : undefined),
	};
}

/** A slice's elements, which a run of them lends. */
function writeElements<T>(writer: Writer, element: Wire<T>, values: readonly T[]): undefined {
	writeLength(writer, values.length);
	for (const value of values) element.encode(writer, value);
}

function readElements<T>(reader: Reader, element: Wire<T>): T[] {
	const count = readU32(reader);
	const values: T[] = [];
	for (let index = 0; index < count; index += 1) values.push(element.decode(reader));
	return values;
}

/**
 * `Windows`, `Chunks`, `ChunksExact`, `RChunks` and `RChunksExact`: the slice they cut, how and
 * how wide, which windows of it are left, and whether an `nth` past the end emptied them.
 */
export function sliceWindows<T>(element: Wire<T>): Adapted<Slice<T>> {
	return {
		holds: (value) => value instanceof SliceWindows,
		write(writer, value) {
			if (!(value instanceof SliceWindows)) return unheld("a slice's windows");
			writeElements(writer, element, arrayOf(value.source));
			writeCount(writer, value.size);
			writeU8(writer, WINDOWINGS.indexOf(value.windowed));
			writeCount(writer, value.offset + value.front);
			writeCount(writer, value.offset + value.back);
			writeFlag(writer, value.emptied);
		},
		read(reader) {
			const values = readElements(reader, element);
			const size = readCount(reader);
			const windowed = WINDOWINGS[readU8(reader)];
			if (windowed === undefined) return panic("rydshift: a worker's message holds windows of a slice cut in no way there is");
			const made = windowsOf(values, size, windowed);
			made.front = readCount(reader);
			made.back = readCount(reader);
			made.emptied = readFlag(reader);
			return made;
		},
		clone: (value) => value instanceof SliceWindows ? value.remade(value.values.slice(value.front, value.back).map((entry) => entry.value)) : undefined,
	};
}

/** `ChunkBy<T, P>`: the slice, where it stands in it from either end, then the predicate that joins neighbours. */
export function chunkBy<T>(
	element: Wire<T>,
	joins: Wire<(left: T, right: T) => boolean>,
	clone: Clone<(left: T, right: T) => boolean> | undefined,
): Adapted<Slice<T>> {
	return {
		holds: (value) => value instanceof ChunkBy,
		write(writer, value) {
			if (!(value instanceof ChunkBy)) return unheld("a slice's runs");
			writeElements(writer, element, arrayOf(value.values));
			writeCount(writer, value.start);
			writeCount(writer, value.end);
			joins.encode(writer, value.joins);
		},
		read(reader) {
			const values = readElements(reader, element);
			const start = readCount(reader);
			const end = readCount(reader);
			const made = chunkSlice(values, joins.decode(reader));
			made.start = start;
			made.end = end;
			return made;
		},
		clone: (value, at) => {
			if (!(value instanceof ChunkBy)) return undefined;
			if (clone === undefined) return panic("rydshift: a worker's message holds a cycle of a predicate the compiler kept no clone of");
			return cloneChunkBy(clone).clone(value, at);
		},
	};
}

/**
 * A slice's split by a predicate (`Split`, `RSplit`, `SplitN`, `RSplitN`, `SplitInclusive`): the
 * slice, how it splits it and where it stands, then the predicate.
 */
export function slicePieces<T>(
	element: Wire<T>,
	matches: Wire<(value: T) => boolean>,
	clone: Clone<(value: T) => boolean> | undefined,
): Adapted<Slice<T>> {
	return {
		holds: (value) => value instanceof Pieces,
		write(writer, value) {
			if (!(value instanceof Pieces)) return unheld("a slice's split");
			const at = value.at;
			const how = value.how;
			writeElements(writer, element, arrayOf(at.values));
			writeCount(writer, at.start);
			writeCount(writer, at.end);
			writeFlag(writer, at.finished);
			writeFlag(writer, at.left !== undefined);
			if (at.left !== undefined) writeCount(writer, at.left);
			writeFlag(writer, how.cut === "inclusive");
			writeFlag(writer, how.taking.backward);
			writeFlag(writer, how.taking.count !== undefined);
			if (how.taking.count !== undefined) writeCount(writer, how.taking.count);
			matches.encode(writer, how.matches);
		},
		read(reader) {
			const values = readElements(reader, element);
			const start = readCount(reader);
			const end = readCount(reader);
			const finished = readFlag(reader);
			const counted = readFlag(reader) ? readCount(reader) : undefined;
			const cut = readFlag(reader) ? "inclusive" : "split";
			const backward = readFlag(reader);
			const count = readFlag(reader) ? readCount(reader) : undefined;
			const made = piecesOf(values, matches.decode(reader), cut, { backward, count });
			made.resume({ values, start, end, finished, left: counted });
			return made;
		},
		clone: (value, at) => {
			if (!(value instanceof Pieces)) return undefined;
			if (clone === undefined) return panic("rydshift: a worker's message holds a cycle of a predicate the compiler kept no clone of");
			return cloneSlicePieces(clone).clone(value, at);
		},
	};
}
