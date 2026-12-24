import { describe, expect, it } from "vitest";
import {
	givenLocalKey,
	givenRange,
	givenRangeFrom,
	givenRangeInclusive,
	givenRangeTo,
	givenRangeToInclusive,
	givenReadGuard,
} from "../src/borrow/kept-guards.ts";
import { RangeFromImpl, RangeImpl, RangeInclusiveImpl, RangeToImpl, RangeToInclusiveImpl } from "../src/ops/range.ts";
import { newRwLock, read } from "../src/sync/sync.ts";
import { newLocalKey, withKey } from "../src/thread/local.ts";

/** A value as generic code holds it, and as the caller does: the caller's is one of its own. */
type Held = { readonly count: number };
type Given = Held & { readonly given: true };

const given = (held: Held): Given => ({ count: held.count, given: true });

describe("what a call gives back inside a range, made the caller's in its own ends", () => {
	it("makes both ends of a range and of an inclusive one", () => {
		const range = new RangeImpl<Held>({ count: 1 }, { count: 2 }, null);
		const remade = givenRange(range, given);
		expect(remade).toBe(range);
		expect([remade.start, remade.end]).toEqual([
			{ count: 1, given: true },
			{ count: 2, given: true },
		]);
		const inclusive = new RangeInclusiveImpl<Held>({ count: 3 }, { count: 4 }, null);
		const turned = givenRangeInclusive(inclusive, given);
		expect(turned).toBe(inclusive);
		expect([turned.start, turned.end]).toEqual([
			{ count: 3, given: true },
			{ count: 4, given: true },
		]);
	});

	it("makes the one end of a range from or to", () => {
		const from = new RangeFromImpl<Held>({ count: 5 }, undefined, null, "overflow");
		expect(givenRangeFrom(from, given).start).toEqual({ count: 5, given: true });
		const to = new RangeToImpl<Held>({ count: 6 });
		expect(givenRangeTo(to, given).end).toEqual({ count: 6, given: true });
		const toInclusive = new RangeToInclusiveImpl<Held>({ count: 7 });
		expect(givenRangeToInclusive(toInclusive, given).end).toEqual({ count: 7, given: true });
	});
});

describe("what a call gives back inside a guard or a thread's key, made the caller's where it lies", () => {
	it("makes the value of the lock a read guard reads", () => {
		const lock = newRwLock<Held>({ count: 8 });
		const reading = read(lock);
		if (!reading.ok) throw new Error("a lock nothing writes is read");
		const remade = givenReadGuard(reading.value, given);
		expect(remade).toBe(reading.value);
		expect(remade.v).toEqual({ count: 8, given: true });
		expect(lock.value).toEqual({ count: 8, given: true });
	});

	it("makes the thread's value of a key where it has one, and leaves a key it has none of", () => {
		const key = newLocalKey<Held>(() => ({ count: 9 }));
		expect(withKey(key, (held) => held.count)).toBe(9);
		const remade = givenLocalKey(key, given);
		expect(remade).toBe(key);
		expect(withKey(remade, (held) => held)).toEqual({ count: 9, given: true });
		const unread = newLocalKey<Held>(() => ({ count: 10 }));
		expect(givenLocalKey(unread, given).slot).toBe(undefined);
	});
});
