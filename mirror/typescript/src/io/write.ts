// `io::Write`: the record of an impl, Rust's defaults of the methods an impl leaves out, and the
// records of the standard library's writers the runtime holds: a vector of bytes, a mutable
// slice of them and the standard streams.
import { type Arguments, asStr } from "../fmt/arguments.ts";
import type { VecDeque } from "../collections/vec-deque/vec-deque.ts";
import { pushBack, reserve as reserveDeque } from "../collections/vec-deque/vec-deque.ts";
import { DEFAULT_SPEC, FmtError, type FmtResult, Formatter, OK_UNIT, writeFmt as formatInto } from "../fmt/fmt.ts";
import { STREAM_DID_NOT } from "../fmt/text.ts";
import { FORMATTED, LITERAL, panic } from "../lang/panic.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Result } from "../result/index.ts";
import { err, ok } from "../result/result.ts";
import { extendFromSlice } from "../vec/basics.ts";
import { arrayOf, length, type MutSlice, set, type Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import type { Ref } from "../lang/ref.ts";
import { IoError, kind, writeAllEof } from "./error.ts";
import type { Cursor, Sink } from "./read/readers.ts";
import { capacity } from "../vec/capacity.ts";
import { reserve } from "../vec/room.ts";
import { flushStdout, writeBytes, writeCount, writeFmt as streamWriteFmt } from "./io.ts";
import { defaultWriteAllVectored, eachWrittenWhole, totalLength } from "./vectored.ts";

/**
 * The record of an impl of `io::Write`, each method taking the writer as its `&mut self` is
 * held. `Count` is how the program holds a `usize`: the runtime's records count in numbers.
 */
export interface IoWriteRecord<W, Count = number> {
	write(writer: W, bytes: Slice<number>): Result<Count, IoError>;
	/** `write_vectored`, of the buffers each an `IoSlice` views. */
	writeVectored(writer: W, buffers: Slice<Slice<number>>): Result<Count, IoError>;
	isWriteVectored(writer: W): boolean;
	flush(writer: W): Result<undefined, IoError>;
	writeAll(writer: W, bytes: Slice<number>): Result<undefined, IoError>;
	/** `write_all_vectored`, which may move the caller's buffers past what it wrote. */
	writeAllVectored(writer: W, buffers: MutSlice<Slice<number>>): Result<undefined, IoError>;
	writeFmt(writer: W, argumentsValue: Arguments): Result<undefined, IoError>;
}

const OK: Result<undefined, IoError> = Object.freeze({ ok: true, value: undefined });
const encoder = new TextEncoder();

/**
 * `write_all`'s default: `write` until every byte is taken, an `Interrupted` error tried again,
 * a write that takes nothing failing with `WriteZero`. Nothing is written of no bytes.
 */
export function defaultWriteAll<W>(record: IoWriteRecord<W, number | bigint>, writer: W, bytes: Slice<number>): Result<undefined, IoError> {
	let rest = arrayOf(bytes);
	while (rest.length > 0) {
		const written = record.write(writer, rest);
		if (!written.ok) {
			if (kind(written.error) === "Interrupted") continue;
			return written;
		}
		const count = Number(written.value);
		if (count === 0) return err(writeAllEof());
		if (count > rest.length) {
			return panic(
				`range start index ${written.value} out of range for slice of length ${rest.length}`,
				FORMATTED,
				"report",
				stdLocations().text.ioWriteAllSlice,
			);
		}
		rest = rest.slice(count);
	}
	return OK;
}

/**
 * `write_fmt`'s default: each piece the formatter writes by `write_all`, the first error of the
 * writer given back, and a panic where an implementation failed on its own while the writer did
 * not, as Rust's adapter does.
 */
export function defaultWriteFmt<W>(record: IoWriteRecord<W, number | bigint>, writer: W, argumentsValue: Arguments): Result<undefined, IoError> {
	const text = asStr(argumentsValue);
	if (text !== null) return record.writeAll(writer, Array.from(encoder.encode(text)));
	let failure: IoError | undefined;
	const piece = (written: string): FmtResult => {
		const result = record.writeAll(writer, Array.from(encoder.encode(written)));
		if (result.ok) return OK_UNIT;
		failure = result.error;
		return { ok: false, error: new FmtError() };
	};
	const result = formatInto(new Formatter(DEFAULT_SPEC, { writeStr: piece, writeChar: piece }), argumentsValue);
	if (result.ok) return OK;
	if (failure !== undefined) return err(failure);
	return panic(STREAM_DID_NOT, LITERAL, "report", stdLocations().text.ioWriteFmtFormatterError);
}

/** `impl io::Write for Vec<u8>`: every byte pushed, which never fails; a run of buffers pushed
 * after room for all of them is reserved at once. */
function vecWriteVectored(writer: number[], buffers: Slice<Slice<number>>): Result<number, IoError> {
	const total = totalLength(buffers);
	reserve(writer, total, undefined);
	for (const buffer of arrayOf(buffers)) extendFromSlice(writer, buffer);
	return ok(total);
}

export const VecWrite: IoWriteRecord<number[]> = {
	write: (writer, bytes) => {
		extendFromSlice(writer, bytes);
		return ok(bytes.length);
	},
	writeVectored: vecWriteVectored,
	isWriteVectored: () => true,
	flush: () => OK,
	writeAll: (writer, bytes) => {
		extendFromSlice(writer, bytes);
		return OK;
	},
	writeAllVectored: (writer, buffers) => {
		vecWriteVectored(writer, buffers);
		return OK;
	},
	writeFmt: (writer, argumentsValue) => defaultWriteFmt(VecWrite, writer, argumentsValue),
};

/** `impl io::Write for VecDeque<u8>`: as `Extend<&u8>` of a slice's iterator, room for every byte
 * at once, then each pushed at the back, which never fails. */
function extendBytes(writer: VecDeque<number>, bytes: Slice<number>): undefined {
	reserveDeque(writer, length(bytes), undefined);
	for (const byte of arrayOf(bytes)) pushBack(writer, byte);
	return undefined;
}

function dequeWriteVectored(writer: VecDeque<number>, buffers: Slice<Slice<number>>): Result<number, IoError> {
	const total = totalLength(buffers);
	reserveDeque(writer, total, undefined);
	for (const buffer of arrayOf(buffers)) extendBytes(writer, buffer);
	return ok(total);
}

export const VecDequeWrite: IoWriteRecord<VecDeque<number>> = {
	write: (writer, bytes) => {
		extendBytes(writer, bytes);
		return ok(length(bytes));
	},
	writeVectored: dequeWriteVectored,
	isWriteVectored: () => true,
	flush: () => OK,
	writeAll: (writer, bytes) => {
		extendBytes(writer, bytes);
		return OK;
	},
	writeAllVectored: (writer, buffers) => {
		dequeWriteVectored(writer, buffers);
		return OK;
	},
	writeFmt: (writer, argumentsValue) => defaultWriteFmt(VecDequeWrite, writer, argumentsValue),
};

/** The bytes of `bytes` the slice `writer` holds has room for, written at its front, and the slice left to the rest. */
function fillSlice(writer: Ref<MutSlice<number>>, bytes: Slice<number>): number {
	const target = writer.v;
	const source = arrayOf(bytes);
	const amount = Math.min(target.length, source.length);
	for (let index = 0; index < amount; index += 1) set(target, index, source[index] ?? 0);
	writer.v = target instanceof SliceMut
		? new SliceMut(target.array, target.start + amount, target.end)
		: new SliceMut(target, amount, target.length);
	return amount;
}

/** `impl io::Write for &mut [u8]`: what the slice has room for, `write_all` failing once it is full. */
export const SliceWrite: IoWriteRecord<Ref<MutSlice<number>>> = {
	write: (writer, bytes) => ok(fillSlice(writer, bytes)),
	// Each buffer written in turn until the slice is full.
	writeVectored: (writer, buffers) => {
		let written = 0;
		for (const buffer of arrayOf(buffers)) {
			written += fillSlice(writer, buffer);
			if (length(writer.v) === 0) break;
		}
		return ok(written);
	},
	isWriteVectored: () => true,
	flush: () => OK,
	writeAll: (writer, bytes) => fillSlice(writer, bytes) === bytes.length ? OK : err(writeAllEof()),
	writeAllVectored: (writer, buffers) => eachWrittenWhole((held, bytes) => ok(fillSlice(held, bytes)), writer, buffers),
	writeFmt: (writer, argumentsValue) => defaultWriteFmt(SliceWrite, writer, argumentsValue),
};

function streamRecord(error: boolean): IoWriteRecord<unknown> {
	return {
		write: (writer, bytes) => {
			return writeCount(writer, bytes, error);
		},
		// A stream writes every buffer at once, which its raw handle takes whole.
		writeVectored: (writer, buffers) => writeCount(writer, arrayOf(buffers).flatMap((buffer) => arrayOf(buffer)), error),
		isWriteVectored: () => true,
		writeAllVectored: (writer, buffers) => defaultWriteAllVectored(
			{ writeVectored: (held: unknown, run: Slice<Slice<number>>) => writeCount(held, arrayOf(run).flatMap((buffer) => arrayOf(buffer)), error) },
			writer,
			buffers,
		),
		flush: () => {
			if (!error) flushStdout();
			return OK;
		},
		writeAll: (writer, bytes) => writeBytes(writer, bytes, error),
		writeFmt: (writer, argumentsValue) => streamWriteFmt(writer, argumentsValue, error),
	};
}

/** `io::Write` of standard output's handle and its lock. */
export const StdoutWrite: IoWriteRecord<unknown> = streamRecord(false);
/** `io::Write` of standard error's handle and its lock. */
export const StderrWrite: IoWriteRecord<unknown> = streamRecord(true);

/** `Write` of a cursor of a vector, or of a `&mut` of one: the bytes written at its place, the
 * vector grown and padded with zeros up to the place first, as `vec_write_all` does. */
export const CursorVecWrite: IoWriteRecord<Cursor<number[]>> = {
	write(cursor, bytes) {
		const written = cursorVecWriteAll(cursor, bytes);
		return written.ok ? ok(bytes.length) : written;
	},
	writeVectored: (cursor, buffers) => cursorVecWriteAll(cursor, arrayOf(buffers).flatMap((buffer) => arrayOf(buffer))),
	isWriteVectored: () => true,
	flush: () => OK,
	writeAll(cursor, bytes) {
		const written = cursorVecWriteAll(cursor, bytes);
		return written.ok ? OK : written;
	},
	writeAllVectored(cursor, buffers) {
		const written = cursorVecWriteAll(cursor, arrayOf(buffers).flatMap((buffer) => arrayOf(buffer)));
		return written.ok ? OK : written;
	},
	writeFmt: (cursor, argumentsValue) => defaultWriteFmt(CursorVecWrite, cursor, argumentsValue),
};

const USIZE_LIMIT = BigInt(Number.MAX_SAFE_INTEGER);

function cursorVecWriteAll(cursor: Cursor<number[]>, bytes: Slice<number>): Result<number, IoError> {
	const vec = cursor.inner;
	if (cursor.pos > USIZE_LIMIT) {
		return err(new IoError({
			tag: "SimpleMessage",
			kind: "InvalidInput",
			message: "cursor position exceeds maximum possible vector length",
		}));
	}
	const pos = Number(cursor.pos);
	const source = arrayOf(bytes);
	const desired = pos + source.length;
	if (desired > capacity(vec)) reserve(vec, desired - vec.length, undefined);
	while (vec.length < pos) vec.push(0);
	for (let index = 0; index < source.length; index += 1) vec[pos + index] = source[index] ?? 0;
	cursor.pos += BigInt(source.length);
	return ok(source.length);
}

/** `Write` of a cursor of a mutable slice, an array or a boxed slice: what fits from its place,
 * which never grows, `write_all` failing where it does not all fit. */
export const CursorSliceWrite: IoWriteRecord<Cursor<MutSlice<number>>> = {
	write: (cursor, bytes) => ok(cursorSliceWrite(cursor, bytes)),
	// Each buffer written in turn until one does not fit whole.
	writeVectored: (cursor, buffers) => {
		let written = 0;
		for (const buffer of arrayOf(buffers)) {
			const taken = cursorSliceWrite(cursor, buffer);
			written += taken;
			if (taken < length(buffer)) break;
		}
		return ok(written);
	},
	isWriteVectored: () => true,
	flush: () => OK,
	writeAll: (cursor, bytes) => (cursorSliceWrite(cursor, bytes) < bytes.length ? err(writeAllEof()) : OK),
	writeAllVectored: (cursor, buffers) => eachWrittenWhole((held, bytes) => ok(cursorSliceWrite(held, bytes)), cursor, buffers),
	writeFmt: (cursor, argumentsValue) => defaultWriteFmt(CursorSliceWrite, cursor, argumentsValue),
};

function cursorSliceWrite(cursor: Cursor<MutSlice<number>>, bytes: Slice<number>): number {
	const target = cursor.inner;
	const pos = cursor.pos < BigInt(target.length) ? Number(cursor.pos) : target.length;
	const source = arrayOf(bytes);
	const amount = Math.min(source.length, target.length - pos);
	for (let index = 0; index < amount; index += 1) set(target, pos + index, source[index] ?? 0);
	cursor.pos += BigInt(amount);
	return amount;
}

/** `Write` of `io::Sink` and `io::Empty`: every byte taken, none kept, and nothing formatted. */
export const SinkWrite: IoWriteRecord<Sink> = {
	write: (_sink, bytes) => ok(bytes.length),
	writeVectored: (_sink, buffers) => ok(totalLength(buffers)),
	isWriteVectored: () => true,
	flush: () => OK,
	writeAll: () => OK,
	writeAllVectored: () => OK,
	writeFmt: () => OK,
};
