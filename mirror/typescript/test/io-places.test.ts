import { describe, expect, it } from "vitest";
import { WriteString } from "../src/fmt/write.ts";
import { bufRead, fmtWrite, ioWrite } from "../src/io/places.ts";
import { SliceBufRead, SliceRead } from "../src/io/read/readers.ts";
import { VecWrite } from "../src/io/write.ts";
import { cell, fieldRef } from "../src/lang/ref.ts";

describe("the records of writing and reading of what generic code lends", () => {
	it("writes to a vector itself and to the place that holds it", () => {
		const held = { 0: [1] };
		VecWrite.writeAll(held[0], [2]);
		VecWrite.writeAll(fieldRef(held, 0), [3]);
		expect(held[0]).toEqual([1, 2, 3]);
	});

	it("writes through any number of borrows of a string", () => {
		const text = cell("a");
		const once = fmtWrite(WriteString);
		const twice = fmtWrite(once);
		once.writeStr(text, "b");
		once.writeStr(cell(text), "c");
		twice.writeStr(cell(text), "d");
		twice.writeStr(cell(cell(text)), "e");
		expect(text.v).toBe("abcde");
	});

	it("writes through a borrow of a borrow of a vector", () => {
		const bytes = [1];
		ioWrite(VecWrite).writeAll(cell(cell(bytes)), [2]);
		expect(bytes).toEqual([1, 2]);
	});

	it("reads by both records of a borrowed buffered reader", () => {
		const slice = cell<number[]>([1, 2, 3]);
		const record = bufRead({ ...SliceBufRead, IoRead: SliceRead });
		record.consume(cell(slice), 1);
		const buf = [0];
		record.IoRead.read(cell(slice), buf);
		expect(buf).toEqual([2]);
		expect(slice.v.length).toBe(1);
	});
});
