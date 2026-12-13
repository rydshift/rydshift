// The standard library's readers the runtime holds: a slice of bytes, a cursor, `io::empty` and
// `io::repeat`, with their records of `io::Read`, `io::BufRead` and `io::Seek`.
import { type ByteCount, withinLength } from "../count.ts";
import { placedBufReads, placedReads, placedSeeks } from "../places.ts";
import { defaultReadVectored } from "../vectored.ts";
import { FORMATTED, LITERAL, panic } from "../../lang/panic.ts";
import { asSlices, slot, type VecDeque } from "../../collections/vec-deque/vec-deque.ts";
import { clear as clearDeque } from "../../collections/vec-deque/moves.ts";
import { ref, type Ref } from "../../lang/ref.ts";
import { stdAt } from "../../lang/std-site.ts";
import { SLICE_BUF_READ_CONSUME, VEC_DEQUE_DRAIN_RANGE } from "../../lang/std-locations.ts";
import type { Result } from "../../result/result.ts";
import { err, ok } from "../../result/result.ts";
import { extendFromSlice } from "../../vec/basics.ts";
import { arrayOf, length, type MutSlice, set, type Slice, sliceMut } from "../../vec/indexing.ts";
import { reserve } from "../../vec/room.ts";
import { IoError, kind } from "../error.ts";
import {
	appendToString, type BufReadRecord, copyInto, defaultReadLine, defaultReadUntil, defaultSkipUntil, type IoReadRecord,
	invalidUtf8, OK, readExactEof, type SeekFrom, type SeekRecord, utf8,
} from "./defaults.ts";

// `impl Read for &[u8]` and `impl BufRead for &[u8]`: the reader is the place of the slice, which
// each read moves past what it gave.

function sliceRead(reader: Ref<Slice<number>>, buf: MutSlice<number>): Result<number, IoError> {
	const held = reader.v;
	const amount = Math.min(length(buf), length(held));
	copyInto(buf, arrayOf(sliceMut(held, 0, amount)));
	reader.v = sliceMut(held, amount, length(held));
	return ok(amount);
}

export const SliceRead: IoReadRecord<Ref<Slice<number>>, number> = {
	read: sliceRead,
	// Each buffer read into in turn until the slice is read out.
	readVectored(reader, buffers) {
		let read = 0;
		for (const buffer of arrayOf(buffers)) {
			const taken = sliceRead(reader, buffer);
			if (!taken.ok) return taken;
			read += taken.value;
			if (length(reader.v) === 0) break;
		}
		return ok(read);
	},
	isReadVectored: () => true,
	readExact(reader, buf) {
		const held = reader.v;
		if (length(buf) > length(held)) {
			reader.v = sliceMut(held, length(held), length(held));
			return err(readExactEof());
		}
		copyInto(buf, arrayOf(sliceMut(held, 0, length(buf))));
		reader.v = sliceMut(held, length(buf), length(held));
		return OK;
	},
	readToEnd(reader, buf) {
		const held = reader.v;
		const amount = length(held);
		reserve(buf, amount, undefined);
		extendFromSlice(buf, held);
		reader.v = sliceMut(held, amount, amount);
		return ok(amount);
	},
	readToString(reader, buf) {
		const held = reader.v;
		if (utf8(arrayOf(held)) === undefined) return err(invalidUtf8());
		return appendToString(buf, (bytes) => SliceRead.readToEnd(reader, bytes));
	},
	// Appended to the cursor, which stays as initialized as it was.
	readBuf: (reader, buf) => SliceRead.read(reader, buf),
};

export const SliceBufRead: BufReadRecord<Ref<Slice<number>>> = {
	fillBuf: (reader) => ok(reader.v),
	consume(reader, amount) {
		const held = reader.v;
		const start = withinLength(amount, length(held), (count) =>
			panic(
				`range start index ${count} out of range for slice of length ${length(held)}`,
				LITERAL,
				"report",
				stdAt(SLICE_BUF_READ_CONSUME),
			),
		);
		reader.v = sliceMut(held, start, length(held));
		return undefined;
	},
	readUntil: (reader, byte, buf) => defaultReadUntil(SliceBufRead, reader, byte, buf),
	skipUntil: (reader, byte) => defaultSkipUntil(SliceBufRead, reader, byte),
	readLine: (reader, buf) => defaultReadLine(SliceBufRead, reader, buf),
};

/** `io::Cursor<T>`: what it holds and the place it reads from. */
export class Cursor<T> {
	constructor(public inner: T, public pos: bigint) {}
}

export function cursorNew<T>(inner: T): Cursor<T> {
	return new Cursor(inner, 0n);
}

export function position<T>(cursor: Cursor<T>): bigint {
	return cursor.pos;
}

export function setPosition<T>(cursor: Cursor<T>, pos: bigint): undefined {
	cursor.pos = pos;
	return undefined;
}

export function getRef<T>(cursor: Cursor<T>): T {
	return cursor.inner;
}

/** `get_mut` of a cursor of what is no object: the place of what it holds. */
export function getMutRef<T>(cursor: Cursor<T>): Ref<T> {
	return ref(() => cursor.inner, (value: T) => {
		cursor.inner = value;
	});
}

export function intoInner<T>(cursor: Cursor<T>): T {
	return cursor.inner;
}

/** The `AsRef<[u8]>` of what a cursor holds, which it reads its bytes by. */
export interface CursorView<T> {
	asRef(value: T): Slice<number>;
}

const U64_MAX = (1n << 64n) - 1n;

/** What is left of what the cursor holds, read by its `as_ref` once: from its place, or nothing
 * past the end. */
function remaining<T>(cursor: Cursor<T>, view: CursorView<T>): Slice<number> {
	const bytes = view.asRef(cursor.inner);
	const total = length(bytes);
	const start = cursor.pos < BigInt(total) ? Number(cursor.pos) : total;
	return sliceMut(bytes, start, total);
}

/** The cursor's place moved by `amount`, wrapping as the standard library is built. */
function advance<T>(cursor: Cursor<T>, amount: ByteCount): undefined {
	cursor.pos = BigInt.asUintN(64, cursor.pos + BigInt(amount));
	return undefined;
}

/** `impl<T: AsRef<[u8]>> Read for Cursor<T>`: what is left, by one call of what it holds' `as_ref`
 * an operation, read as a slice reads it. */
export function cursorRead<T>(view: CursorView<T>): IoReadRecord<Cursor<T> | Ref<Cursor<T>>> {
	const record: IoReadRecord<Cursor<T>, number> = {
		read(cursor, buf) {
			const place: Ref<Slice<number>> = { v: remaining(cursor, view) };
			const read = sliceRead(place, buf);
			if (read.ok) advance(cursor, read.value);
			return read;
		},
		// Each buffer read into in turn until one is not filled.
		readVectored(cursor, buffers) {
			let read = 0;
			for (const buffer of arrayOf(buffers)) {
				const taken = record.read(cursor, buffer);
				if (!taken.ok) return taken;
				read += taken.value;
				if (taken.value < length(buffer)) break;
			}
			return ok(read);
		},
		isReadVectored: () => true,
		// Past the end on failure, which reads what it holds again for its length.
		readExact(cursor, buf) {
			const place: Ref<Slice<number>> = { v: remaining(cursor, view) };
			const read = SliceRead.readExact(place, buf);
			if (read.ok) advance(cursor, length(buf));
			else cursor.pos = BigInt(length(view.asRef(cursor.inner)));
			return read;
		},
		readToEnd(cursor, buf) {
			const content = remaining(cursor, view);
			const amount = length(content);
			reserve(buf, amount, undefined);
			extendFromSlice(buf, content);
			advance(cursor, amount);
			return ok(amount);
		},
		// Nothing is read where what is left is not UTF-8.
		readToString(cursor, buf) {
			const content = remaining(cursor, view);
			if (utf8(arrayOf(content)) === undefined) return err(invalidUtf8());
			return appendToString(buf, (bytes) => {
				const amount = length(content);
				reserve(bytes, amount, undefined);
				extendFromSlice(bytes, content);
				advance(cursor, amount);
				return ok(amount);
			});
		},
		readBuf: (cursor, buf) => record.read(cursor, buf),
	};
	return placedReads(record);
}

export function cursorBufRead<T>(view: CursorView<T>): BufReadRecord<Cursor<T> | Ref<Cursor<T>>> {
	const record: BufReadRecord<Cursor<T>> = {
		fillBuf: (cursor) => ok(remaining(cursor, view)),
		consume: (cursor, amount) => advance(cursor, amount),
		readUntil: (cursor, byte, buf) => defaultReadUntil(record, cursor, byte, buf),
		skipUntil: (cursor, byte) => defaultSkipUntil(record, cursor, byte),
		readLine: (cursor, buf) => defaultReadLine(record, cursor, buf),
	};
	return placedBufReads(record);
}

/** `impl<T: AsRef<[u8]>> Seek for Cursor<T>`. */
export function cursorSeek<T>(view: CursorView<T>): SeekRecord<Cursor<T> | Ref<Cursor<T>>> {
	const record: SeekRecord<Cursor<T>> = {
		seek(cursor, from) {
			const offset = BigInt(from[0]);
			if (from.tag === "Start") {
				cursor.pos = offset;
				return ok(offset);
			}
			const base = from.tag === "End" ? BigInt(length(view.asRef(cursor.inner))) : cursor.pos;
			const moved = base + offset;
			if (moved < 0n || moved > U64_MAX) {
				return err(new IoError({
					tag: "SimpleMessage",
					kind: "InvalidInput",
					message: "invalid seek to a negative or overflowing position",
				}));
			}
			cursor.pos = moved;
			return ok(moved);
		},
		rewind(cursor) {
			cursor.pos = 0n;
			return OK;
		},
		streamPosition: (cursor) => ok(cursor.pos),
		seekRelative(cursor, offset) {
			const moved = record.seek(cursor, { tag: "Current", 0: offset });
			return moved.ok ? OK : moved;
		},
	};
	return placedSeeks(record);
}

/** `io::Empty`, `io::Repeat` and `io::Sink`: what each holds. */
export class Empty {}
export class Repeat {
	constructor(readonly byte: number) {}
}
export class Sink {}

export const EmptyRead: IoReadRecord<Empty> = {
	read: () => ok(0),
	readBuf: () => ok(0),
	readVectored: () => ok(0),
	isReadVectored: () => false,
	readExact: (_reader, buf) => (length(buf) === 0 ? OK : err(readExactEof())),
	readToEnd: () => ok(0),
	readToString: () => ok(0),
};

export const EmptyBufRead: BufReadRecord<Empty> = {
	fillBuf: () => ok([]),
	consume: () => undefined,
	readUntil: () => ok(0),
	skipUntil: () => ok(0),
	readLine: () => ok(0),
};

/** `Seek for Empty`: every place is the start of nothing. */
export const EmptySeek: SeekRecord<Empty> = {
	seek: () => ok(0n),
	rewind: () => OK,
	streamPosition: () => ok(0n),
	seekRelative: () => OK,
};

/** `Read for Repeat`: every byte asked for, and no end to read to. */
export const RepeatRead: IoReadRecord<Repeat | Ref<Repeat>> = placedReads<Repeat, ByteCount>({
	read(reader, buf) {
		for (let index = 0; index < length(buf); index += 1) set(buf, index, reader.byte);
		return ok(length(buf));
	},
	// Every byte of the cursor filled, which stays as initialized as it was.
	readBuf: (reader, buf) => RepeatRead.read(reader, buf),
	// Every buffer filled.
	readVectored(reader, buffers) {
		let read = 0;
		for (const buffer of arrayOf(buffers)) {
			for (let index = 0; index < length(buffer); index += 1) set(buffer, index, reader.byte);
			read += length(buffer);
		}
		return ok(read);
	},
	isReadVectored: () => true,
	readExact(reader, buf) {
		for (let index = 0; index < length(buf); index += 1) set(buf, index, reader.byte);
		return OK;
	},
	readToEnd: () => err(new IoError({ tag: "Kind", kind: "OutOfMemory" })),
	readToString: () => err(new IoError({ tag: "Kind", kind: "OutOfMemory" })),
});

/** `io::empty`, `io::repeat` and `io::sink`. */
export function empty(): Empty {
	return new Empty();
}

export function repeat(byte: number): Repeat {
	return new Repeat(byte);
}

export function sink(): Sink {
	return new Sink();
}

/** `drain(..amount)` of a deque of bytes, which nothing drops: what is left begins past them, or at
 * the buffer's start where nothing is. */
function drainedFront(deque: VecDeque<number>, amount: number): undefined {
	for (let index = 0; index < amount; index += 1) delete deque.ring[slot(deque, index)];
	if (amount === deque.len) deque.head = 0;
	else if (amount > 0) deque.head = slot(deque, amount);
	deque.len -= amount;
	return undefined;
}

/** `impl Read for VecDeque<u8>`: what is read is the front slice of the ring, which `drain(..n)`
 * then removes, as Rust's does, so a read empties the deque back to the start of its buffer. */
export const DequeRead: IoReadRecord<VecDeque<number> | Ref<VecDeque<number>>, number> = placedReads<VecDeque<number>, number>({
	readBuf: (deque, buf) => DequeRead.read(deque, buf),
	read(deque, buf) {
		const [front] = asSlices(deque);
		const amount = Math.min(length(front), length(buf));
		copyInto(buf, arrayOf(front).slice(0, amount));
		drainedFront(deque, amount);
		return ok(amount);
	},
	// Rust's default: the first buffer that holds a byte read into.
	readVectored: (deque, buffers) => defaultReadVectored(DequeRead, deque, buffers),
	isReadVectored: () => false,
	// From the front slice where it fills `buf`, then from the back one; the deque cleared where
	// both together do not.
	readExact(deque, buf) {
		const [front, back] = asSlices(deque);
		if (length(buf) > length(front) + length(back)) {
			clearDeque(deque);
			return err(readExactEof());
		}
		copyInto(buf, [...arrayOf(front), ...arrayOf(back)].slice(0, length(buf)));
		drainedFront(deque, length(buf));
		return OK;
	},
	readToEnd(deque, buf) {
		const amount = deque.len;
		reserve(buf, amount, undefined);
		const [front, back] = asSlices(deque);
		extendFromSlice(buf, front);
		extendFromSlice(buf, back);
		clearDeque(deque);
		return ok(amount);
	},
	readToString: (deque, buf) => appendToString(buf, (bytes) => DequeRead.readToEnd(deque, bytes)),
});

/** `impl BufRead for VecDeque<u8>`: the front slice, and `drain(..amount)`, which panics past the
 * end as the drain's range does. */
export const DequeBufRead: BufReadRecord<VecDeque<number> | Ref<VecDeque<number>>> = placedBufReads<VecDeque<number>, ByteCount>({
	fillBuf: (deque) => ok(asSlices(deque)[0]),
	consume(deque, amount) {
		const end = withinLength(amount, deque.len, (count) =>
			panic(
				`range end index ${count} out of range for slice of length ${deque.len}`,
				FORMATTED,
				"report",
				stdAt(VEC_DEQUE_DRAIN_RANGE),
			),
		);
		return drainedFront(deque, end);
	},
	readUntil: (deque, byte, buf) => defaultReadUntil(DequeBufRead, deque, byte, buf),
	skipUntil: (deque, byte) => defaultSkipUntil(DequeBufRead, deque, byte),
	readLine: (deque, buf) => defaultReadLine(DequeBufRead, deque, buf),
});
