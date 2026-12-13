// `io::LineWriter<W>`: a `BufWriter` written through `LineWriterShim`'s rules, so whole lines go
// to the writer it wraps at once and a partial line waits in the buffer, as Rust's writes them.

import { type ByteCount, withinLength } from "../count.ts";
import { placedWrites } from "../places.ts";
import { defaultWriteAllVectored } from "../vectored.ts";
import { writeVectoredLineWriter } from "./vectored.ts";
import { debugStruct, fieldDebugStruct, finishNonExhaustiveDebugStruct } from "../../fmt/builders.ts";
import type { Arguments } from "../../fmt/arguments.ts";
import { writeStrFormatter } from "../../fmt/fmt.ts";
import { FORMATTED, panic } from "../../lang/panic.ts";
import { stdAt } from "../../lang/std-site.ts";
import { LINE_WRITER_SHIM_TAIL } from "../../lang/std-locations.ts";
import type { Debug } from "../../lang/traits.ts";
import type { Ref } from "../../lang/ref.ts";
import type { Result } from "../../result/result.ts";
import { err, ok } from "../../result/result.ts";
import { capacity } from "../../vec/capacity.ts";
import { arrayOf, type Slice } from "../../vec/indexing.ts";
import type { IoError } from "../error.ts";
import type { Reach } from "../read/adapters.ts";
import { OK } from "../read/defaults.ts";
import { defaultWriteFmt, type IoWriteRecord } from "../write.ts";
import {
	type BufWriter, dropBufWriter, flushBuf, flushBufWriter, getMutRefBufWriter, IntoInnerError, intoInnerBufWriter,
	withCapacityBufWriter, writeAllBufWriter, writeBufWriter, writeToBuf,
} from "./writer.ts";

const NEWLINE = 0x0a;

export class LineWriter<W> {
	constructor(readonly inner: BufWriter<W>) {}
}

export function withCapacityLineWriter<W, H>(
	capacityValue: number,
	inner: W,
	record: IoWriteRecord<H>,
	reach: Reach<W, H>,
): LineWriter<W> {
	return new LineWriter(withCapacityBufWriter(capacityValue, inner, record, reach));
}

/** `LineWriter::new`: lines are seldom long, so its buffer is a kibibyte. */
export function newLineWriter<W, H>(inner: W, record: IoWriteRecord<H>, reach: Reach<W, H>): LineWriter<W> {
	return withCapacityLineWriter(1024, inner, record, reach);
}

export function getRefLineWriter<W>(writer: LineWriter<W>): W {
	return writer.inner.inner;
}

export function getMutRefLineWriter<W>(writer: LineWriter<W>): Ref<W> {
	return getMutRefBufWriter(writer.inner);
}

/** `into_inner`: its `BufWriter`'s, the error's writer this line writer again. */
export function intoInnerLineWriter<W>(writer: LineWriter<W>): Result<W, IntoInnerError<LineWriter<W>>> {
	const inner = intoInnerBufWriter(writer.inner);
	return inner.ok ? inner : err(new IntoInnerError(writer, inner.error.error));
}

/** The drop of a line writer: its `BufWriter`'s flush. */
export function flushOnDropLineWriter<W>(writer: LineWriter<W>): undefined {
	return dropBufWriter(writer.inner);
}

function lastNewline(bytes: readonly number[]): number {
	return bytes.lastIndexOf(NEWLINE);
}

/** `flush_if_completed_line`: what is buffered flushed where it ends a line. */
export function flushIfCompletedLine<W>(buffer: BufWriter<W>): Result<undefined, IoError> {
	return buffer.buf.at(-1) === NEWLINE ? flushBuf(buffer) : OK;
}

function write<W>(writer: LineWriter<W>, bytes: Slice<number>): Result<ByteCount, IoError> {
	const buffer = writer.inner;
	const all = arrayOf(bytes);
	const newline = lastNewline(all);
	if (newline < 0) {
		const flushed = flushIfCompletedLine(buffer);
		return flushed.ok ? writeBufWriter(buffer, bytes) : flushed;
	}
	const newlineEnd = newline + 1;
	const flushedBuffer = flushBuf(buffer);
	if (!flushedBuffer.ok) return flushedBuffer;
	const written = buffer.target.write(all.slice(0, newlineEnd));
	if (!written.ok) return written;
	const flushed = written.value;
	if (flushed === 0) return ok(0);
	let tail: number[];
	let start: number;
	const room = capacity(buffer.buf);
	// A count at or past the newline slices what was handed from it, which fails past its end.
	if (typeof flushed === "bigint" || flushed >= newlineEnd) {
		start = withinLength(flushed, all.length, (count) =>
			panic(
				`range start index ${count} out of range for slice of length ${all.length}`,
				FORMATTED,
				"report",
				stdAt(LINE_WRITER_SHIM_TAIL),
			),
		);
		tail = all.slice(start);
		if (tail.length >= room) return ok(start);
	} else if (newlineEnd - flushed <= room) {
		start = flushed;
		tail = all.slice(flushed, newlineEnd);
	} else {
		start = flushed;
		const scanned = all.slice(flushed).slice(0, room);
		const inScan = lastNewline(scanned);
		tail = inScan < 0 ? scanned : scanned.slice(0, inScan + 1);
	}
	return ok(start + writeToBuf(buffer, tail));
}

function writeAll<W>(writer: LineWriter<W>, bytes: Slice<number>): Result<undefined, IoError> {
	const buffer = writer.inner;
	const all = arrayOf(bytes);
	const newline = lastNewline(all);
	if (newline < 0) {
		const flushed = flushIfCompletedLine(buffer);
		return flushed.ok ? writeAllBufWriter(buffer, bytes) : flushed;
	}
	const lines = all.slice(0, newline + 1);
	const tail = all.slice(newline + 1);
	if (buffer.buf.length === 0) {
		const written = buffer.target.writeAll(lines);
		if (!written.ok) return written;
	} else {
		const buffered = writeAllBufWriter(buffer, lines);
		if (!buffered.ok) return buffered;
		const flushed = flushBuf(buffer);
		if (!flushed.ok) return flushed;
	}
	return writeAllBufWriter(buffer, tail);
}

/** The record of `Write` of every `LineWriter`. */
export const LineWriterWrite: IoWriteRecord<LineWriter<unknown> | Ref<LineWriter<unknown>>> = placedWrites<LineWriter<unknown>, ByteCount>({
	write,
	writeVectored: (writer, buffers) => writeVectoredLineWriter(writer, buffers),
	// What the writer it wraps says.
	isWriteVectored: (writer) => writer.inner.target.isWriteVectored(),
	flush: (writer) => flushBufWriter(writer.inner),
	writeAll,
	writeAllVectored: (writer, buffers) => defaultWriteAllVectored(LineWriterWrite, writer, buffers),
	writeFmt: (writer, argumentsValue: Arguments) => defaultWriteFmt(LineWriterWrite, writer, argumentsValue),
});

/** `Debug`: the writer, and how much of the buffer is filled of its capacity, and no more. */
export function debugLineWriter<W>(inner: Debug<W>): Debug<LineWriter<W>> {
	const counted: Debug<string> = { fmt: (text, formatter) => writeStrFormatter(formatter, text) };
	return {
		fmt: (writer, formatter) =>
			finishNonExhaustiveDebugStruct(
				fieldDebugStruct(
					fieldDebugStruct(debugStruct(formatter, "LineWriter"), "writer", writer.inner.inner, inner),
					"buffer",
					`${writer.inner.buf.length}/${capacity(writer.inner.buf)}`,
					counted,
				),
			),
	};
}
