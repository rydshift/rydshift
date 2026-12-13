// `io::BufReader<R>`: a reader read through a buffer of its own, as Rust's reads it. The buffer is
// one array the reader keeps for its life, and whether it is initialized is kept as Rust keeps it,
// so a reader of the program's sees zeros or what an earlier fill left in it, as it does in Rust.

import { type ByteCount, madeCount, wrappingAdd } from "../count.ts";
import { placedBufReads, placedReads, placedSeeks } from "../places.ts";
import { totalLength } from "../vectored.ts";
import { writeStrFormatter } from "../../fmt/fmt.ts";
import { LITERAL, panic } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import { BUF_READER_PEEK_CAPACITY, BUF_READER_STREAM_POSITION } from "../../lang/std-locations.ts";
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../../fmt/builders.ts";
import type { Debug } from "../../lang/traits.ts";
import { ref, type Ref } from "../../lang/ref.ts";
import type { Result } from "../../result/result.ts";
import { err, ok } from "../../result/result.ts";
import { arrayOf, length, type MutSlice, set, sliceMut } from "../../vec/indexing.ts";
import { extendFromSlice } from "../../vec/basics.ts";
import type { IoError } from "../error.ts";
import type { Reach } from "../read/adapters.ts";
import {
	appendToString, type BufReadRecord, defaultReadExact, defaultReadLine, defaultReadUntil, defaultSkipUntil,
	invalidUtf8, type IoReadRecord, OK, type ReadCursor, type SeekFrom, type SeekRecord, type TextBuffer, utf8,
} from "../read/defaults.ts";

/** `DEFAULT_BUF_SIZE`. */
export const DEFAULT_BUF_SIZE = 8 * 1024;

export class BufReader<R> {
	/** The bytes read ahead and not yet consumed are `buf[pos..filled]`. */
	pos = 0;
	filled = 0;
	/** Whether a read has initialized the whole buffer. */
	initialized = false;

	constructor(public inner: R, readonly buf: number[]) {}
}

export function newBufReader<R>(inner: R): BufReader<R> {
	return withCapacityBufReader(DEFAULT_BUF_SIZE, inner);
}

export function withCapacityBufReader<R>(capacity: number, inner: R): BufReader<R> {
	return new BufReader(inner, new Array<number>(capacity).fill(0));
}

export function getRefBufReader<R>(reader: BufReader<R>): R {
	return reader.inner;
}

/** `get_mut` of a reader of what is no object: the place of what it holds. */
export function getMutRefBufReader<R>(reader: BufReader<R>): Ref<R> {
	return ref(() => reader.inner, (value: R) => {
		reader.inner = value;
	});
}

/** `buffer`: what is read ahead and not yet consumed. */
export function bufferBufReader<R>(reader: BufReader<R>): number[] {
	return reader.buf.slice(reader.pos, reader.filled);
}

export function capacityBufReader<R>(reader: BufReader<R>): number {
	return reader.buf.length;
}

export function intoInnerBufReader<R>(reader: BufReader<R>): R {
	return reader.inner;
}

export function discardBuffer<R>(reader: BufReader<R>): undefined {
	reader.pos = 0;
	reader.filled = 0;
}

/** `Buffer::consume`: `min(pos + amount, filled)`, the sum wrapping as the standard library's. */
function consumed<R>(reader: BufReader<R>, amount: ByteCount): undefined {
	const moved = wrappingAdd(reader.pos, amount);
	reader.pos = moved < reader.filled ? madeCount(moved) : reader.filled;
}

/** `Buffer::fill_buf`: where every byte read ahead is consumed, the buffer read into again. */
function fill<R, H>(reader: BufReader<R>, inner: IoReadRecord<H>, held: H): Result<number[], IoError> {
	if (reader.pos >= reader.filled) {
		const cursor: ReadCursor = { init: reader.initialized };
		const read = inner.readBuf(held, sliceMut(reader.buf, 0, reader.buf.length), cursor);
		reader.pos = 0;
		reader.filled = read.ok ? madeCount(read.value) : 0;
		reader.initialized = cursor.init;
		if (!read.ok) return read;
	}
	return ok(bufferBufReader(reader));
}

/** `peek`: the next `count` bytes, read until the buffer holds them, what is read ahead moved to the
 * buffer's start before each read, as `Buffer::read_more` reads; what it holds once the reader
 * gives nothing more. */
export function peekBufReader<R, H>(reader: BufReader<R>, count: number, inner: IoReadRecord<H>, reach: Reach<R, H>): Result<number[], IoError> {
	if (count > reader.buf.length) {
		panic("assertion failed: n <= self.capacity()", LITERAL, "report", stdAt(BUF_READER_PEEK_CAPACITY));
	}
	while (count > reader.filled - reader.pos) {
		if (reader.pos > 0) {
			reader.buf.copyWithin(0, reader.pos, reader.filled);
			reader.filled -= reader.pos;
			reader.pos = 0;
		}
		const cursor: ReadCursor = { init: reader.initialized };
		const read = inner.readBuf(
			reach(() => reader.inner, (value) => {
				reader.inner = value;
			}),
			sliceMut(reader.buf, reader.filled, reader.buf.length),
			cursor,
		);
		if (!read.ok) return read;
		reader.filled += madeCount(read.value);
		reader.initialized = cursor.init;
		if (read.value === 0) return ok(bufferBufReader(reader));
	}
	return ok(reader.buf.slice(reader.pos, reader.pos + count));
}

/**
 * The records of a reader of `R`: `Read`, read through the buffer but for a read past its
 * capacity while it holds nothing, which reads the inner reader straight; and `BufRead`.
 */
export function bufReaderRead<R, H>(inner: IoReadRecord<H>, reach: Reach<R, H>): IoReadRecord<BufReader<R> | Ref<BufReader<R>>> {
	const held = (reader: BufReader<R>) => reach(() => reader.inner, (value) => {
		reader.inner = value;
	});
	const readToEnd = (reader: BufReader<R>, buf: number[]): Result<ByteCount, IoError> => {
		const ahead = bufferBufReader(reader);
		extendFromSlice(buf, ahead);
		discardBuffer(reader);
		const rest = inner.readToEnd(held(reader), buf);
		return rest.ok ? ok(wrappingAdd(ahead.length, rest.value)) : rest;
	};
	const record: IoReadRecord<BufReader<R>> = {
		// Past the capacity while nothing is read ahead, the inner reader's straight; otherwise
		// what is read ahead, appended to the cursor, which stays as initialized as it was.
		readBuf(reader, buf, cursor) {
			if (reader.pos === reader.filled && length(buf) >= reader.buf.length) {
				discardBuffer(reader);
				return inner.readBuf(held(reader), buf, cursor);
			}
			return record.read(reader, buf);
		},
		read(reader, buf) {
			if (reader.pos === reader.filled && length(buf) >= reader.buf.length) {
				discardBuffer(reader);
				return inner.read(held(reader), buf);
			}
			const ahead = fill(reader, inner, held(reader));
			if (!ahead.ok) return ahead;
			const count = Math.min(ahead.value.length, length(buf));
			for (let index = 0; index < count; index += 1) set(buf, index, ahead.value[index] ?? 0);
			consumed(reader, count);
			return ok(count);
		},
		// Past the capacity while nothing is read ahead, the inner reader's straight; otherwise
		// what is read ahead, read as a byte slice reads into each buffer in turn.
		readVectored(reader, buffers) {
			if (reader.pos === reader.filled && totalLength(buffers) >= reader.buf.length) {
				discardBuffer(reader);
				return inner.readVectored(held(reader), buffers);
			}
			const ahead = fill(reader, inner, held(reader));
			if (!ahead.ok) return ahead;
			let read = 0;
			for (const buffer of arrayOf(buffers)) {
				const count = Math.min(ahead.value.length - read, length(buffer));
				for (let index = 0; index < count; index += 1) set(buffer, index, ahead.value[read + index] ?? 0);
				read += count;
				if (read === ahead.value.length) break;
			}
			consumed(reader, read);
			return ok(read);
		},
		isReadVectored: (reader) => inner.isReadVectored(held(reader)),
		readExact(reader, buf: MutSlice<number>) {
			const wanted = length(buf);
			if (reader.filled - reader.pos >= wanted) {
				for (let index = 0; index < wanted; index += 1) set(buf, index, reader.buf[reader.pos + index] ?? 0);
				reader.pos += wanted;
				return OK;
			}
			return defaultReadExact(record, reader, buf);
		},
		readToEnd,
		readToString(reader, buf: TextBuffer) {
			const text = buf.v;
			if ((typeof text === "string" ? text.length : text.len) === 0) {
				return appendToString(buf, (bytes) => readToEnd(reader, bytes));
			}
			const bytes: number[] = [];
			const read = readToEnd(reader, bytes);
			if (!read.ok) return read;
			const decoded = utf8(bytes);
			if (decoded === undefined) return err(invalidUtf8());
			return appendToString(buf, (target) => {
				extendFromSlice(target, bytes);
				return ok(bytes.length);
			});
		},
	};
	return placedReads(record);
}

export function bufReaderBufRead<R, H>(inner: IoReadRecord<H>, reach: Reach<R, H>): BufReadRecord<BufReader<R> | Ref<BufReader<R>>> {
	const held = (reader: BufReader<R>) => reach(() => reader.inner, (value) => {
		reader.inner = value;
	});
	const record: BufReadRecord<BufReader<R>> = {
		fillBuf: (reader) => fill(reader, inner, held(reader)),
		consume: (reader, amount) => consumed(reader, amount),
		readUntil: (reader, byte, buf) => defaultReadUntil(record, reader, byte, buf),
		skipUntil: (reader, byte) => defaultSkipUntil(record, reader, byte),
		readLine: (reader, buf) => defaultReadLine(record, reader, buf),
	};
	return placedBufReads(record);
}

/** `Seek`: a seek from where it stands counts back what is read ahead, and every seek forgets it. */
export function bufReaderSeek<R, H>(inner: SeekRecord<H>, reach: Reach<R, H>): SeekRecord<BufReader<R> | Ref<BufReader<R>>> {
	const held = (reader: BufReader<R>) => reach(() => reader.inner, (value) => {
		reader.inner = value;
	});
	const record: SeekRecord<BufReader<R>> = {
		seek(reader, from: SeekFrom) {
			let result: Result<bigint, IoError>;
			if (from.tag === "Current") {
				const remainder = BigInt(reader.filled - reader.pos);
				const offset = from[0] - remainder;
				if (offset >= -(1n << 63n)) {
					result = inner.seek(held(reader), { tag: "Current", 0: offset });
				} else {
					const back = inner.seek(held(reader), { tag: "Current", 0: -remainder });
					if (!back.ok) return back;
					discardBuffer(reader);
					result = inner.seek(held(reader), from);
				}
			} else {
				result = inner.seek(held(reader), from);
			}
			if (!result.ok) return result;
			discardBuffer(reader);
			return result;
		},
		rewind(reader) {
			const sought = record.seek(reader, { tag: "Start", 0: 0n });
			return sought.ok ? OK : sought;
		},
		streamPosition(reader) {
			const remainder = BigInt(reader.filled - reader.pos);
			const position = inner.streamPosition(held(reader));
			if (!position.ok) return position;
			if (position.value < remainder) {
				panic(
					"overflow when subtracting remaining buffer size from inner stream position",
					LITERAL,
					"report",
					stdAt(BUF_READER_STREAM_POSITION),
				);
			}
			return ok(position.value - remainder);
		},
		seekRelative: (reader, offset) => seekRelativeBufReader(reader, offset, record),
	};
	return placedSeeks(record);
}

/** `seek_relative`: within what is read ahead, moved there; past it, a seek of the inner reader. */
export function seekRelativeBufReader<R>(reader: BufReader<R>, offset: bigint, seek: SeekRecord<BufReader<R>>): Result<undefined, IoError> {
	const position = BigInt(reader.pos);
	if (offset < 0n) {
		if (position >= -offset) {
			reader.pos -= Number(-offset);
			return OK;
		}
	} else if (position + offset <= BigInt(reader.filled)) {
		consumed(reader, Number(offset));
		return OK;
	}
	const sought = seek.seek(reader, { tag: "Current", 0: offset });
	return sought.ok ? OK : sought;
}

/** `Debug`: the reader, and how much of the buffer is read ahead of its capacity. */
export function debugBufReader<R>(inner: Debug<R>): Debug<BufReader<R>> {
	return {
		fmt: (reader, formatter) =>
			finishDebugStruct(
				fieldDebugStruct(
					fieldDebugStruct(debugStruct(formatter, "BufReader"), "reader", reader.inner, inner),
					"buffer",
					`${reader.filled - reader.pos}/${reader.buf.length}`,
					{ fmt: (text: string, shown) => writeStrFormatter(shown, text) },
				),
			),
	};
}
