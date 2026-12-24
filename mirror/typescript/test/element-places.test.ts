import { describe, expect, it } from "vitest";
import { indexRef } from "../src/lang/ref.ts";
import { address, at, fixed, laidOut, placeAddress, placed, storage } from "../src/ptr/ptr.ts";
import { unwrapSome } from "../src/option/option.ts";
import { firstMut, getRangePlaced, iterMut } from "../src/vec/indexing.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";
import { RangeFrom } from "../src/index.ts";
import { insert, newHashMap, remove } from "../src/collections/hash-map/hash-map.ts";
import { getPlaced as getMapPlaced, keysPlaced, laidOutEntries, valuesPlaced } from "../src/collections/hash-map/placed.ts";
import { WIDE } from "../src/collections/hash-map/raw/group.ts";
import { newVecDeque, pushBack } from "../src/collections/vec-deque/vec-deque.ts";
import { frontPlaced, getPlaced, laidOutElements } from "../src/collections/vec-deque/placed.ts";
import type { Hash, PartialEq } from "../src/lang/traits.ts";
import { writeI32 as writeI32Hasher } from "../src/hash/hash.ts";

const NumberEq: PartialEq<number> = { eq: (left, right) => left === right };
const NumberHash: Hash<number> = {
	primitiveKey: true,
	hash: (value, state) => writeI32Hasher(state, value),
};

describe("element places", () => {
	it("places an element of an array laid out at its index times the elements' size", () => {
		const values = laidOut([10, 20, 30], 4n, 4n);
		const first = address(indexRef(values, 0));
		expect(address(indexRef(values, 2)) - first).toBe(8n);
		expect(address(indexRef(values, 1))).toBe(address(indexRef(values, 1)));
	});

	it("places every element of no size at its alignment, as Rust's dangling buffer has them", () => {
		const values = laidOut([undefined, undefined], 0n, 8n);
		expect(address(indexRef(values, 0))).toBe(8n);
		expect(address(indexRef(values, 1))).toBe(8n);
	});

	it("gives a shared range as a view of the elements it lends, and none past their end", () => {
		const values = [1, 2, 3];
		const found = getRangePlaced(values, RangeFrom.new(1, Number.MAX_SAFE_INTEGER));
		if (found === null) throw new Error("the range is in the slice");
		const lent = unwrapSome(found);
		expect(lent).toBeInstanceOf(SliceMut);
		values[1] = 20;
		expect([...lent]).toEqual([20, 3]);
		expect(getRangePlaced(values, RangeFrom.new(4, Number.MAX_SAFE_INTEGER))).toBeNull();
	});

	it("gives the same place through each producer of an element's reference", () => {
		const values = laidOut([1, 2, 3], 4n, 4n);
		const first = firstMut(values);
		const stepped = iterMut(values).next();
		expect(first).not.toBeNull();
		expect(stepped).not.toBeNull();
		if (first === null || stepped === null) return;
		expect(address(unwrapSome(first))).toBe(address(unwrapSome(stepped)));
	});

	it("places the elements of an array a variable holds in that variable's storage", () => {
		const lying = storage(12n);
		const values = laidOut([5, 6, 7], 4n, 4n, lying);
		expect(address(indexRef(values, 1))).toBe(address(placed(fixed(6), at(lying, 4n))));
	});

	it("keeps a part of an element at its offset into the element", () => {
		const pairs = laidOut([[1, 2], [3, 4]], 8n, 4n);
		const second = placeAddress(indexRef(pairs, 1));
		expect(second).toBeDefined();
		if (second === undefined) return;
		expect(at(second, 4n).address - second.address).toBe(4n);
		expect(second.address - address(indexRef(pairs, 0))).toBe(8n);
	});

	it("names no place of an element whose array was not laid out", () => {
		expect(placeAddress(indexRef([1, 2], 0))).toBeUndefined();
	});
});

describe("entry places", () => {
	it("places a map's value at its offset in its entry, the same each time it is got", () => {
		const map = laidOutEntries(newHashMap<number, number>(NumberHash, NumberEq, undefined, WIDE), 8n, 4n, 0n, 4n);
		insert(map, 1, 10);
		const identity = { borrow: (key: number): number => key };
		const value = getMapPlaced(map, 1, identity, NumberHash, NumberEq, map.build);
		const again = getMapPlaced(map, 1, identity, NumberHash, NumberEq, map.build);
		const key = keysPlaced(map).next();
		expect(value).not.toBeNull();
		expect(again).not.toBeNull();
		expect(key).not.toBeNull();
		if (value === null || again === null || key === null) return;
		expect(address(unwrapSome(value))).toBe(address(unwrapSome(again)));
		expect(address(unwrapSome(value)) - address(unwrapSome(key))).toBe(4n);
	});

	it("places the entries of a map whose hasher no program sees in the buckets of one table", () => {
		const map = laidOutEntries(newHashMap<number, number>(NumberHash, NumberEq, undefined, WIDE), 12n, 4n, 0n, 4n);
		for (const key of [1, 2, 3, 4, 5]) insert(map, key, key * 10);
		const spaced = (): void => {
			const lying = valuesPlaced(map).asSlice().map(address).sort((left, right) => (left < right ? -1 : 1));
			for (const [index, here] of lying.entries()) {
				const before = lying[index - 1];
				if (before === undefined) continue;
				expect(here > before).toBe(true);
				expect((here - before) % 12n).toBe(0n);
			}
		};
		spaced();
		remove(map, 3);
		insert(map, 6, 60);
		spaced();
		for (const key of [7, 8, 9, 10, 11, 12, 13, 14]) insert(map, key, key * 10);
		spaced();
	});

	it("places a deque's element in its slot, as each producer of it gives", () => {
		const deque = laidOutElements(newVecDeque<number>(), 4n, 4n);
		pushBack(deque, 1);
		pushBack(deque, 2);
		const front = frontPlaced(deque);
		const second = getPlaced(deque, 1);
		expect(front).not.toBeNull();
		expect(second).not.toBeNull();
		if (front === null || second === null) return;
		expect(address(unwrapSome(second)) - address(unwrapSome(front))).toBe(4n);
	});
});
