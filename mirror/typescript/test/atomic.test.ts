import { describe, expect, it } from "vitest";
import { Atomic, AtomicOrdering, U8 } from "../src/index.ts";

describe("atomics on one thread", () => {
	it("wraps integer arithmetic and returns replaced values", () => {
		const cell = Atomic.new(255, U8);
		expect(Atomic.fetchAdd(cell, 1, AtomicOrdering.Relaxed)).toBe(255);
		expect(Atomic.load(cell, AtomicOrdering.Relaxed)).toBe(0);
		expect(Atomic.fetchSub(cell, 1, AtomicOrdering.SeqCst)).toBe(0);
		expect(Atomic.load(cell, AtomicOrdering.Acquire)).toBe(255);
	});

	it("implements boolean read-modify-writes", () => {
		const cell = Atomic.newBool(true);
		expect(Atomic.fetchAnd(cell, false, AtomicOrdering.Relaxed)).toBe(true);
		expect(Atomic.fetchNot(cell, AtomicOrdering.Relaxed)).toBe(false);
		expect(Atomic.intoInner(cell)).toBe(true);
	});

	it("updates its closure once", () => {
		const cell = Atomic.new(4, U8);
		let calls = 0;
		expect(Atomic.update(cell, AtomicOrdering.SeqCst, AtomicOrdering.Acquire, (value) => {
			calls += 1;
			return value + 2;
		})).toBe(4);
		expect(calls).toBe(1);
		expect(Atomic.intoInner(cell)).toBe(6);
	});
});
