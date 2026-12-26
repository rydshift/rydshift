import { describe, expect, it } from "vitest";
import { getPlaced as getSetPlaced, elementsPlaced, laidOutElements as laidOutSet, rangePlaced as rangeSetPlaced } from "../src/collections/btree-set/placed.ts";
import { type BTreeSet, insert as insertSet, newBTreeSet } from "../src/collections/btree-set/btree-set.ts";
import { difference, intersection, symmetricDifference, union } from "../src/collections/btree-set/operations.ts";
import { getKeyValueBorrowed as getTreeEntry, insert as insertMap, newBTreeMap } from "../src/collections/btree-map/btree-map.ts";
import { getKeyValuePlaced as getTreeEntryPlaced, getPlaced as getMapPlaced, laidOutNodes, rangePlaced as rangeMapPlaced } from "../src/collections/btree-map/placed.ts";
import { getKeyValueBorrowed as getHashEntry } from "../src/collections/hash-map/borrowed.ts";
import { insert as insertHashMap, newHashMap } from "../src/collections/hash-map/hash-map.ts";
import { getDisjointPlaced, getKeyValuePlaced as getHashEntryPlaced, getPlaced as getHashPlaced, laidOutEntries } from "../src/collections/hash-map/placed.ts";
import { WIDE } from "../src/collections/hash-map/raw/group.ts";
import { difference as differenceHashSet, insert as insertHashSet, newHashSet, union as unionHashSet } from "../src/collections/hash-set/hash-set.ts";
import { elementsPlaced as elementsHashPlaced, iterPlaced as iterHashPlaced, laidOutElements as laidOutHashSet } from "../src/collections/hash-set/placed.ts";
import { DequeIter } from "../src/collections/vec-deque/iter.ts";
import { getPlaced as getDequePlaced, laidOutElements as laidOutDeque, rangePlaced as rangeDequePlaced } from "../src/collections/vec-deque/placed.ts";
import { newVecDeque, pushBack, pushFront } from "../src/collections/vec-deque/vec-deque.ts";
import { writeI32 } from "../src/hash/hash.ts";
import type { Hash, Ord, PartialEq, PartialOrd } from "../src/lang/traits.ts";
import { numericRange } from "../src/ops/range.ts";
import { unwrapSome } from "../src/option/option.ts";
import type { Ref } from "../src/lang/ref.ts";
import { keptElement, keptPart, objectElement, objectParts, valuePart, valuesOf } from "../src/ptr/parts.ts";
import { address, fixed } from "../src/ptr/ptr.ts";

const order = (left: number, right: number) => (left < right ? "Less" : left > right ? "Greater" : "Equal");
const NumberOrd: Ord<number> & PartialOrd<number> & PartialEq<number> = {
	cmp: order,
	partialCmp: order,
	eq: (left, right) => left === right,
};
const NumberHash: Hash<number> = {
	primitiveKey: true,
	hash: (value, state) => writeI32(state, value),
};
const itself = { borrow: (value: number) => value };
const NODES = { node: 112n, key: 4n, value: 4n, keys: 8n, values: 52n };

function treeSet(values: number[], ord: Ord<number> = NumberOrd): BTreeSet<number> {
	const set = newBTreeSet<number>(ord);
	for (const value of values) insertSet(set, value);
	return laidOutSet(set, NODES);
}

/** Where `set` says `value` lies. */
function lies(set: BTreeSet<number>, value: number): bigint {
	return address(unwrapSome(getSetPlaced(set, value, itself, NumberOrd)));
}

const upTo = (end: number) => Array.from({ length: end }, (_value, index) => index);

describe("ranged places", () => {
	it("lends what a range of a tree reaches where its getters say it lies", () => {
		const map = newBTreeMap<number, number>(NumberOrd);
		for (const key of upTo(30)) insertMap(map, key, key * 2);
		laidOutNodes(map, NODES);
		const lent = [...rangeMapPlaced(map, numericRange(5, 25), NumberOrd, NumberOrd, valuePart, keptPart)];
		expect(lent.map(([key]) => key)).toEqual(upTo(25).slice(5));
		for (const [key, value] of lent) {
			expect(value.v).toBe(key * 2);
			expect(address(value)).toBe(address(unwrapSome(getMapPlaced(map, key, itself, NumberOrd))));
		}
		const set = treeSet(upTo(30));
		for (const held of rangeSetPlaced(set, numericRange(8, 20), NumberOrd, NumberOrd)) {
			expect(address(held)).toBe(lies(set, held.v));
		}
	});

	it("lends a range of a deque in its slots, split where the ring wraps", () => {
		const deque = newVecDeque<number>();
		for (const value of [1, 2, 3]) pushBack(deque, value);
		pushFront(deque, 0);
		laidOutDeque(deque, 4n, 4n);
		const range = rangeDequePlaced(deque, numericRange(0, 3));
		expect(range).toBeInstanceOf(DequeIter);
		const lent = range.asSlice();
		expect(lent.map((held) => held.v)).toEqual([0, 1, 2]);
		lent.forEach((held, index) => {
			expect(address(held)).toBe(address(unwrapSome(getDequePlaced(deque, index))));
		});
	});

	it("keeps the kind of the iterator whose objects it gives", () => {
		const deque = newVecDeque<{ at: number }>();
		for (const at of [1, 2]) pushBack(deque, { at });
		laidOutDeque(deque, 8n, 4n);
		const parts = objectParts(rangeDequePlaced(deque, numericRange(0, 2)));
		expect(parts).toBeInstanceOf(DequeIter);
		expect(parts.asSlice()).toEqual([{ at: 1 }, { at: 2 }]);
	});

	it("walks the places of two sets as it walks their elements, comparison for comparison", () => {
		const compared: string[] = [];
		const counting: Ord<number> = {
			cmp: (left, right) => {
				compared.push(`${left} ${right}`);
				return order(left, right);
			},
		};
		const operations = [
			[difference<number>, difference<Ref<number>>],
			[intersection<number>, intersection<Ref<number>>],
			[union<number>, union<Ref<number>>],
			[symmetricDifference<number>, symmetricDifference<Ref<number>>],
		] as const;
		const sizes = [[20, 12], [2, 200], [200, 3]] as const;
		for (const [plain, placed] of operations) {
			for (const [own, others] of sizes) {
				const self = treeSet(upTo(own).map((value) => value * 2), counting);
				const other = treeSet(upTo(others).map((value) => value * 3), counting);
				compared.length = 0;
				const values = [...plain(self, other)];
				const asked = compared.splice(0);
				const places = [...placed(elementsPlaced(self, keptElement<number>()), elementsPlaced(other, keptElement<number>()))];
				expect(compared).toEqual(asked);
				expect(places.map((held) => held.v)).toEqual(values);
				for (const held of places) {
					const lying = [self, other].filter((set) => set.map.length > 0 && getSetPlaced(set, held.v, itself, NumberOrd) !== null);
					expect(lying.map((set) => lies(set, held.v))).toContain(address(held));
				}
			}
		}
	});

	it("walks the places of hash sets whose keys JavaScript compares", () => {
		const own = newHashSet(NumberHash, NumberOrd, undefined, WIDE);
		const other = newHashSet(NumberHash, NumberOrd, undefined, WIDE);
		for (const value of upTo(8)) insertHashSet(own, value);
		for (const value of [6, 7, 8]) insertHashSet(other, value);
		laidOutHashSet(own, 4n, 4n);
		laidOutHashSet(other, 4n, 4n);
		const places = () => [elementsHashPlaced(own, keptElement<number>()), elementsHashPlaced(other, keptElement<number>())] as const;
		const lying = new Map(iterHashPlaced(own).asSlice().map((held) => [held.v, address(held)]));
		const left = [...differenceHashSet(...places())];
		expect(left.map((held) => held.v)).toEqual(upTo(6));
		for (const held of left) expect(address(held)).toBe(lying.get(held.v));
		expect([...unionHashSet(...places())].map((held) => held.v)).toEqual(upTo(9));
	});

	it("holds the elements of a set of objects as those objects", () => {
		const set = newBTreeSet<{ at: number }>({ cmp: (left, right) => order(left.at, right.at) });
		const object = { at: 1 };
		insertSet(set, object);
		laidOutSet(set, NODES);
		const placed = elementsPlaced(set, objectElement<{ at: number }>());
		expect([...placed][0]).toBe(object);
	});

	it("lends each value get_disjoint_mut finds where it lies, and none for an absent key", () => {
		const map = newHashMap<number, number>(NumberHash, NumberOrd, undefined, WIDE);
		for (const key of [1, 2, 3]) insertHashMap(map, key, key * 10);
		laidOutEntries(map, 8n, 4n, 0n, 4n);
		const found = getDisjointPlaced(map, [3, 9, 1], itself, NumberHash, NumberOrd, map.build, keptPart);
		expect(found[1]).toBeNull();
		for (const [index, key] of [[0, 3], [2, 1]] as const) {
			const lent = found[index];
			if (lent === null || lent === undefined) throw new Error("a key the map holds is found");
			expect(address(unwrapSome(lent))).toBe(address(unwrapSome(getHashPlaced(map, key, itself, NumberHash, NumberOrd, map.build))));
		}
	});

	it("gives the entry a key finds, where its key and value lie where the getters say", () => {
		const tree = laidOutNodes(newBTreeMap<number, number>(NumberOrd), NODES);
		insertMap(tree, 3, 30);
		expect(getTreeEntry(tree, 3, itself, NumberOrd)).toEqual([3, 30]);
		expect(getTreeEntry(tree, 4, itself, NumberOrd)).toBeNull();
		const inTree = unwrapSome(getTreeEntryPlaced(tree, 3, itself, NumberOrd, keptPart, keptPart));
		expect([inTree[0].v, inTree[1].v]).toEqual([3, 30]);
		expect(address(inTree[1])).toBe(address(unwrapSome(getMapPlaced(tree, 3, itself, NumberOrd))));
		const table = laidOutEntries(newHashMap<number, number>(NumberHash, NumberOrd, undefined, WIDE), 8n, 4n, 0n, 4n);
		insertHashMap(table, 5, 50);
		expect(getHashEntry(table, 5, itself, NumberHash, NumberOrd, table.build)).toEqual([5, 50]);
		expect(getHashEntry(table, 6, itself, NumberHash, NumberOrd, table.build)).toBeNull();
		const inTable = unwrapSome(getHashEntryPlaced(table, 5, itself, NumberHash, NumberOrd, table.build, keptPart, keptPart));
		expect(address(inTable[1]) - address(inTable[0])).toBe(4n);
	});
});

describe("the keys a map is asked for at once", () => {
	it("are looked up by their values, and by the objects that are them", () => {
		const key = { name: "one" };
		expect(valuesOf([fixed("two"), fixed("one")])).toEqual(["two", "one"]);
		expect(valuesOf([key])[0]).toBe(key);
	});
});
