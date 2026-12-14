import { describe, expect, it } from "vitest";
import { capacity, insert, withCapacityAndHasher } from "../src/collections/hash-map/hash-map.ts";
import { NEON, WIDE } from "../src/collections/hash-map/raw/group.ts";
import { HashSet } from "../src/collections/hash-set/hash-set.ts";
import { writeI32 } from "../src/hash/hash.ts";
import { BuildHasherRandomState, RandomState } from "../src/hash/random.ts";
import { u8 } from "../src/island/codec.ts";
import { hashMap, hashSet } from "../src/island/hashed.ts";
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

const STATE = "0100000000000000" + "0200000000000000";

describe("a hash map of the default hasher as an island reads it", () => {
	const wire = hashMap(u8, u8, NumberHash, NumberEq, WIDE);

	it("is its hasher's keys, its room, its length, then its entries in the order it was filled", () => {
		const map = mapOf(3, [[5, 50], [1, 10], [3, 30]]);
		expect(encoded(wire, map)).toBe(`${STATE}0300000000000000` + "03000000" + "0532" + "010a" + "031e");
	});

	it("is read back in the order its entries came, with its room, its keys and its entries' size", () => {
		const read = decoded(wire, `${STATE}0e00000000000000` + "0200000000000000" + "02000000" + "0904" + "0201");
		expect([...read]).toStrictEqual([[9, 4], [2, 1]]);
		expect(capacity(read)).toBe(14);
		expect(read.state).toStrictEqual(new RandomState(1n, 2n));
	});

	it("crosses an empty map of no room", () => {
		const empty = mapOf(0, []);
		expect(encoded(wire, empty)).toBe(`${STATE}0000000000000000` + "00000000");
		expect(capacity(decoded(wire, `${STATE}0000000000000000` + "0200000000000000" + "00000000"))).toBe(0);
	});

	it("grows by the size of the island's entries, which a small table's room follows", () => {
		const narrow = hashMap(u8, u8, NumberHash, NumberEq, NEON);
		const bytes = (size: string) => `${STATE}0000000000000000${size}00000000`;
		const ofBytes = decoded(narrow, bytes("0100000000000000"));
		insert(ofBytes, 1, 1);
		expect(capacity(ofBytes)).toBe(7);
		const ofWords = decoded(narrow, bytes("0800000000000000"));
		insert(ofWords, 1, 1);
		expect(capacity(ofWords)).toBe(3);
	});
});

describe("a hash set of the default hasher as an island reads it", () => {
	const wire = hashSet(u8, NumberHash, NumberEq, WIDE);

	it("is the map of its elements, whose values are nothing", () => {
		const set = new HashSet(withCapacityAndHasher<number, true, RandomState>(14, new RandomState(1n, 2n), NumberHash, NumberEq, BuildHasherRandomState, undefined, WIDE));
		insert(set.map, 4, true);
		insert(set.map, 2, true);
		expect(encoded(wire, set)).toBe(`${STATE}0e00000000000000` + "02000000" + "04" + "02");
		const read = decoded(wire, `${STATE}0e00000000000000` + "0100000000000000" + "02000000" + "04" + "02");
		expect([...read]).toStrictEqual([4, 2]);
		expect(capacity(read.map)).toBe(14);
	});
});
