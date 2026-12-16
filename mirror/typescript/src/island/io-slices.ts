// Buffers of vectored io an island lends the program to read into, as `Read::read_vectored` is
// handed them: each its own bytes, which the program's views are of. What the program wrote goes
// back with what each element views: a buffer's bytes, or bytes of its own.

import type { MutSlice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import { readBytes, readU32, type Reader, writeBytes, writeU32, writeU64, type Writer } from "./wire.ts";

/** The buffers each run of views the island lent was made over, by the run. */
const lentBuffers = new WeakMap<MutSlice<number>[], number[][]>();

/** Where `view` looks: the bytes that hold it, and the run of them it is. */
function viewed(view: MutSlice<number>): [number[], number, number] {
	return view instanceof SliceMut ? [view.array, view.start, view.end] : [view, 0, view.length];
}

export const lentIoSlices = {
	decode(reader: Reader): MutSlice<number>[] {
		const count = readU32(reader);
		const buffers: number[][] = [];
		for (let index = 0; index < count; index += 1) {
			buffers.push(Array.from(readBytes(reader, readU32(reader))));
		}
		const views: MutSlice<number>[] = [...buffers];
		lentBuffers.set(views, buffers);
		return views;
	},
	encode(writer: Writer, views: MutSlice<number>[]): undefined {
		const buffers = lentBuffers.get(views);
		if (buffers === undefined) {
			throw new Error("rydshift: buffers of vectored io the island did not lend");
		}
		for (const buffer of buffers) {
			writeU32(writer, buffer.length);
			writeBytes(writer, Uint8Array.from(buffer));
		}
		writeU32(writer, views.length);
		for (const view of views) {
			const [held, start, end] = viewed(view);
			const buffer = buffers.indexOf(held);
			if (buffer === -1) {
				writeU64(writer, BigInt(buffers.length));
				writeU32(writer, end - start);
				writeBytes(writer, Uint8Array.from(held.slice(start, end)));
			} else {
				writeU64(writer, BigInt(buffer));
				writeU64(writer, BigInt(start));
				writeU64(writer, BigInt(end - start));
			}
		}
	},
};
