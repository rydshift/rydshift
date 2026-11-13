// The codecs of the library's buffered readers and writers a worker's message carries: what each
// wraps, its buffer with its room, and where it is in it, as a move of one hands them on; and the
// errors a writer's `into_inner` gives, as what they hold.
import { BufReader } from "../io/buffered/reader.ts";
import { type BufWriter, IntoInnerError, withCapacityBufWriter, WriterPanicked } from "../io/buffered/writer.ts";
import { LineWriter } from "../io/buffered/line-writer.ts";
import type { IoError } from "../io/error.ts";
import type { Reach } from "../io/read/adapters.ts";
import type { IoWriteRecord } from "../io/write.ts";
import { capacity } from "../vec/capacity.ts";
import { of, type Reader, readU32, readU8, type Wire, type Writer, writeU32, writeU8 } from "./wire.ts";

/** Bytes, as their count and each byte. */
function writeBytesOf(writer: Writer, bytes: readonly number[]): undefined {
	writeU32(writer, bytes.length);
	for (const byte of bytes) writeU8(writer, byte);
}

function readBytesOf(reader: Reader): number[] {
	const count = readU32(reader);
	const bytes: number[] = [];
	for (let index = 0; index < count; index += 1) bytes.push(readU8(reader));
	return bytes;
}

/** A `BufReader`: what it reads, its buffer, and what of that is read ahead and initialized. */
export function bufReader<R>(inner: Wire<R>): Wire<BufReader<R>> {
	return of<BufReader<R>>({
		encode(writer, value) {
			inner.encode(writer, value.inner);
			writeBytesOf(writer, value.buf);
			writeU32(writer, value.pos);
			writeU32(writer, value.filled);
			writeU8(writer, value.initialized ? 1 : 0);
		},
		decode(reader) {
			const made = new BufReader(inner.decode(reader), readBytesOf(reader));
			made.pos = readU32(reader);
			made.filled = readU32(reader);
			made.initialized = readU8(reader) === 1;
			return made;
		},
	});
}

/**
 * A `BufWriter`: what it writes to, its buffer's room and bytes, and whether its writer panicked.
 * It writes through `record`, reaching what it holds as `reach` lends it.
 */
export function bufWriter<W, H>(inner: Wire<W>, record: IoWriteRecord<H>, reach: Reach<W, H>): Wire<BufWriter<W>> {
	return of<BufWriter<W>>({
		encode(writer, value) {
			inner.encode(writer, value.inner);
			writeU32(writer, capacity(value.buf));
			writeBytesOf(writer, value.buf);
			writeU8(writer, value.panicked ? 1 : 0);
		},
		decode(reader) {
			const held = inner.decode(reader);
			const made = withCapacityBufWriter(readU32(reader), held, record, reach);
			made.buf.push(...readBytesOf(reader));
			made.panicked = readU8(reader) === 1;
			return made;
		},
	});
}

/** A `LineWriter`: the `BufWriter` it is. */
export function lineWriter<W, H>(inner: Wire<W>, record: IoWriteRecord<H>, reach: Reach<W, H>): Wire<LineWriter<W>> {
	const buffered = bufWriter(inner, record, reach);
	return of<LineWriter<W>>({
		encode(writer, value) {
			buffered.encode(writer, value.inner);
		},
		decode(reader) {
			return new LineWriter(buffered.decode(reader));
		},
	});
}

/** An `IntoInnerError`: the writer, and the error flushing it gave. */
export function intoInnerError<W>(held: Wire<W>, error: Wire<IoError>): Wire<IntoInnerError<W>> {
	return of<IntoInnerError<W>>({
		encode(writer, value) {
			held.encode(writer, value.writer);
			error.encode(writer, value.error);
		},
		decode(reader) {
			return new IntoInnerError(held.decode(reader), error.decode(reader));
		},
	});
}

/** A `WriterPanicked`: the bytes the panicked writer left. */
export const writerPanicked: Wire<WriterPanicked> = {
	encode(writer, value) {
		writeBytesOf(writer, value.buf);
	},
	decode(reader) {
		return new WriterPanicked(readBytesOf(reader));
	},
};
