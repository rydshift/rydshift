// `io::BufWriter<W>`: a writer written through a buffer of its own, as Rust's writes it, the
// writer it wraps reached by the record it was made with, so its drop flushes what it buffered
// through it unless that writer panicked; and the errors a writer given back reports.

import { type ByteCount, withinLength, wrappingAdd } from "../count.ts";
import { placedSeeks, placedWrites } from "../places.ts";
import { defaultWriteAllVectored } from "../vectored.ts";
import { writeVectoredBufWriter } from "./vectored.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../../fmt/builders.ts";
import { type Arguments } from "../../fmt/arguments.ts";
import { pad, writeStrFormatter } from "../../fmt/fmt.ts";
import { FORMATTED, panic } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import { BUF_WRITER_FLUSH_CONSUMED } from "../../lang/std-locations.ts";
import type { Debug, Display } from "../../lang/traits.ts";
import { ref, type Ref } from "../../lang/ref.ts";
import type { Result } from "../../result/result.ts";
import { err, ok } from "../../result/result.ts";
import { BYTE_LAYOUT } from "../../string/bytes.ts";
import { capacity, made } from "../../vec/capacity.ts";
import { arrayOf, length, type Slice } from "../../vec/indexing.ts";
import { Debug as DebugIoError, Display as DisplayIoError, IoError, kind } from "../error.ts";
import type { Reach } from "../read/adapters.ts";
import { defaultRewind, defaultSeekRelative, defaultStreamPosition, OK, type SeekRecord } from "../read/defaults.ts";
import { defaultWriteFmt, type IoWriteRecord } from "../write.ts";
import { DEFAULT_BUF_SIZE } from "./reader.ts";

/** The writer a `BufWriter` wraps, reached by its record. */
export interface InnerWriter {
	write(bytes: Slice<number>): Result<ByteCount, IoError>;
	writeVectored(buffers: Slice<Slice<number>>): Result<ByteCount, IoError>;
	isWriteVectored(): boolean;
	writeAll(bytes: Slice<number>): Result<undefined, IoError>;
	flush(): Result<undefined, IoError>;
}

export class BufWriter<W> {
	/** Whether the inner writer panicked in a write, which leaves the buffer to no flush. */
	panicked = false;
	/** The value of the program's it writes through, while generic code holds the function made of it in its place. */
	kept: { readonly value: W } | undefined = undefined;

	constructor(public inner: W, public buf: number[], readonly target: InnerWriter) {}
}

/** `BufWriter::with_capacity`, which reaches `inner` by `record` as `reach` lends it. */
export function withCapacityBufWriter<W, H>(
	capacityValue: number,
	inner: W,
	record: IoWriteRecord<H>,
	reach: Reach<W, H>,
): BufWriter<W> {
	const held = () => reach(() => (writer.kept === undefined ? writer.inner : writer.kept.value), (value) => {
		if (writer.kept === undefined) writer.inner = value;
		else writer.kept = { value };
	});
	const writer: BufWriter<W> = new BufWriter(inner, made([], BYTE_LAYOUT, capacityValue), {
		write: (bytes) => record.write(held(), bytes),
		writeVectored: (buffers) => record.writeVectored(held(), buffers),
		isWriteVectored: () => record.isWriteVectored(held()),
		writeAll: (bytes) => record.writeAll(held(), bytes),
		flush: () => record.flush(held()),
	});
	return writer;
}

export function newBufWriter<W, H>(inner: W, record: IoWriteRecord<H>, reach: Reach<W, H>): BufWriter<W> {
	return withCapacityBufWriter(DEFAULT_BUF_SIZE, inner, record, reach);
}

/** `flush_buf`: every buffered byte written, those written taken off the front however it ends.
 * The count written adds up as the standard library adds it, wrapping, and a count past the
 * buffer ends the loop as it does. */
export function flushBuf<W>(writer: BufWriter<W>): Result<undefined, IoError> {
	let written: ByteCount = 0;
	try {
		while (typeof written === "number" && written < writer.buf.length) {
			writer.panicked = true;
			const result = writer.target.write(writer.buf.slice(written));
			writer.panicked = false;
			if (!result.ok) {
				if (kind(result.error) === "Interrupted") continue;
				return result;
			}
			const count = result.value;
			if (count === 0) {
				return err(new IoError({ tag: "SimpleMessage", kind: "WriteZero", message: "failed to write the buffered data" }));
			}
			written = wrappingAdd(written, count);
		}
		return OK;
	} finally {
		// What was written is taken off the front, which fails where a write said it wrote more
		// than was buffered, the buffer kept whole.
		const taken = withinLength(written, writer.buf.length, (count) =>
			panic(
				`range start index ${count} out of range for slice of length ${writer.buf.length}`,
				FORMATTED,
				"report",
				stdAt(BUF_WRITER_FLUSH_CONSUMED),
			),
		);
		if (taken > 0) writer.buf.splice(0, taken);
	}
}

export function spare<W>(writer: BufWriter<W>): number {
	return capacity(writer.buf) - writer.buf.length;
}

/** `write_to_buf`: as much of `bytes` as the buffer has room for, and how much. */
export function writeToBuf<W>(writer: BufWriter<W>, bytes: Slice<number>): number {
	const taken = Math.min(spare(writer), length(bytes));
	for (const byte of arrayOf(bytes).slice(0, taken)) writer.buf.push(byte);
	return taken;
}

function buffered<W>(writer: BufWriter<W>, bytes: Slice<number>): undefined {
	for (const byte of arrayOf(bytes)) writer.buf.push(byte);
}

/** A write the buffer would not hold: flushed first, then written straight where it fills the buffer. */
function straight<W, T>(writer: BufWriter<W>, bytes: Slice<number>, written: () => Result<T, IoError>, held: T): Result<T, IoError> {
	if (length(bytes) > spare(writer)) {
		const flushed = flushBuf(writer);
		if (!flushed.ok) return flushed;
	}
	if (length(bytes) >= capacity(writer.buf)) {
		writer.panicked = true;
		const result = written();
		writer.panicked = false;
		return result;
	}
	buffered(writer, bytes);
	return ok(held);
}

export function writeBufWriter<W>(writer: BufWriter<W>, bytes: Slice<number>): Result<ByteCount, IoError> {
	if (length(bytes) < spare(writer)) {
		buffered(writer, bytes);
		return ok(length(bytes));
	}
	return straight<W, ByteCount>(writer, bytes, () => writer.target.write(bytes), length(bytes));
}

export function writeAllBufWriter<W>(writer: BufWriter<W>, bytes: Slice<number>): Result<undefined, IoError> {
	if (length(bytes) < spare(writer)) {
		buffered(writer, bytes);
		return OK;
	}
	return straight<W, undefined>(writer, bytes, () => writer.target.writeAll(bytes), undefined);
}

export function flushBufWriter<W>(writer: BufWriter<W>): Result<undefined, IoError> {
	const flushed = flushBuf(writer);
	return flushed.ok ? writer.target.flush() : flushed;
}

/** The record of `Write` of every `BufWriter`, which reaches its writer by the record it holds. */
export const BufWriterWrite: IoWriteRecord<BufWriter<unknown> | Ref<BufWriter<unknown>>> = placedWrites<BufWriter<unknown>, ByteCount>({
	write: writeBufWriter,
	writeVectored: (writer, buffers) => writeVectoredBufWriter(writer, buffers),
	isWriteVectored: () => true,
	flush: flushBufWriter,
	writeAll: writeAllBufWriter,
	writeAllVectored: (writer, buffers) => defaultWriteAllVectored(BufWriterWrite, writer, buffers),
	writeFmt: (writer, argumentsValue: Arguments) => defaultWriteFmt(BufWriterWrite, writer, argumentsValue),
});

/** `Seek`: what is buffered flushed first. */
export function bufWriterSeek<W, H>(inner: SeekRecord<H>, reach: Reach<W, H>): SeekRecord<BufWriter<W> | Ref<BufWriter<W>>> {
	const record: SeekRecord<BufWriter<W>> = {
		seek(writer, from) {
			const flushed = flushBuf(writer);
			if (!flushed.ok) return flushed;
			return inner.seek(reach(() => writer.inner, (value) => {
				writer.inner = value;
			}), from);
		},
		rewind: (writer) => defaultRewind(record, writer),
		streamPosition: (writer) => defaultStreamPosition(record, writer),
		seekRelative: (writer, offset) => defaultSeekRelative(record, writer, offset),
	};
	return placedSeeks(record);
}

/** The drop of a `BufWriter`: what it buffers flushed, its failure ignored, unless its writer panicked. */
export function dropBufWriter<W>(writer: BufWriter<W>): undefined {
	if (!writer.panicked) flushBuf(writer);
}

export function getRefBufWriter<W>(writer: BufWriter<W>): W {
	return writer.inner;
}

export function getMutRefBufWriter<W>(writer: BufWriter<W>): Ref<W> {
	return ref(() => writer.inner, (value: W) => {
		writer.inner = value;
	});
}

export function bufferBufWriter<W>(writer: BufWriter<W>): number[] {
	return writer.buf;
}

export function capacityBufWriter<W>(writer: BufWriter<W>): number {
	return capacity(writer.buf);
}

/** `WriterPanicked`: what a writer whose inner writer panicked still buffered. */
export class WriterPanicked {
	constructor(readonly buf: number[]) {}
}

/** `into_parts`: the writer, and what is buffered, or a `WriterPanicked` of it. */
export function intoPartsBufWriter<W>(writer: BufWriter<W>): [W, Result<number[], WriterPanicked>] {
	const taken = writer.buf;
	writer.buf = made([], BYTE_LAYOUT, 0);
	return [writer.inner, writer.panicked ? err(new WriterPanicked(taken)) : ok(taken)];
}

/** `IntoInnerError<W>`: the writer a flush failed in, and the error. */
export class IntoInnerError<W> {
	constructor(readonly writer: W, readonly error: IoError) {}
}

/** `into_inner`: what is buffered flushed, then the writer, or the error with this writer. */
export function intoInnerBufWriter<W>(writer: BufWriter<W>): Result<W, IntoInnerError<BufWriter<W>>> {
	const flushed = flushBuf(writer);
	if (!flushed.ok) return err(new IntoInnerError(writer, flushed.error));
	return ok(intoPartsBufWriter(writer)[0]);
}

export function errorIntoInnerError<W>(error: IntoInnerError<W>): IoError {
	return error.error;
}

export function intoInnerIntoInnerError<W>(error: IntoInnerError<W>): W {
	return error.writer;
}

/** `into_error` and `From<IntoInnerError<W>> for io::Error`: the error, the writer dropped by `drop`. */
export function intoErrorIntoInnerError<W>(error: IntoInnerError<W>, drop?: (writer: W) => void): IoError {
	drop?.(error.writer);
	return error.error;
}

export function intoPartsIntoInnerError<W>(error: IntoInnerError<W>): [IoError, W] {
	return [error.error, error.writer];
}

export function intoInnerWriterPanicked(panicked: WriterPanicked): number[] {
	return panicked.buf;
}

/** A field of the buffer as `format_args!("{}/{}")` writes it, whatever the formatter asks. */
const counted: Debug<string> = { fmt: (text, formatter) => writeStrFormatter(formatter, text) };

export function debugBufWriter<W>(inner: Debug<W>): Debug<BufWriter<W>> {
	return {
		fmt: (writer, formatter) =>
			finishDebugStruct(
				fieldDebugStruct(
					fieldDebugStruct(debugStruct(formatter, "BufWriter"), "writer", writer.inner, inner),
					"buffer",
					`${writer.buf.length}/${capacity(writer.buf)}`,
					counted,
				),
			),
	};
}

export const DisplayWriterPanicked: Display<WriterPanicked> = {
	fmt: (_value, formatter) => pad(formatter, "BufWriter inner writer panicked, what data remains unwritten is not known"),
};

export const DebugWriterPanicked: Debug<WriterPanicked> = {
	fmt: (value, formatter) =>
		finishDebugStruct(
			fieldDebugStruct(debugStruct(formatter, "WriterPanicked"), "buffer", `${value.buf.length}/${capacity(value.buf)}`, counted),
		),
};

/** The derived `Debug` of the tuple struct: the writer, then the error. */
export function debugIntoInnerError<W>(inner: Debug<W>): Debug<IntoInnerError<W>> {
	return {
		fmt: (value, formatter) =>
			finishDebugTuple(fieldDebugTuple(fieldDebugTuple(debugTuple(formatter, "IntoInnerError"), value.writer, inner), value.error, DebugIoError)),
	};
}

/** `Display`: the error's. */
export const DisplayIntoInnerError: Display<IntoInnerError<unknown>> = {
	fmt: (value, formatter) => DisplayIoError.fmt(value.error, formatter),
};
