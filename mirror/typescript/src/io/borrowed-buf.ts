// `BorrowedBuf`, a buffer filled from its start that tracks whether the rest of it is
// initialized, and `BorrowedCursor`, what writes the part of one not yet filled, as Rust's
// `core::io::borrowed_buf` keeps them; and `read_buf` and `read_buf_exact` into a cursor.

import { DebugBool } from "../bool/bool.ts";
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import { LITERAL, panic } from "../lang/panic.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	BORROWED_CURSOR_APPEND,
	BORROWED_CURSOR_UNFILLED_BUF_REPLACED,
	IO_READ_BUF_ADVANCE,
} from "../lang/std-locations.ts";
import type { Debug } from "../lang/traits.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { checked, length, type MutSlice, set, type Slice, sliceMut } from "../vec/indexing.ts";
import { type IoError, kind } from "./error.ts";
import { readExactEof, type ReadCursor } from "./read/defaults.ts";

/** The elements it lends, how many of them are filled, and whether the rest is initialized. */
export class BorrowedBuf<T> {
	constructor(
		readonly buf: MutSlice<T>,
		public filled: number,
		public init: boolean,
	) {}
}

/** What writes the part of `buf` not yet filled. */
export class BorrowedCursor<T> {
	constructor(readonly buf: BorrowedBuf<T>) {}
}

/** `From<&mut [T]>`: a buffer whose every element is initialized. */
export function fromInit<T>(slice: MutSlice<T>): BorrowedBuf<T> {
	return new BorrowedBuf(slice, 0, true);
}

/** `From<&mut [MaybeUninit<T>]>`: a buffer none of which is known to be initialized. */
export function fromUninit<T>(slice: MutSlice<T>): BorrowedBuf<T> {
	return new BorrowedBuf(slice, 0, false);
}

/** `From<BorrowedCursor>`: the part the cursor's buffer has not filled, as a buffer of its own. */
export function fromCursor<T>(cursor: BorrowedCursor<T>): BorrowedBuf<T> {
	const { buf } = cursor;
	return new BorrowedBuf(sliceMut(buf.buf, buf.filled, length(buf.buf)), 0, buf.init);
}

export function capacity<T>(buffer: BorrowedBuf<T>): number {
	return length(buffer.buf);
}

export function len<T>(buffer: BorrowedBuf<T>): number {
	return buffer.filled;
}

export function isInit<T>(buffer: BorrowedBuf<T>): boolean {
	return buffer.init;
}

/** `filled`, `filled_mut`, `into_filled` and `into_filled_mut`: the part filled. */
export function filled<T>(buffer: BorrowedBuf<T>): MutSlice<T> {
	return sliceMut(buffer.buf, 0, buffer.filled);
}

export function unfilled<T>(buffer: BorrowedBuf<T>): BorrowedCursor<T> {
	return new BorrowedCursor(buffer);
}

export function clear<T>(buffer: BorrowedBuf<T>): BorrowedBuf<T> {
	buffer.filled = 0;
	return buffer;
}

export function setInit<T>(buffer: BorrowedBuf<T>): BorrowedBuf<T> {
	buffer.init = true;
	return buffer;
}

/** `reborrow`: a cursor of the same buffer. */
export function cursorReborrow<T>(cursor: BorrowedCursor<T>): BorrowedCursor<T> {
	return new BorrowedCursor(cursor.buf);
}

export function cursorCapacity<T>(cursor: BorrowedCursor<T>): number {
	return length(cursor.buf.buf) - cursor.buf.filled;
}

/** `written`: how much of the buffer is filled, as Rust's counts it. */
export function cursorWritten<T>(cursor: BorrowedCursor<T>): number {
	return cursor.buf.filled;
}

export function cursorIsInit<T>(cursor: BorrowedCursor<T>): boolean {
	return cursor.buf.init;
}

export function cursorSetInit<T>(cursor: BorrowedCursor<T>): undefined {
	cursor.buf.init = true;
	return undefined;
}

/** `as_mut`: the part not yet filled. */
export function cursorAsMut<T>(cursor: BorrowedCursor<T>): MutSlice<T> {
	return sliceMut(cursor.buf.buf, cursor.buf.filled, length(cursor.buf.buf));
}

/** `advance_checked`: `count` more filled, of what is known to be initialized. */
export function cursorAdvanceChecked<T>(cursor: BorrowedCursor<T>, count: number): BorrowedCursor<T> {
	const initUnfilled = cursor.buf.init ? cursorCapacity(cursor) : 0;
	if (count > initUnfilled) panic("assertion failed: n <= init_unfilled", LITERAL, "report", stdAt(IO_READ_BUF_ADVANCE));
	cursor.buf.filled += count;
	return cursor;
}

export function cursorAdvance<T>(cursor: BorrowedCursor<T>, count: number): BorrowedCursor<T> {
	cursor.buf.filled += count;
	return cursor;
}

/** `append`: `values` copied into the part not yet filled, which then is. */
export function cursorAppend<T>(cursor: BorrowedCursor<T>, values: Slice<T>): undefined {
	if (cursorCapacity(cursor) < length(values)) {
		panic("assertion failed: self.capacity() >= buf.len()", LITERAL, "report", stdAt(BORROWED_CURSOR_APPEND));
	}
	const start = cursor.buf.filled;
	for (let index = 0; index < length(values); index += 1) set(cursor.buf.buf, start + index, checked(values, index));
	cursor.buf.filled += length(values);
	return undefined;
}

/** `with_unfilled_buf`: what `make` makes of the part not filled as a buffer of its own, whose
 * filling and initializing the cursor's buffer then takes on. A buffer of other elements put in
 * its place is a panic. */
export function cursorWithUnfilledBuf<T, R>(cursor: BorrowedCursor<T>, make: (buffer: BorrowedBuf<T>) => R): R {
	const buffer = fromCursor(cursor);
	const lent = buffer.buf;
	const made = make(buffer);
	if (buffer.buf !== lent) {
		panic(
			"assertion failed: core::ptr::eq(prev_ptr, buf.buf)",
			LITERAL,
			"report",
			stdAt(BORROWED_CURSOR_UNFILLED_BUF_REPLACED),
		);
	}
	cursor.buf.init = buffer.init;
	cursor.buf.filled += buffer.filled;
	return made;
}

/** `ensure_init`: the part not yet filled, each element its default where the buffer did not
 * know it initialized. */
export function cursorEnsureInit<T>(cursor: BorrowedCursor<T>, made: () => T): MutSlice<T> {
	const rest = cursorAsMut(cursor);
	if (!cursor.buf.init) {
		for (let index = 0; index < length(rest); index += 1) set(rest, index, made());
		cursor.buf.init = true;
	}
	return rest;
}

/** How a reader's record reads into a buffer its cursor says is initialized or not. */
interface ReadsBuf<R, Count> {
	readBuf(reader: R, buf: MutSlice<number>, cursor: ReadCursor): Result<Count, IoError>;
}

/** `Read::read_buf`: as many bytes as the reader gives into what `cursor` has not filled. */
export function readBuf<R, Count extends number | bigint>(
	reader: R,
	record: ReadsBuf<R, Count>,
	cursor: BorrowedCursor<number>,
): Result<undefined, IoError> {
	const told: ReadCursor = { init: cursor.buf.init };
	const read = record.readBuf(reader, cursorAsMut(cursor), told);
	if (!read.ok) return read;
	if (told.init) cursor.buf.init = true;
	cursor.buf.filled += Number(read.value);
	return ok(undefined);
}

/** `Read::read_buf_exact`: reads until `cursor` has no room, an `UnexpectedEof` where a read
 * fills none of it; an interrupted read is read again. */
export function readBufExact<R, Count extends number | bigint>(
	reader: R,
	record: ReadsBuf<R, Count>,
	cursor: BorrowedCursor<number>,
): Result<undefined, IoError> {
	while (cursorCapacity(cursor) > 0) {
		const before = cursorWritten(cursor);
		const read = readBuf(reader, record, cursor);
		if (!read.ok) {
			if (kind(read.error) === "Interrupted") continue;
			return read;
		}
		if (cursorWritten(cursor) === before) return err(readExactEof());
	}
	return ok(undefined);
}

/** `BorrowedBuf { init, filled, capacity }`, as Rust's writes it. */
function debugState<T>(buffer: BorrowedBuf<T>, formatter: Formatter): FmtResult {
	const fields = fieldDebugStruct(fieldDebugStruct(debugStruct(formatter, "BorrowedBuf"), "init", buffer.init, DebugBool), "filled", buffer.filled, DebugUsize);
	return finishDebugStruct(fieldDebugStruct(fields, "capacity", capacity(buffer), DebugUsize));
}

export const DebugBorrowedBuf: Debug<BorrowedBuf<unknown>> = { fmt: debugState };

/** `BorrowedCursor { buf: BorrowedBuf { .. } }`. */
export const DebugBorrowedCursor: Debug<BorrowedCursor<unknown>> = {
	fmt: (cursor, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "BorrowedCursor"), "buf", cursor.buf, DebugBorrowedBuf)),
};
