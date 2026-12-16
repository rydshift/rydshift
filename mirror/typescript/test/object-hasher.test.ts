import { describe, expect, it } from "vitest";
import { type HasherRecord, objectHasher, ofHybrid } from "../src/hash/forwarding.ts";
import { cell } from "../src/lang/ref.ts";
import type { Slice } from "../src/vec/indexing.ts";

/** A hasher of the program's, which sums the bytes it is given. */
interface Summed {
	sum: bigint;
}

const summing: HasherRecord<Summed, number | bigint> = {
	write(target: Summed, bytes: Slice<number>): undefined {
		for (const byte of bytes) {
			target.sum += BigInt(byte);
		}
		return undefined;
	},
	finish: (target: Summed) => target.sum,
};

interface SummedObject {
	readonly data: Summed;
	readonly vtable: HasherRecord<Summed, number | bigint>;
}

describe("the record of a `dyn Hasher`", () => {
	it("hashes through the object, or through a place of it a field lends", () => {
		const record = objectHasher<SummedObject, number | bigint>((object) => object.vtable);
		const object: SummedObject = { data: { sum: 0n }, vtable: summing };
		ofHybrid(object, record).writeU32(0x01020304);
		expect(object.data.sum).toBe(10n);
		const lent = cell(object);
		ofHybrid(lent, record).writeU32(0x01020304);
		expect(ofHybrid(lent, record).finish()).toBe(20n);
	});
});
