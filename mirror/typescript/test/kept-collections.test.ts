import { describe, expect, it } from "vitest";
import {
	givenBTreeMap,
	givenBTreeSet,
	givenDeque,
	givenHashMap,
	givenHashSet,
	givenHeap,
	givenList,
} from "../src/borrow/kept-collections.ts";
import { newBinaryHeap, push as pushHeap } from "../src/collections/binary-heap/binary-heap.ts";
import { get as getBTreeMap, insert as insertBTreeMap, newBTreeMap } from "../src/collections/btree-map/btree-map.ts";
import { get as getBTreeSet, insert as insertBTreeSet, newBTreeSet } from "../src/collections/btree-set/btree-set.ts";
import { get as getHashMap, insert as insertHashMap, newHashMap } from "../src/collections/hash-map/hash-map.ts";
import { WIDE } from "../src/collections/hash-map/raw/group.ts";
import { get as getHashSet, insert as insertHashSet, newHashSet } from "../src/collections/hash-set/hash-set.ts";
import { newLinkedList, pushBack as pushList } from "../src/collections/linked-list/linked-list.ts";
import {
	newVecDeque,
	pushBack as pushDeque,
	pushFront as pushDequeFront,
} from "../src/collections/vec-deque/vec-deque.ts";
import { writeI32 } from "../src/hash/hash.ts";
import type { Hash, Ord, PartialEq, PartialOrd } from "../src/lang/traits.ts";

/** A value as generic code holds it, and as the caller does: the caller's is one of its own. */
type Held = { readonly count: number };
type Given = Held & { readonly given: true };

const given = (held: Held): Given => ({ count: held.count, given: true });
const counted = (count: number): Held => ({ count });

const HeldOrd: Ord<Held> = {
	cmp: (left, right) => (left.count < right.count ? "Less" : left.count > right.count ? "Greater" : "Equal"),
};
const HeldPartialOrd: PartialOrd<Held> = { partialCmp: (left, right) => HeldOrd.cmp(left, right) };
const HeldEq: PartialEq<Held> = { eq: (left, right) => left.count === right.count };
const HeldHash: Hash<Held> = { hash: (value, state) => writeI32(state, value.count) };

describe("what a call gives back inside a collection, made the caller's where each value lies", () => {
	it("makes a deque's values in its ring, front to back, which wraps", () => {
		const deque = newVecDeque<Held>();
		for (const count of [3, 4, 5]) pushDeque(deque, counted(count));
		for (const count of [2, 1]) pushDequeFront(deque, counted(count));
		const ring = deque.ring;
		const remade = givenDeque(deque, given);
		expect(remade).toBe(deque);
		expect(remade.ring).toBe(ring);
		expect(Array.from(remade)).toEqual([1, 2, 3, 4, 5].map((count) => ({ count, given: true })));
	});

	it("makes a heap's values, which keeps their order", () => {
		const heap = newBinaryHeap(HeldPartialOrd);
		for (const count of [2, 9, 4]) pushHeap(heap, counted(count));
		const order = heap.values.map((value) => value.count);
		const remade = givenHeap(heap, given);
		expect(remade).toBe(heap);
		expect(remade.values).toEqual(order.map((count) => ({ count, given: true })));
	});

	it("makes each node's element of a list, which keeps the nodes", () => {
		const list = newLinkedList<Held>();
		for (const count of [1, 2]) pushList(list, counted(count));
		const head = list.head;
		const remade = givenList(list, given);
		expect(remade.head).toBe(head);
		expect(Array.from(remade)).toEqual([
			{ count: 1, given: true },
			{ count: 2, given: true },
		]);
	});

	it("makes each key and value of a B-tree in its nodes, below the root too", () => {
		const map = newBTreeMap<Held, Held>(HeldOrd);
		for (let count = 0; count < 40; count += 1) insertBTreeMap(map, counted(count), counted(count * 2));
		const root = map.root;
		const remade = givenBTreeMap(map, given, given);
		expect(remade.root).toBe(root);
		expect(Array.from(remade).every(([key, value]) => key.given && value.given)).toBe(true);
		expect(getBTreeMap(remade, counted(17))).toEqual({ count: 34, given: true });
		const empty = newBTreeMap<Held, Held>(HeldOrd);
		expect(givenBTreeMap(empty, given, given)).toBe(empty);
	});

	it("makes each value of a B-tree set, which finds them as before", () => {
		const set = newBTreeSet<Held>(HeldOrd);
		for (let count = 0; count < 30; count += 1) insertBTreeSet(set, counted(count));
		const remade = givenBTreeSet(set, given);
		expect(remade).toBe(set);
		expect(getBTreeSet(remade, counted(12))).toEqual({ count: 12, given: true });
		expect(Array.from(remade).every((value) => value.given)).toBe(true);
	});

	it("makes each key and value of a hash map in its bucket, where it hashes as before", () => {
		const map = newHashMap<Held, Held>(HeldHash, HeldEq, undefined, WIDE);
		for (let count = 0; count < 20; count += 1) insertHashMap(map, counted(count), counted(count + 100));
		const remade = givenHashMap(map, given, given);
		expect(remade).toBe(map);
		expect(getHashMap(remade, counted(7))).toEqual({ count: 107, given: true });
		expect(Array.from(remade).every(([key, value]) => key.given && value.given)).toBe(true);
	});

	it("makes each value of a hash set, where it hashes as before", () => {
		const set = newHashSet<Held>(HeldHash, HeldEq, undefined, WIDE);
		for (let count = 0; count < 20; count += 1) insertHashSet(set, counted(count));
		const remade = givenHashSet(set, given);
		expect(remade).toBe(set);
		expect(getHashSet(remade, counted(5))).toEqual({ count: 5, given: true });
	});
});
