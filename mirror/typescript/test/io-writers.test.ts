import { describe, expect, it } from "vitest";
import { Formatter, toString } from "../src/fmt/fmt.ts";
import { Display, fromKind } from "../src/io/error.ts";
import { defaultWriteAll, type IoWriteRecord, SliceWrite, VecWrite } from "../src/io/write.ts";
import { defaultWriteAllVectored, defaultWriteVectored } from "../src/io/vectored.ts";
import { wideWrites } from "../src/io/held.ts";
import { ref } from "../src/lang/ref.ts";
import type { MutSlice } from "../src/vec/indexing.ts";
import { err, ok } from "../src/result/result.ts";

/** A writer that takes at most `limit` bytes a call, failing once with `Interrupted` first. */
function partial(limit: number): { record: IoWriteRecord<number[]>; calls: () => number } {
	let calls = 0;
	let interrupted = false;
	const record: IoWriteRecord<number[]> = {
		write: (writer, bytes) => {
			calls += 1;
			if (!interrupted) {
				interrupted = true;
				return err(fromKind("Interrupted"));
			}
			const taken = Array.from(bytes).slice(0, limit);
			writer.push(...taken);
			return ok(taken.length);
		},
		flush: () => ok(undefined),
		writeAll: (writer, bytes) => defaultWriteAll(record, writer, bytes),
		writeVectored: (writer, buffers) => defaultWriteVectored(record, writer, buffers),
		isWriteVectored: () => false,
		writeAllVectored: (writer, buffers) => defaultWriteAllVectored(record, writer, buffers),
		writeFmt: () => ok(undefined),
	};
	return { record, calls: () => calls };
}

describe("io::Write's defaults and the runtime's writers", () => {
	it("writes every byte by write, trying an interrupted write again", () => {
		const { record, calls } = partial(2);
		const sink: number[] = [];
		expect(record.writeAll(sink, [1, 2, 3, 4, 5]).ok).toBe(true);
		expect(sink).toEqual([1, 2, 3, 4, 5]);
		expect(calls()).toBe(4);
	});

	it("fails with WriteZero where a write takes nothing", () => {
		const { record } = partial(0);
		const result = record.writeAll([], [1]);
		if (result.ok) throw new Error("a write that takes nothing succeeded");
		const formatter = new Formatter();
		Display.fmt(result.error, formatter);
		expect(toString(formatter)).toBe("failed to write whole buffer");
	});

	it("pushes a vector's bytes and counts them, as a bigint where asked", () => {
		const sink: number[] = [];
		expect(VecWrite.write(sink, [7, 8])).toEqual(ok(2));
		expect(wideWrites(VecWrite).write(sink, [9])).toEqual(ok(1n));
		expect(sink).toEqual([7, 8, 9]);
	});
});

describe("SliceWrite", () => {
	it("writes at the front of the slice and leaves it to what it did not fill", () => {
		const storage = [0, 0, 0, 0];
		let slice: MutSlice<number> = storage;
		const writer = ref<MutSlice<number>>(() => slice, (value) => { slice = value; });
		expect(SliceWrite.write(writer, [1, 2, 3])).toEqual({ ok: true, value: 3 });
		expect(slice.length).toBe(1);
		const full = SliceWrite.writeAll(writer, [4, 5]);
		expect(full.ok).toBe(false);
		expect(slice.length).toBe(0);
		expect(storage).toEqual([1, 2, 3, 4]);
	});
});
