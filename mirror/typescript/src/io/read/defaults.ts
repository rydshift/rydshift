// `io::Read`, `io::BufRead` and `io::Seek`: the records of an impl and Rust's defaults of the
// methods an impl leaves out. A `&mut String` a read appends to is the place of the string, plain
// text or a string object.
import type { Result } from "../../result/result.ts";
import { err, ok } from "../../result/result.ts";
import { BYTE_LAYOUT, intoBytes } from "../../string/bytes.ts";
import { RustString } from "../../string/rust-string.ts";
import { extendFromSlice } from "../../vec/basics.ts";
import { capacity, made } from "../../vec/capacity.ts";
import { arrayOf, length, type MutSlice, set, type Slice, sliceMut } from "../../vec/indexing.ts";
import { reserve } from "../../vec/room.ts";
import { FORMATTED, LITERAL, panic } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import { IO_READ_BUF_ADVANCE, IO_READ_EXACT_SLICE, IO_READ_PROBE } from "../../lang/std-locations.ts";
import type { ByteCount } from "../count.ts";
import { IoError, kind } from "../error.ts";
import { defaultReadVectored } from "../vectored.ts";

/** What `read_to_string` and `read_line` append to: the place of a string, plain text or a
 * string object that keeps its capacity. */
export interface TextBuffer {
	v: string | RustString;
}

/** How the program holds a string a read makes: plain text, or a string object that keeps its
 * capacity. */
export interface TextHolding<T extends string | RustString> {
	empty(): T;
	/** What a read appended to the text `empty` made, which is of the same holding. */
	held(text: string | RustString): T;
}

export const PLAIN_TEXT: TextHolding<string> = {
	empty: () => "",
	held: (text) => {
		if (typeof text === "string") return text;
		throw new TypeError("a read of plain text appended a string object");
	},
};

export const TEXT_OBJECTS: TextHolding<RustString> = {
	empty: () => new RustString("", 0, 0),
	held: (text) => {
		if (text instanceof RustString) return text;
		throw new TypeError("a read of a string object appended plain text");
	},
};

/** The record of an impl of `io::Read`, each method taking the reader as its `&mut self` is held,
 * and counting as `Count`: the runtime's in numbers, the program's as it holds a `usize`. */
export interface IoReadRecord<R, Count = ByteCount> {
	read(reader: R, buf: MutSlice<number>): Result<Count, IoError>;
	/** `read_buf`, into `buf`, which `cursor` says is initialized or not, as Rust's cursor says
	 * of the buffer it lends; it leaves `cursor` as the read leaves the buffer. */
	readBuf(reader: R, buf: MutSlice<number>, cursor: ReadCursor): Result<Count, IoError>;
	/** `read_vectored`, into the buffers each an `IoSliceMut` views. */
	readVectored(reader: R, buffers: MutSlice<MutSlice<number>>): Result<Count, IoError>;
	isReadVectored(reader: R): boolean;
	readExact(reader: R, buf: MutSlice<number>): Result<undefined, IoError>;
	readToEnd(reader: R, buf: number[]): Result<Count, IoError>;
	readToString(reader: R, buf: TextBuffer): Result<Count, IoError>;
}

/** What `read_buf`'s `BorrowedCursor` says of the buffer it lends: whether every byte of it is
 * initialized, which Rust's default `read_buf` makes it, with zeros, before it reads. */
export interface ReadCursor {
	init: boolean;
}

/** `default_read_buf`: the buffer zeroed where it is not initialized, then read into; a count
 * past it fails the cursor's `advance_checked`. It takes only the `read` it calls, so a record
 * whose `readBuf` hands itself here is typed by its `read`. */
export function defaultReadBuf<R, Count extends number | bigint>(
	record: { read(reader: R, buf: MutSlice<number>): Result<Count, IoError> },
	reader: R,
	buf: MutSlice<number>,
	cursor: ReadCursor,
): Result<Count, IoError> {
	if (!cursor.init) {
		for (let index = 0; index < length(buf); index += 1) set(buf, index, 0);
		cursor.init = true;
	}
	const read = record.read(reader, buf);
	if (read.ok && read.value > length(buf)) {
		panic("assertion failed: n <= init_unfilled", LITERAL, "report", stdAt(IO_READ_BUF_ADVANCE));
	}
	return read;
}

/** The record of an impl of `io::BufRead`, counting as `Count`. */
export interface BufReadRecord<R, Count = ByteCount> {
	fillBuf(reader: R): Result<Slice<number>, IoError>;
	consume(reader: R, amount: Count): undefined;
	readUntil(reader: R, byte: number, buf: number[]): Result<Count, IoError>;
	skipUntil(reader: R, byte: number): Result<Count, IoError>;
	readLine(reader: R, buf: TextBuffer): Result<Count, IoError>;
}

/** `io::SeekFrom`, as the program holds the enum, its offsets of `Position`. */
export type SeekFrom<Position = bigint> =
	| { readonly tag: "Start"; readonly 0: Position }
	| { readonly tag: "End"; readonly 0: Position }
	| { readonly tag: "Current"; readonly 0: Position };

/** The record of an impl of `io::Seek`, its positions and offsets of `Position`: the runtime's
 * bigints, the program's as it holds a `u64`. */
export interface SeekRecord<S, Position = bigint> {
	seek(stream: S, from: SeekFrom<Position>): Result<Position, IoError>;
	rewind(stream: S): Result<undefined, IoError>;
	streamPosition(stream: S): Result<Position, IoError>;
	seekRelative(stream: S, offset: Position): Result<undefined, IoError>;
}

export const OK: Result<undefined, IoError> = Object.freeze({ ok: true, value: undefined });

/** `Error::READ_EXACT_EOF`. */
export function readExactEof(): IoError {
	return new IoError({ tag: "SimpleMessage", kind: "UnexpectedEof", message: "failed to fill whole buffer" });
}

/** `Error::INVALID_UTF8`. */
export function invalidUtf8(): IoError {
	return new IoError({ tag: "SimpleMessage", kind: "InvalidData", message: "stream did not contain valid UTF-8" });
}

const decoder = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** The text `bytes` are, where they are UTF-8. */
export function utf8(bytes: readonly number[]): string | undefined {
	try {
		return decoder.decode(Uint8Array.from(bytes));
	} catch {
		return undefined;
	}
}

/**
 * Bytes appended to the string `buf` holds by `fill`, kept where they are UTF-8 and cut off with
 * an `INVALID_UTF8` error otherwise, as `append_to_string` does: the error `fill` gives first,
 * and the capacity the bytes grew the string's buffer to either way.
 */
export function appendToString<Count>(buf: TextBuffer, fill: (bytes: number[]) => Result<Count, IoError>): Result<Count, IoError> {
	const held = buf.v;
	const old = held instanceof RustString ? held : new RustString(held, 0, 0);
	const bytes = held instanceof RustString ? intoBytes(held) : made<number, typeof BYTE_LAYOUT>([], BYTE_LAYOUT, 0);
	const start = bytes.length;
	const filled = fill(bytes);
	const text = utf8(bytes.slice(start));
	if (text === undefined) {
		bytes.length = start;
		if (held instanceof RustString) buf.v = new RustString(old.text, old.len, capacity(bytes), old.buffer);
		return filled.ok ? err(invalidUtf8()) : filled;
	}
	buf.v = held instanceof RustString ? new RustString(old.text + text, bytes.length, capacity(bytes), old.buffer) : held + text;
	return filled;
}

/** `bytes` copied into the front of `buf`. */
export function copyInto(buf: MutSlice<number>, bytes: readonly number[]): undefined {
	for (let index = 0; index < bytes.length; index += 1) set(buf, index, bytes[index] ?? 0);
	return undefined;
}

/** `BufRead`'s default `read_until`: what the reader buffers, up to and with `byte`. */
export function defaultReadUntil<R>(record: BufReadRecord<R>, reader: R, byte: number, buf: number[]): Result<number, IoError> {
	let read = 0;
	for (;;) {
		const available = record.fillBuf(reader);
		if (!available.ok) {
			if (kind(available.error) === "Interrupted") continue;
			return available;
		}
		const bytes = arrayOf(available.value);
		const found = bytes.indexOf(byte);
		const used = found < 0 ? bytes.length : found + 1;
		extendFromSlice(buf, bytes.slice(0, used));
		record.consume(reader, used);
		read += used;
		if (found >= 0 || used === 0) return ok(read);
	}
}

/** `BufRead`'s default `skip_until`. */
export function defaultSkipUntil<R>(record: BufReadRecord<R>, reader: R, byte: number): Result<number, IoError> {
	let read = 0;
	for (;;) {
		const available = record.fillBuf(reader);
		if (!available.ok) {
			if (kind(available.error) === "Interrupted") continue;
			return available;
		}
		const bytes = arrayOf(available.value);
		const found = bytes.indexOf(byte);
		const used = found < 0 ? bytes.length : found + 1;
		record.consume(reader, used);
		read += used;
		if (found >= 0 || used === 0) return ok(read);
	}
}

/** `BufRead`'s default `read_line`: `read_until` a newline, appended where it is UTF-8. */
export function defaultReadLine<R>(record: BufReadRecord<R>, reader: R, buf: TextBuffer): Result<ByteCount, IoError> {
	return appendToString(buf, (bytes) => record.readUntil(reader, 0x0a, bytes));
}

/** `Read`'s default `read_exact`: reads until the slice is full, `Interrupted` tried again; a
 * count past what is left fails its slice. */
export function defaultReadExact<R>(record: IoReadRecord<R, number | bigint>, reader: R, buf: MutSlice<number>): Result<undefined, IoError> {
	let rest: MutSlice<number> = buf;
	while (length(rest) > 0) {
		const read = record.read(reader, rest);
		if (!read.ok) {
			if (kind(read.error) === "Interrupted") continue;
			return read;
		}
		const count = read.value;
		if (count === 0 || count === 0n) return err(readExactEof());
		if (count > length(rest)) {
			panic(
				`range start index ${count} out of range for slice of length ${length(rest)}`,
				FORMATTED,
				"report",
				stdAt(IO_READ_EXACT_SLICE),
			);
		}
		rest = sliceMut(rest, Number(count), length(rest));
	}
	return OK;
}

const DEFAULT_BUF_SIZE = 8 * 1024;
const PROBE_SIZE = 32;

/** A read of up to 32 bytes into a buffer of its own, appended to `buf`, `Interrupted` tried
 * again; a count past the probe fails its slice. */
function smallProbeRead<R>(record: IoReadRecord<R, number | bigint>, reader: R, buf: number[]): Result<number, IoError> {
	const probe: number[] = new Array<number>(PROBE_SIZE).fill(0);
	for (;;) {
		const read = record.read(reader, probe);
		if (!read.ok) {
			if (kind(read.error) === "Interrupted") continue;
			return read;
		}
		if (read.value > PROBE_SIZE) {
			panic(
				`range end index ${read.value} out of range for slice of length ${PROBE_SIZE}`,
				FORMATTED,
				"report",
				stdAt(IO_READ_PROBE),
			);
		}
		const count = Number(read.value);
		extendFromSlice(buf, probe.slice(0, count));
		return ok(count);
	}
}

/**
 * `Read`'s default `read_to_end`: every byte left, read into the vector's spare room, which grows
 * as Rust's does, probing with small reads where the vector has little room, and reading more
 * at a time as long reads fill it. The spare room's initialized bytes are kept as a read left
 * them, so the next read into them sees them as it does in Rust.
 */
export function defaultReadToEnd<R>(record: IoReadRecord<R, number | bigint>, reader: R, buf: number[], sizeHint?: number): Result<number, IoError> {
	const startLen = buf.length;
	const startCap = capacity(buf);
	let maxReadSize = sizeHint === undefined
		? DEFAULT_BUF_SIZE
		: Math.ceil((sizeHint + 1024) / DEFAULT_BUF_SIZE) * DEFAULT_BUF_SIZE;
	// The spare room's bytes past the length up to `init_until`.
	let initialized: number[] = [];
	if ((sizeHint === undefined || sizeHint === 0) && capacity(buf) - buf.length < PROBE_SIZE) {
		const read = smallProbeRead(record, reader, buf);
		if (!read.ok) return read;
		if (read.value === 0) return ok(0);
	}
	for (;;) {
		if (capacity(buf) - buf.length < PROBE_SIZE && capacity(buf) === startCap) {
			const read = smallProbeRead(record, reader, buf);
			if (!read.ok) return read;
			if (read.value === 0) return ok(buf.length - startLen);
			initialized = [];
			continue;
		}
		if (capacity(buf) - buf.length < PROBE_SIZE) {
			reserve(buf, PROBE_SIZE, undefined);
			initialized = [];
		}
		const bufLen = initialized.length > PROBE_SIZE
			? initialized.length
			: Math.min(maxReadSize, capacity(buf) - buf.length);
		const wasInit = initialized.length >= bufLen;
		const spare: number[] = wasInit ? initialized.slice(0, bufLen) : new Array<number>(bufLen).fill(0);
		const cursor: ReadCursor = { init: wasInit };
		let result: Result<number | bigint, IoError>;
		for (;;) {
			result = record.readBuf(reader, spare, cursor);
			if (!result.ok && kind(result.error) === "Interrupted") continue;
			break;
		}
		// A count is within the window: `read_buf` fails a count past it.
		const bytesRead = result.ok ? Number(result.value) : 0;
		const isInit = cursor.init;
		initialized = isInit ? spare.slice(bytesRead) : initialized.slice(bytesRead);
		extendFromSlice(buf, spare.slice(0, bytesRead));
		if (!result.ok) return result;
		if (bytesRead === 0) return ok(buf.length - startLen);
		if (sizeHint === undefined) {
			if (!isInit) maxReadSize = Number.MAX_SAFE_INTEGER;
			else if (bytesRead === maxReadSize) maxReadSize = Math.min(maxReadSize * 2, Number.MAX_SAFE_INTEGER);
		}
	}
}

/** `Read`'s default `read_to_string`: `read_to_end` into the string's buffer, kept where it is
 * UTF-8. */
export function defaultReadToString<R>(
	record: IoReadRecord<R, number | bigint>,
	reader: R,
	buf: TextBuffer,
	sizeHint?: number,
): Result<number, IoError> {
	return appendToString(buf, (bytes) => defaultReadToEnd(record, reader, bytes, sizeHint));
}

/** `Read`'s defaults of a crate's impl that writes only `read`. */
export function readDefaults<R>(read: (reader: R, buf: MutSlice<number>) => Result<number, IoError>): IoReadRecord<R> {
	const record: IoReadRecord<R> = {
		read,
		readBuf: (reader, buf, cursor) => defaultReadBuf(record, reader, buf, cursor),
		readVectored: (reader, buffers) => defaultReadVectored(record, reader, buffers),
		isReadVectored: () => false,
		readExact: (reader, buf) => defaultReadExact(record, reader, buf),
		readToEnd: (reader, buf) => defaultReadToEnd(record, reader, buf),
		readToString: (reader, buf) => defaultReadToString(record, reader, buf),
	};
	return record;
}

/** `Seek`'s defaults of a crate's impl that writes only `seek`. */
export function defaultRewind<S>(record: SeekRecord<S>, stream: S): Result<undefined, IoError> {
	const moved = record.seek(stream, { tag: "Start", 0: 0n });
	return moved.ok ? OK : moved;
}

export function defaultStreamPosition<S>(record: SeekRecord<S>, stream: S): Result<bigint, IoError> {
	return record.seek(stream, { tag: "Current", 0: 0n });
}

export function defaultSeekRelative<S>(record: SeekRecord<S>, stream: S, offset: bigint): Result<undefined, IoError> {
	const moved = record.seek(stream, { tag: "Current", 0: offset });
	return moved.ok ? OK : moved;
}
