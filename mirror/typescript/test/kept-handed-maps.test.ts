import { describe, expect, it } from "vitest";
import { handedBTreeEntry, handedEntry, handedHashMap, handedHashSet } from "../src/borrow/kept-handed-maps.ts";
import { handedIterator } from "../src/borrow/kept-iterators.ts";
import { insert as insertBTreeMap, newBTreeMap } from "../src/collections/btree-map/btree-map.ts";
import { entryBTreeMap } from "../src/collections/btree-map/entry.ts";
import { entryHashMap } from "../src/collections/hash-map/entry.ts";
import { get as getHashMap, insert as insertHashMap, newHashMap } from "../src/collections/hash-map/hash-map.ts";
import { WIDE } from "../src/collections/hash-map/raw/group.ts";
import { get as getHashSet, insert as insertHashSet, newHashSet } from "../src/collections/hash-set/hash-set.ts";
import { writeI32 } from "../src/hash/hash.ts";
import { rowAddress } from "../src/lang/address.ts";
import type { Hash, Ord, PartialEq } from "../src/lang/traits.ts";
import { ArrayIter } from "../src/iter/iter.ts";
import { of } from "../src/iter/sources.ts";

/** A value as the caller holds it, and as generic code is handed it: a copy of its own. */
type Held = { readonly count: number; readonly handed?: true };

const handed = (held: Held): Held => ({ count: held.count, handed: true });
const counted = (count: number): Held => ({ count });

const HeldOrd: Ord<Held> = {
	cmp: (left, right) => (left.count < right.count ? "Less" : left.count > right.count ? "Greater" : "Equal"),
};
const HeldEq: PartialEq<Held> = { eq: (left, right) => left.count === right.count };
const HeldHash: Hash<Held> = { hash: (value, state) => writeI32(state, value.count) };

describe("a map, a set or an entry the caller shares with generic code, as a copy of its own", () => {
	it("copies a hash map, each pair made in the copy and lying in the caller's bucket", () => {
		const map = newHashMap<Held, Held>(HeldHash, HeldEq, undefined, WIDE);
		for (let count = 0; count < 20; count += 1) insertHashMap(map, counted(count), counted(count + 100));
		const copy = handedHashMap(map, handed, handed);
		expect(copy).not.toBe(map);
		expect(getHashMap(copy, counted(7))).toEqual({ count: 107, handed: true });
		expect(getHashMap(map, counted(7))).toEqual({ count: 107 });
		const [first, copied] = [map.store.entries()[0], copy.store.entries()[0]];
		expect(first !== undefined && copied !== undefined).toBe(true);
		if (first === undefined || copied === undefined) return;
		const [lying, copyLying] = [map.store.bucket(first), copy.store.bucket(copied)];
		expect(copyLying.slots).toBe(lying.slots);
		expect(copyLying.index).toBe(lying.index);
	});

	it("copies a hash set, each value made in the copy", () => {
		const set = newHashSet<Held>(HeldHash, HeldEq, undefined, WIDE);
		for (let count = 0; count < 20; count += 1) insertHashSet(set, counted(count));
		const copy = handedHashSet(set, handed);
		expect(getHashSet(copy, counted(5))).toEqual({ count: 5, handed: true });
		expect(getHashSet(set, counted(5))).toEqual({ count: 5 });
	});

	it("copies an occupied hash entry at the copy of the pair it is of", () => {
		const map = newHashMap<Held, Held>(HeldHash, HeldEq, undefined, WIDE);
		insertHashMap(map, counted(1), counted(10));
		const entry = entryHashMap(map, counted(1));
		const copy = handedEntry(entry, handed, handed);
		expect(copy.found?.pair).toEqual({ key: { count: 1, handed: true }, value: { count: 10, handed: true }, hash: entry.found?.pair.hash });
		expect(entry.found?.pair.value).toEqual({ count: 10 });
		expect(copy.entryKey).toEqual({ count: 1, handed: true });
	});

	it("copies a tree entry at the copy of the node it is at", () => {
		const map = newBTreeMap<Held, Held>(HeldOrd);
		for (let count = 0; count < 30; count += 1) insertBTreeMap(map, counted(count), counted(count * 2));
		const entry = entryBTreeMap(map, counted(12));
		const copy = handedBTreeEntry(entry, handed, handed);
		expect(copy.map).not.toBe(map);
		expect(copy.kv?.node).not.toBe(entry.kv?.node);
		expect(copy.kv?.index).toBe(entry.kv?.index);
		const index = entry.kv?.index ?? -1;
		expect(copy.kv?.node.values[index]).toEqual({ count: 24, handed: true });
		expect(entry.kv?.node.values[index]).toEqual({ count: 24 });
	});
});

describe("an iterator the caller shares with generic code, as a copy of its own", () => {
	it("copies what it holds, each item made in the copy and lying where the caller's does", () => {
		const iter = of([counted(1), counted(2)]);
		const copy = handedIterator(iter, handed);
		expect(Array.from({ length: 2 }, () => copy.next())).toEqual([
			{ count: 1, handed: true },
			{ count: 2, handed: true },
		]);
		expect(iter.values.map((entry) => entry.value)).toEqual([{ count: 1 }, { count: 2 }]);
		expect(iter.front).toBe(0);
	});

	it("lays its copied row where the caller's lies", () => {
		const iter = of([counted(3)]);
		const copy = handedIterator(iter, handed);
		expect(copy).not.toBe(iter);
		expect(copy instanceof ArrayIter && rowAddress(copy.values, 16n, 8n)).toBe(rowAddress(iter.values, 16n, 8n));
	});
});
