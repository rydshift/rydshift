// `io::copy`, as `generic_copy` copies (`alloc/src/io/copy/generic.rs`): by the reader's buffer
// where it holds one of `DEFAULT_BUF_SIZE` bytes or more and no smaller than the writer's, and by
// the writer's otherwise. A byte slice and a deque are held in memory and always copy themselves;
// a `BufReader` decides as it copies, by its capacity against the writer's priority.

import { madeCount } from "../count.ts";
import { clear as clearDeque } from "../../collections/vec-deque/moves.ts";
import { asSlices, type VecDeque } from "../../collections/vec-deque/vec-deque.ts";
import type { Ref } from "../../lang/ref.ts";
import type { Result } from "../../result/result.ts";
import { ok } from "../../result/result.ts";
import { capacity } from "../../vec/capacity.ts";
import { length, type MutSlice, type Slice, sliceMut } from "../../vec/indexing.ts";
import { kind, type IoError } from "../error.ts";
import { type BufReader, bufferBufReader, discardBuffer } from "../buffered/reader.ts";
import { type BufWriter, BufWriterWrite, flushBuf } from "../buffered/writer.ts";
import type { IoWriteRecord } from "../write.ts";
import type { IoReadRecord, ReadCursor } from "./defaults.ts";

const DEFAULT_BUF_SIZE = 8 * 1024;

/** `stack_buffer_copy`: through a buffer of `DEFAULT_BUF_SIZE` bytes, uninitialized until a read
 * initializes it, which each read then sees as the last one left it. */
export function copy<R, W>(reader: R, read: IoReadRecord<R>, writer: W, write: IoWriteRecord<W>): Result<bigint, IoError> {
	const chunk: number[] = new Array<number>(DEFAULT_BUF_SIZE).fill(0);
	const cursor: ReadCursor = { init: false };
	let copied = 0n;
	for (;;) {
		const taken = read.readBuf(reader, chunk, cursor);
		if (!taken.ok) {
			if (kind(taken.error) === "Interrupted") continue;
			return taken;
		}
		const count = madeCount(taken.value);
		if (count === 0) return ok(copied);
		copied += BigInt(count);
		const written = write.writeAll(writer, chunk.slice(0, count));
		if (!written.ok) return written;
	}
}

/** A byte slice copies itself whole. */
export function copySlice<W>(reader: Ref<Slice<number>>, writer: W, write: IoWriteRecord<W>): Result<bigint, IoError> {
	const len = length(reader.v);
	const written = write.writeAll(writer, reader.v);
	if (!written.ok) return written;
	reader.v = sliceMut(reader.v, len, len);
	return ok(BigInt(len));
}

/** A deque copies its two runs whole by one `write_all_vectored`, then empties. */
export function copyDeque<W>(deque: VecDeque<number>, writer: W, write: IoWriteRecord<W>): Result<bigint, IoError> {
	const len = deque.len;
	const [front, back] = asSlices(deque);
	const written = write.writeAllVectored(writer, [front, back]);
	if (!written.ok) return written;
	clearDeque(deque);
	return ok(BigInt(len));
}

/** A vector of bytes has the reader read to its end into it. */
export function copyToVec<R>(reader: R, read: IoReadRecord<R>, vec: number[]): Result<bigint, IoError> {
	const taken = read.readToEnd(reader, vec);
	return taken.ok ? ok(BigInt(taken.value)) : taken;
}

/** A `BufWriter` of `DEFAULT_BUF_SIZE` bytes or more has the reader read into its spare room,
 * flushing it where less than that is spare; a smaller one copies through a stack buffer. The
 * room's bytes are kept as Rust's vector keeps them: uninitialized until a read initializes them,
 * then as reads and flushes left them. */
export function copyToBufWriter<R, W>(reader: R, read: IoReadRecord<R>, writer: BufWriter<W>): Result<bigint, IoError> {
	if (capacity(writer.buf) < DEFAULT_BUF_SIZE) return copy(reader, read, writer, BufWriterWrite);
	const memory: number[] = new Array<number>(capacity(writer.buf)).fill(0);
	for (let index = 0; index < writer.buf.length; index += 1) memory[index] = writer.buf[index] ?? 0;
	// Whether the spare room is initialized, as a read that gave bytes left it.
	let init = false;
	let copied = 0n;
	for (;;) {
		const filled = writer.buf.length;
		if (memory.length - filled >= DEFAULT_BUF_SIZE) {
			const spare: MutSlice<number> = sliceMut(memory, filled, memory.length);
			const cursor: ReadCursor = { init };
			const taken = read.readBuf(reader, spare, cursor);
			if (!taken.ok) {
				if (kind(taken.error) === "Interrupted") continue;
				return taken;
			}
			if (taken.value === 0) return ok(copied);
			init = cursor.init;
			copied += BigInt(taken.value);
			for (let index = 0; index < taken.value; index += 1) writer.buf.push(memory[filled + index] ?? 0);
		} else {
			const flushed = flushBuf(writer);
			for (let index = 0; index < writer.buf.length; index += 1) memory[index] = writer.buf[index] ?? 0;
			if (!flushed.ok) return flushed;
		}
	}
}

/** How a writer copies, where a `BufReader` asks: its priority, and its own copy. */
export interface CopyWriter<W> {
	priority(writer: W): number;
	copyFrom<R>(writer: W, write: IoWriteRecord<W>, reader: R, read: IoReadRecord<R>): Result<bigint, IoError>;
}

export const UNBUFFERED_COPY: CopyWriter<unknown> = {
	priority: () => 0,
	copyFrom: (writer, write, reader, read) => copy(reader, read, writer, write),
};

export const VEC_COPY: CopyWriter<number[]> = {
	priority: (vec) => capacity(vec) - vec.length,
	copyFrom: (vec, _write, reader, read) => copyToVec(reader, read, vec),
};

export const BUF_WRITER_COPY: CopyWriter<BufWriter<unknown>> = {
	priority: (writer) => capacity(writer.buf),
	copyFrom: (writer, _write, reader, read) => copyToBufWriter(reader, read, writer),
};

/** A `BufReader` copies through its buffer where it holds `DEFAULT_BUF_SIZE` bytes or more and no
 * fewer than the writer's priority: each read of nothing fills it, and what it holds is written
 * whole and discarded; otherwise the writer copies. */
export function copyFromBufReader<I, W>(
	reader: BufReader<I>,
	read: IoReadRecord<BufReader<I>>,
	writer: W,
	write: IoWriteRecord<W>,
	spec: CopyWriter<W>,
): Result<bigint, IoError> {
	const priority = reader.buf.length;
	if (!(priority >= DEFAULT_BUF_SIZE && priority >= spec.priority(writer))) {
		return spec.copyFrom(writer, write, reader, read);
	}
	let copied = 0n;
	for (;;) {
		const filled = read.read(reader, []);
		if (!filled.ok) {
			if (kind(filled.error) === "Interrupted") continue;
			return filled;
		}
		const ahead = bufferBufReader(reader);
		if (ahead.length === 0) return ok(copied);
		const written = write.writeAll(writer, ahead);
		if (!written.ok) return written;
		copied += BigInt(ahead.length);
		discardBuffer(reader);
	}
}
