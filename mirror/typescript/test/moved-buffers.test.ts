import { describe, expect, it } from "vitest";
import { from as heapOf, intoVec as heapIntoVec } from "../src/collections/binary-heap/binary-heap.ts";
import { from as dequeOf, intoIter as dequeIntoIter, intoVec as dequeIntoVec, type VecDeque } from "../src/collections/vec-deque/vec-deque.ts";
import { collectVec } from "../src/iter/collect.ts";
import { layElements } from "../src/lang/address.ts";
import type { PartialOrd } from "../src/lang/traits.ts";
import { replaceArray, swapObjects } from "../src/mem/mem.ts";
import { MapIter } from "../src/iter/iter.ts";
import { UNREAD_IDENTITY } from "./layouts.ts";
import { address } from "../src/ptr/ptr.ts";
import { placedSlice } from "../src/ptr/slices.ts";
import { splitOff } from "../src/vec/basics.ts";
import { capacity, made } from "../src/vec/capacity.ts";
import { intoIter } from "../src/vec/indexing.ts";

const WORD = { size: 4, align: 4, copy: true, freeze: true, dropFree: true, name: "u32", identity: UNREAD_IDENTITY };
/** Numbers in their order. */
const NumberPartialOrd: PartialOrd<number> = {
	partialCmp: (left, right) => left < right ? "Less" : left > right ? "Greater" : "Equal",
};

const vector = (...elements: number[]): number[] => made(elements, WORD);

/** Where the first of the elements of `values`, of four bytes each, lies. */
function lies(values: number[]): bigint {
	layElements(values, 4n, 4n, undefined);
	return address(placedSlice(values, 4n, 4n));
}

const ring = (deque: VecDeque<number>): bigint => lies(deque.ring);

describe("a buffer that changes hands", () => {
	it("goes with the vector's elements as two change places", () => {
		const [near, far] = [vector(1), vector(2, 3)];
		const [nearAt, farAt] = [lies(near), lies(far)];
		swapObjects(near, far);
		expect([lies(near), lies(far)]).toEqual([farAt, nearAt]);
		const old = replaceArray(near, far);
		expect([lies(near), lies(old)]).toEqual([nearAt, farAt]);
		expect([near, old]).toEqual([[1], [2, 3]]);
	});

	it("is the deque's, the heap's and the vector's again", () => {
		const values = vector(3, 2, 1);
		const at = lies(values);
		const deque = dequeOf(values);
		expect(ring(deque)).toBe(at);
		const again = dequeOf(dequeIntoIter(deque));
		expect(ring(again)).toBe(at);
		const back = dequeIntoVec(again);
		expect(lies(back)).toBe(at);
		expect(lies(heapIntoVec(heapOf(back, NumberPartialOrd)))).toBe(at);
	});

	it("is what a collect of its iterator gathers in", () => {
		const values = vector(1, 2, 3, 4);
		const at = lies(values);
		const given = intoIter(values);
		given.next();
		const rest = collectVec(given, undefined, WORD);
		expect(rest).toEqual([2, 3, 4]);
		expect(lies(rest)).toBe(at);
		const mapped = collectVec(new MapIter(intoIter(rest), (value: number) => value + 1), undefined, WORD);
		expect(mapped).toEqual([3, 4, 5]);
		expect(lies(mapped)).toBe(at);
	});

	it("stays the vector's that is split at its start", () => {
		const values = vector(1, 2, 3);
		const at = lies(values);
		const rest = splitOff(values, 0);
		expect([values, rest]).toEqual([[], [1, 2, 3]]);
		expect(capacity(values)).toBe(3);
		expect(capacity(rest)).toBe(3);
		expect(lies(rest)).not.toBe(at);
	});
});
