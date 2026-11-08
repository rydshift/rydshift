import { describe, expect, it } from "vitest";
import {
	Atomic,
	AtomicOrdering,
	I8,
	I16,
	I32,
	I64,
	I128,
	Isize,
	U8,
	U16,
	U32,
	U64,
	U128,
	Usize,
} from "../src/index.ts";
import type { AtomicType, IntegerNamespace } from "../src/index.ts";

function increment<T extends number | bigint>(cell: AtomicType<T>, integer: IntegerNamespace<T>, one: T): T {
	Atomic.fetchAdd(cell, one, AtomicOrdering.Relaxed);
	return Atomic.load(cell, AtomicOrdering.Acquire);
}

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

	it("holds every signed and unsigned integer width", () => {
		const numbers = [
			[I8, 1], [I16, 1], [I32, 1], [Isize, 1],
			[U8, 1], [U16, 1], [U32, 1], [Usize, 1],
		] as const;
		for (const [integer, one] of numbers) {
			expect(increment(Atomic.new(integer.MAX, integer), integer, one)).toBe(integer.MIN);
		}
		const bigints = [I64, I128, U64, U128] as const;
		for (const integer of bigints) {
			expect(increment(Atomic.new(integer.MAX, integer), integer, 1n)).toBe(integer.MIN);
		}
	});

	it("keeps 128-bit bitwise and comparison operations exact", () => {
		const unsigned = Atomic.new((1n << 128n) - 2n, U128);
		expect(Atomic.fetchAdd(unsigned, 3n, AtomicOrdering.SeqCst)).toBe((1n << 128n) - 2n);
		expect(Atomic.intoInner(unsigned)).toBe(1n);
		expect(Atomic.fetchXor(unsigned, 1n << 127n, AtomicOrdering.Relaxed)).toBe(1n);

		const signed = Atomic.new(I128.MIN, I128);
		expect(Atomic.fetchSub(signed, 1n, AtomicOrdering.Relaxed)).toBe(I128.MIN);
		expect(Atomic.intoInner(signed)).toBe(I128.MAX);
		expect(Atomic.fetchMin(signed, -1n, AtomicOrdering.Acquire)).toBe(I128.MAX);
		expect(Atomic.intoInner(signed)).toBe(-1n);
	});
});
