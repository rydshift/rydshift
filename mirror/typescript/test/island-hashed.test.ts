import { describe, expect, it } from "vitest";
import { capacity, insert, withCapacityAndHasher } from "../src/collections/hash-map/hash-map.ts";
import { NEON, WIDE } from "../src/collections/hash-map/raw/group.ts";
import { HashSet } from "../src/collections/hash-set/hash-set.ts";
import { writeI32 } from "../src/hash/hash.ts";
import { BuildHasherRandomState, RandomState } from "../src/hash/random.ts";
import { u8 } from "../src/island/codec.ts";
import { randomState } from "../src/island/messages.ts";
import { hashMap, hashSet } from "../src/island/collections.ts";
import { finish, Reader, type Wire, Writer, written } from "../src/island/wire.ts";
import type { Hash, PartialEq } from "../src/lang/traits.ts";

const NumberEq: PartialEq<number> = { eq: (left, right) => left === right };
const NumberHash: Hash<number> = {
	primitiveKey: true,
	hash: (value, state) => writeI32(state, value),
};

function encoded<T>(wire: Wire<T>, value: T): string {
	const writer = new Writer();
	wire.encode(writer, value);
	return Array.from(written(writer), (byte) => byte.toString(16).padStart(2, "0")).join("");
}

function decoded<T>(wire: Wire<T>, hex: string): T {
	const reader = new Reader(Uint8Array.from(hex.match(/../g) ?? [], (pair) => Number.parseInt(pair, 16)));
	const value = wire.decode(reader);
	finish(reader);
	return value;
}

/** A map of `entries`, in that order, with room for `room`, hashed with the keys 1 and 2. */
function mapOf(room: number, entries: [number, number][]) {
	const map = withCapacityAndHasher<number, number, RandomState>(room, new RandomState(1n, 2n), NumberHash, NumberEq, BuildHasherRandomState, undefined, WIDE);
	for (const [key, value] of entries) insert(map, key, value);
	return map;
}

/** The keys 1 and 2 of the hasher. */
const STATE = "0100000000000000" + "0200000000000000";

/** A `u64` of `value`, below 256. */
const wide = (value: number) => `${value.toString(16).padStart(2, "0")}00000000000000`;

describe("a hash map as an island reads it", () => {
	const wire = hashMap(u8, u8, randomState, NumberHash, NumberEq, BuildHasherRandomState, WIDE);

	it("is its hasher, its entries' size, its buckets, its length, then its entries as it was filled", () => {
		const map = mapOf(3, [[5, 50], [1, 10], [3, 30]]);
		expect(encoded(wire, map)).toBe(`${STATE}${"ff".repeat(8)}${wide(4)}` + "03000000" + "00" + "0532" + "010a" + "031e");
	});

	it("is read back in the order its entries came, with its room, its keys and its entries' size", () => {
		const read = decoded(wire, `${STATE}${wide(2)}${wide(16)}` + "02000000" + "01" + `${wide(7)}0904` + `${wide(8)}0201`);
		expect([...read]).toStrictEqual([[9, 4], [2, 1]]);
		expect(capacity(read)).toBe(14);
		expect(read.state).toStrictEqual(new RandomState(1n, 2n));
		insert(read, 2, 3);
		expect([...read]).toStrictEqual([[9, 4], [2, 3]]);
	});

	it("is read back bucket for bucket where its hashes place its entries", () => {
		// The second bucket is full and the third was emptied without giving its room back.
		const placed = `${STATE}${wide(2)}${wide(4)}` + "01000000" + "02" + "ff2a80ff" + "0904";
		const read = decoded(wire, placed);
		expect([...read]).toStrictEqual([[9, 4]]);
		expect(capacity(read)).toBe(2);
		expect(encoded(wire, read)).toBe(placed);
	});

	it("crosses an empty map of no room", () => {
		const none = `${STATE}${wide(2)}${wide(0)}` + "00000000" + "00";
		expect(encoded(wire, mapOf(0, []))).toBe(`${STATE}${"ff".repeat(8)}${wide(0)}` + "00000000" + "00");
		expect(capacity(decoded(wire, none))).toBe(0);
	});

	it("grows by the size of the island's entries, which a small table's room follows", () => {
		const narrow = hashMap(u8, u8, randomState, NumberHash, NumberEq, BuildHasherRandomState, NEON);
		const bytes = (size: number) => `${STATE}${wide(size)}${wide(0)}` + "00000000" + "00";
		const ofBytes = decoded(narrow, bytes(1));
		insert(ofBytes, 1, 1);
		expect(capacity(ofBytes)).toBe(7);
		const ofWords = decoded(narrow, bytes(8));
		insert(ofWords, 1, 1);
		expect(capacity(ofWords)).toBe(3);
	});

	it("refuses a store of no kind it knows", () => {
		expect(() => decoded(wire, `${STATE}${wide(2)}${wide(0)}` + "00000000" + "03")).toThrow("names no store");
	});
});

describe("a hash set as an island reads it", () => {
	const wire = hashSet(u8, randomState, NumberHash, NumberEq, BuildHasherRandomState, WIDE);

	it("is the map of its elements, whose values are nothing", () => {
		const set = new HashSet(withCapacityAndHasher<number, true, RandomState>(14, new RandomState(1n, 2n), NumberHash, NumberEq, BuildHasherRandomState, undefined, WIDE));
		insert(set.map, 4, true);
		insert(set.map, 2, true);
		expect(encoded(wire, set)).toBe(`${STATE}${"ff".repeat(8)}${wide(16)}` + "02000000" + "00" + "04" + "02");
		const read = decoded(wire, `${STATE}${wide(1)}${wide(16)}` + "02000000" + "01" + `${wide(7)}04` + `${wide(8)}02`);
		expect([...read]).toStrictEqual([4, 2]);
		expect(capacity(read.map)).toBe(14);
	});
});
