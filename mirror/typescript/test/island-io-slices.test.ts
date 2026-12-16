import { describe, expect, it } from "vitest";
import { lentIoSlices } from "../src/island/io-slices.ts";
import { Reader, Writer, writeBytes, writeU32, written } from "../src/island/wire.ts";
import { set, sliceMut } from "../src/vec/indexing.ts";

/** What the island writes as it lends `buffers`. */
function lent(buffers: number[][]): Reader {
	const writer = new Writer();
	writeU32(writer, buffers.length);
	for (const buffer of buffers) {
		writeU32(writer, buffer.length);
		writeBytes(writer, Uint8Array.from(buffer));
	}
	return new Reader(written(writer));
}

describe("buffers of vectored io an island lends", () => {
	it("go back with what the program wrote and what each views", () => {
		const views = lentIoSlices.decode(lent([[0, 0, 0, 0], [9, 9, 9]]));
		const [first, second] = views;
		if (first === undefined || second === undefined) throw new Error("two buffers are lent");
		[1, 2, 3, 4].forEach((byte, index) => set(first, index, byte));
		set(second, 0, 5);
		views[0] = sliceMut(second, 1, 3);
		views[1] = [7, 7];
		const writer = new Writer();
		lentIoSlices.encode(writer, views);
		expect(Array.from(written(writer))).toStrictEqual([
			4, 0, 0, 0, 1, 2, 3, 4,
			3, 0, 0, 0, 5, 9, 9,
			2, 0, 0, 0,
			1, 0, 0, 0, 0, 0, 0, 0, 1, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 0, 0, 0, 0,
			2, 0, 0, 0, 0, 0, 0, 0, 2, 0, 0, 0, 7, 7,
		]);
	});

	it("are refused where the island lent none", () => {
		expect(() => lentIoSlices.encode(new Writer(), [[1]])).toThrow("did not lend");
	});
});
