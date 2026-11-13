import { describe, expect, it } from "vitest";
import { kind, fromKind } from "../src/io/error.ts";
import { heldReach } from "../src/io/read/adapters.ts";
import { bufReaderHint, sliceHint } from "../src/io/read/hints.ts";
import { withCapacityBufReader } from "../src/io/buffered/reader.ts";
import {
	BufWriterWrite, dropBufWriter, intoInnerBufWriter, intoPartsBufWriter, withCapacityBufWriter,
} from "../src/io/buffered/writer.ts";
import { LineWriterWrite, withCapacityLineWriter } from "../src/io/buffered/line-writer.ts";
import { defaultWriteAll, type IoWriteRecord } from "../src/io/write.ts";
import { defaultWriteAllVectored, defaultWriteVectored } from "../src/io/vectored.ts";
import { capacity } from "../src/vec/capacity.ts";
import { err, ok } from "../src/result/result.ts";

/** A writer of each call's bytes as one entry, which takes at most `accepted` bytes in all and
 * fails past them, or panics in every write where `panics`. */
function recording(accepted: number, panics = false): IoWriteRecord<string[]> {
	let room = accepted;
	const record: IoWriteRecord<string[]> = {
		write: (writer, bytes) => {
			if (panics) throw new Error("the writer panicked");
			if (room === 0) return err(fromKind("Other"));
			const taken = Array.from(bytes).slice(0, room);
			room -= taken.length;
			writer.push(String.fromCharCode(...taken));
			return ok(taken.length);
		},
		flush: () => ok(undefined),
		writeAll: (writer, bytes) => defaultWriteAll(record, writer, bytes),
		writeVectored: (writer, buffers) => defaultWriteVectored(record, writer, buffers),
		isWriteVectored: () => false,
		writeAllVectored: (writer, buffers) => defaultWriteAllVectored(record, writer, buffers),
		writeFmt: () => ok(undefined),
	};
	return record;
}

function written(): string[] {
	return [];
}

const bytes = (text: string) => Array.from(text, (char) => char.charCodeAt(0));

describe("a BufWriter", () => {
	it("holds back what fits and writes straight what fills its buffer", () => {
		const writer = withCapacityBufWriter(5, written(), recording(100), heldReach);
		BufWriterWrite.writeAll(writer, bytes("ab"));
		BufWriterWrite.writeAll(writer, bytes("cd"));
		expect(writer.inner).toEqual([]);
		BufWriterWrite.writeAll(writer, bytes("efghij"));
		expect(writer.inner).toEqual(["abcd", "efghij"]);
		expect(capacity(writer.buf)).toBe(5);
	});

	it("gives back the error and itself, its buffer what was not written, where a flush fails", () => {
		const writer = withCapacityBufWriter(8, written(), recording(3), heldReach);
		BufWriterWrite.writeAll(writer, bytes("abcdef"));
		const given = intoInnerBufWriter(writer);
		expect(given.ok).toBe(false);
		if (given.ok) return;
		expect(kind(given.error.error)).toBe("Other");
		expect(String.fromCharCode(...given.error.writer.buf)).toBe("def");
	});

	it("flushes nothing as it drops after its writer panicked, and reports what it held", () => {
		const writer = withCapacityBufWriter(4, written(), recording(100, true), heldReach);
		BufWriterWrite.writeAll(writer, bytes("ab"));
		expect(() => BufWriterWrite.flush(writer)).toThrow("the writer panicked");
		expect(writer.panicked).toBe(true);
		dropBufWriter(writer);
		const [, held] = intoPartsBufWriter(writer);
		expect(held.ok).toBe(false);
	});
});

describe("a LineWriter", () => {
	it("writes whole lines through and holds back the line not ended", () => {
		const writer = withCapacityLineWriter(16, written(), recording(100), heldReach);
		LineWriterWrite.writeAll(writer, bytes("partial"));
		expect(writer.inner.inner).toEqual([]);
		LineWriterWrite.writeAll(writer, bytes(" line\nnext"));
		expect(writer.inner.inner).toEqual(["partial line\n"]);
		expect(String.fromCharCode(...writer.inner.buf)).toBe("next");
	});
});

describe("a BufReader's size hint", () => {
	it("counts what it read ahead with what its reader hints", () => {
		const reader = withCapacityBufReader(4, [1, 2, 3]);
		reader.pos = 1;
		reader.filled = 3;
		expect(bufReaderHint(sliceHint)(reader)).toEqual([5, 5]);
	});
});
