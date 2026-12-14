// Vectored io: `IoSlice` and `IoSliceMut`, each the slice of bytes it views, moved past what a read
// or a write took as Rust moves them, and Rust's defaults of `read_vectored`, `write_vectored`
// and `write_all_vectored`, which an impl that leaves them out has.

import { LITERAL, panic } from "../lang/panic.ts";
import { ref, type Ref } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	IO_SLICES_ADVANCE,
	IO_SLICES_MUT_ADVANCE,
	IO_SLICE_ADVANCE,
	IO_SLICE_MUT_ADVANCE,
} from "../lang/std-locations.ts";
import type { Result } from "../result/result.ts";
import { err } from "../result/result.ts";
import { arrayOf, length, type MutSlice, set, type Slice, slice, sliceMut } from "../vec/indexing.ts";
import { type IoError, kind, writeAllEof } from "./error.ts";

const OK: Result<undefined, IoError> = Object.freeze({ ok: true, value: undefined });

/** `IoSlice::advance`: the buffer moved past `count` bytes, which it must hold. */
export function advance(buffer: Ref<Slice<number>>, count: number): undefined {
	if (length(buffer.v) < count) {
		return panic("advancing IoSlice beyond its length", LITERAL, "report", stdAt(IO_SLICE_ADVANCE));
	}
	buffer.v = slice(buffer.v, count, length(buffer.v));
	return undefined;
}

/** `IoSliceMut::advance`: the buffer, still a view of what it borrows, moved past `count` bytes. */
export function advanceMut(buffer: Ref<MutSlice<number>>, count: number): undefined {
	if (length(buffer.v) < count) {
		return panic("advancing IoSliceMut beyond its length", LITERAL, "report", stdAt(IO_SLICE_MUT_ADVANCE));
	}
	buffer.v = sliceMut(buffer.v, count, length(buffer.v));
	return undefined;
}

/** How many of `buffers` `count` bytes pass whole, and what is left of `count` past them. */
function passed(buffers: readonly Slice<number>[], count: number): [number, number] {
	let remove = 0;
	let left = count;
	for (const buffer of buffers) {
		if (left < length(buffer)) break;
		left -= length(buffer);
		remove += 1;
	}
	return [remove, left];
}

/** `IoSlice::advance_slices`: the buffers `count` bytes pass dropped from the front of the run the place
 * holds, and the first left moved past what is left of `count`. */
export function advanceSlices(buffers: Ref<MutSlice<Slice<number>>>, count: number): undefined {
	const [remove, left] = passed(arrayOf(buffers.v), count);
	buffers.v = sliceMut(buffers.v, remove, length(buffers.v));
	if (length(buffers.v) === 0) {
		if (left !== 0) {
			return panic("advancing io slices beyond their length", LITERAL, "report", stdAt(IO_SLICES_ADVANCE));
		}
		return undefined;
	}
	const first = arrayOf(buffers.v)[0] ?? [];
	set(buffers.v, 0, slice(first, left, length(first)));
	return undefined;
}

/** `IoSliceMut::advance_slices`, each buffer left a view of what it borrows. */
export function advanceSlicesMut(buffers: Ref<MutSlice<MutSlice<number>>>, count: number): undefined {
	const [remove, left] = passed(arrayOf(buffers.v), count);
	buffers.v = sliceMut(buffers.v, remove, length(buffers.v));
	if (length(buffers.v) === 0) {
		if (left !== 0) {
			return panic("advancing io slices beyond their length", LITERAL, "report", stdAt(IO_SLICES_MUT_ADVANCE));
		}
		return undefined;
	}
	const first = arrayOf(buffers.v)[0] ?? [];
	set(buffers.v, 0, sliceMut(first, left, length(first)));
	return undefined;
}

/** The first buffer that holds a byte, or none, which `default_read_vectored` and
 * `default_write_vectored` read into or write. */
function firstHeld<T extends Slice<number>>(buffers: Slice<T>): T | number[] {
	return arrayOf(buffers).find((buffer) => length(buffer) > 0) ?? [];
}

/** `Write::write_vectored`'s default: the first buffer that holds a byte written by `write`. */
export function defaultWriteVectored<W, Count>(
	record: { write(writer: W, bytes: Slice<number>): Result<Count, IoError> },
	writer: W,
	buffers: Slice<Slice<number>>,
): Result<Count, IoError> {
	return record.write(writer, firstHeld(buffers));
}

/** `Read::read_vectored`'s default: `read` into the first buffer that holds a byte. */
export function defaultReadVectored<R, Count>(
	record: { read(reader: R, buf: MutSlice<number>): Result<Count, IoError> },
	reader: R,
	buffers: MutSlice<MutSlice<number>>,
): Result<Count, IoError> {
	return record.read(reader, firstHeld(buffers));
}

/**
 * `Write::write_all_vectored`'s default: the buffers moved past what each `write_vectored` took,
 * written until none is left, an `Interrupted` error tried again and a write that takes nothing
 * failing with `WriteZero`. The run handed in is the caller's, whose buffers it moves.
 */
export function defaultWriteAllVectored<W>(
	record: { writeVectored(writer: W, buffers: Slice<Slice<number>>): Result<number | bigint, IoError> },
	writer: W,
	buffers: MutSlice<Slice<number>>,
): Result<undefined, IoError> {
	let rest = buffers;
	const place = ref(() => rest, (value: MutSlice<Slice<number>>) => {
		rest = value;
	});
	advanceSlices(place, 0);
	while (length(rest) > 0) {
		const written = record.writeVectored(writer, rest);
		if (!written.ok) {
			if (kind(written.error) === "Interrupted") continue;
			return written;
		}
		const count = Number(written.value);
		if (count === 0) return err(writeAllEof());
		advanceSlices(place, count);
	}
	return OK;
}

/** `write_all_vectored` of a writer that writes each buffer once, failing where one is not taken
 * whole: `&mut [u8]`'s and a cursor's of a slice. The buffers are not moved. */
export function eachWrittenWhole<W>(
	write: (writer: W, bytes: Slice<number>) => Result<number, IoError>,
	writer: W,
	buffers: Slice<Slice<number>>,
): Result<undefined, IoError> {
	for (const buffer of arrayOf(buffers)) {
		const written = write(writer, buffer);
		if (!written.ok) return written;
		if (written.value < length(buffer)) return err(writeAllEof());
	}
	return OK;
}

/** The most buffers one `writev` or `readv` takes, as the system's `IOV_MAX` bounds them. */
const IOV_MAX = 1024;

/** What one `writev` of `buffers` writes: the bytes of each, one after another. */
export function gathered(buffers: Slice<Slice<number>>): number[] {
	return arrayOf(buffers).slice(0, IOV_MAX).flatMap((buffer) => arrayOf(buffer));
}

/** One `readv` into `buffers`: each filled before the next, by one `read` of as many bytes as they hold. */
export function scattered(
	buffers: MutSlice<MutSlice<number>>,
	read: (into: number[]) => Result<number, IoError>,
): Result<number, IoError> {
	const filled = arrayOf(buffers).slice(0, IOV_MAX);
	const bytes = new Array<number>(filled.reduce((total, buffer) => total + length(buffer), 0)).fill(0);
	const count = read(bytes);
	if (!count.ok) return count;
	let at = 0;
	for (const buffer of filled) {
		for (let index = 0; index < length(buffer) && at < count.value; index += 1, at += 1) set(buffer, index, bytes[at] ?? 0);
	}
	return count;
}

/** The bytes every buffer holds, which a writer that takes them all counts. */
export function totalLength(buffers: Slice<Slice<number>>): number {
	return arrayOf(buffers).reduce((total, buffer) => total + length(buffer), 0);
}
