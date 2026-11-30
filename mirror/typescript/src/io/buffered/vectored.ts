// The vectored writes of a `BufWriter` and a `LineWriter`, as Rust's write a run of buffers: a
// `BufWriter` buffers them where they fit and writes them straight where they fill it, by the
// inner writer's vectored write where it has one, and a `LineWriter` writes every buffer up to the
// last that ends a line straight and buffers what follows, as `LineWriterShim` does.

import { type ByteCount, wrappingAdd } from "../count.ts";
import type { Result } from "../../result/result.ts";
import { ok } from "../../result/result.ts";
import { capacity } from "../../vec/capacity.ts";
import { arrayOf, length, type Slice } from "../../vec/indexing.ts";
import type { IoError } from "../error.ts";
import { type BufWriter, flushBuf, spare, writeToBuf } from "./writer.ts";
import { flushIfCompletedLine, type LineWriter, LineWriterWrite } from "./line-writer.ts";

/** Most buffers `LineWriterShim` scans for a line's end. */
const MAX_BUFS_TO_SCAN = 1024;

function pushed<W>(writer: BufWriter<W>, bytes: Slice<number>): undefined {
	for (const byte of arrayOf(bytes)) writer.buf.push(byte);
}

/** `BufWriter::write_vectored`. */
export function writeVectoredBufWriter<W>(writer: BufWriter<W>, buffers: Slice<Slice<number>>): Result<ByteCount, IoError> {
	const list = arrayOf(buffers);
	if (writer.target.isWriteVectored()) {
		let total = 0;
		for (const buffer of list) {
			total += length(buffer);
			if (total > spare(writer) && writer.buf.length > 0) {
				const flushed = flushBuf(writer);
				if (!flushed.ok) return flushed;
			}
			if (total >= capacity(writer.buf)) {
				writer.panicked = true;
				const written = writer.target.writeVectored(buffers);
				writer.panicked = false;
				return written;
			}
		}
		for (const buffer of list) pushed(writer, buffer);
		return ok(total);
	}
	const first = list.findIndex((buffer) => length(buffer) > 0);
	const held = list[first];
	if (held === undefined) return ok(0);
	if (length(held) > spare(writer)) {
		const flushed = flushBuf(writer);
		if (!flushed.ok) return flushed;
	}
	if (length(held) >= capacity(writer.buf)) {
		writer.panicked = true;
		const written = writer.target.write(held);
		writer.panicked = false;
		return written;
	}
	pushed(writer, held);
	let total = length(held);
	for (const buffer of list.slice(first + 1)) {
		if (length(buffer) > spare(writer)) break;
		pushed(writer, buffer);
		total += length(buffer);
	}
	return ok(total);
}

/** `LineWriterShim::write_vectored`. */
export function writeVectoredLineWriter<W>(writer: LineWriter<W>, buffers: Slice<Slice<number>>): Result<ByteCount, IoError> {
	const buffer = writer.inner;
	const list = arrayOf(buffers);
	if (!buffer.target.isWriteVectored()) {
		const held = list.find((part) => length(part) > 0);
		return held === undefined ? ok(0) : LineWriterWrite.write(writer, held);
	}
	const scanned = list.slice(0, MAX_BUFS_TO_SCAN);
	let last = -1;
	for (let index = scanned.length - 1; index >= 0; index -= 1) {
		if (arrayOf(scanned[index] ?? []).includes(0x0a)) {
			last = index;
			break;
		}
	}
	if (last < 0) {
		const completed = flushIfCompletedLine(buffer);
		if (!completed.ok) return completed;
		return writeVectoredBufWriter(buffer, scanned);
	}
	const flushedBuffer = flushBuf(buffer);
	if (!flushedBuffer.ok) return flushedBuffer;
	const lines = scanned.slice(0, last + 1);
	const written = buffer.target.writeVectored(lines);
	if (!written.ok) return written;
	const flushed = written.value;
	if (flushed === 0) return ok(0);
	let linesLength = 0;
	for (const line of lines) {
		linesLength += length(line);
		if (flushed < linesLength) return ok(flushed);
	}
	let buffered = 0;
	for (const part of scanned.slice(last + 1)) {
		if (length(part) === 0) continue;
		const taken = writeToBuf(buffer, part);
		if (taken === 0) break;
		buffered += taken;
	}
	return ok(wrappingAdd(flushed, buffered));
}
