import { describe, expect, it } from "vitest";
import {
	givenAssertUnwindSafe,
	givenBound,
	givenCell,
	givenLazyCell,
	givenMutex,
	givenMutexGuard,
	givenOnceCell,
	givenPoisonError,
	givenPoll,
	givenRc,
	givenRef,
	givenRefCell,
	givenRefMut,
	givenReverse,
	givenRwLock,
	givenRwLockWriteGuard,
	givenTryLockError,
	givenWeak,
	Making,
	narrowed,
} from "../src/borrow/kept-holders.ts";
import { borrowMut, newCell, newRefCell } from "../src/cell/cell.ts";
import { force, fromOnceCell, lazyNew, newOnceCell } from "../src/cell/once.ts";
import { newReverse } from "../src/cmp/cmp.ts";
import type { Poll } from "../src/future/future.ts";
import { fixed } from "../src/ptr/ptr.ts";
import { newAssertUnwindSafe } from "../src/lang/unwind.ts";
import type { Bound } from "../src/ops/bound.ts";
import { clone, downgrade, newRc } from "../src/rc/rc.ts";
import { lock, newMutex, newPoisonError, newRwLock, type TryLockError, write } from "../src/sync/sync.ts";

/** A value as generic code holds it, and as the caller does: the caller's is one of its own. */
type Held = { readonly count: number };
type Given = Held & { readonly given: true };

const given = (held: Held): Given => ({ count: held.count, given: true });

describe("making each value the caller's, and reading back that each was", () => {
	it("narrows a holder only where its check holds", () => {
		const making = new Making(given);
		const made = making.of({ count: 1 });
		expect(making.is(made)).toBe(true);
		expect(making.is({ count: 1 })).toBe(false);
		const holder = { value: made };
		expect(narrowed(holder, (held): held is { value: Given } => making.is(held.value))).toBe(holder);
		expect(() => narrowed({ value: { count: 1 } }, (held): held is { value: Given } => making.is(held.value))).toThrow(
			"rydshift: a value given back that was not made the caller's",
		);
	});
});

describe("what a call gives back inside a pointer, a cell, a lock or a wrapper, made the caller's in place", () => {
	it("makes the value a place holds, and keeps the place", () => {
		const place = fixed<Held>({ count: 2 });
		const remade = givenRef(place, given);
		expect(remade).toBe(place);
		expect(remade.v).toEqual({ count: 2, given: true });
	});

	it("makes the value an allocation shares, which every pointer to it reads", () => {
		const pointer = newRc<Held>({ count: 3 });
		const other = clone(pointer);
		const weak = downgrade(pointer);
		const remade = givenRc(pointer, given);
		expect(remade).toBe(pointer);
		expect(other.value).toEqual({ count: 3, given: true });
		expect(givenWeak(weak, given)).toBe(weak);
		expect(weak.allocation?.value).toEqual({ count: 3, given: true });
		expect(remade.value).toEqual({ count: 3, given: true });
	});

	it("leaves a weak pointer with no allocation, and one whose value was dropped, as it is", () => {
		const pointer = newRc<Held>({ count: 4 });
		const weak = downgrade(pointer);
		if (weak.allocation !== null) weak.allocation.strong = 0;
		expect(givenWeak(weak, given)).toBe(weak);
		expect(weak.allocation?.value).toEqual({ count: 4 });
		expect(pointer.value).toEqual({ count: 4 });
	});

	it("makes what a cell, a lock or a wrapper holds", () => {
		const cell = newCell<Held>({ count: 1 });
		expect(givenCell(cell, given).value).toEqual({ count: 1, given: true });
		const refCell = newRefCell<Held>({ count: 2 });
		expect(givenRefCell(refCell, given)).toBe(refCell);
		expect(refCell.value).toEqual({ count: 2, given: true });
		const mutex = newMutex<Held>({ count: 3 });
		expect(givenMutex(mutex, given).value).toEqual({ count: 3, given: true });
		const rwLock = newRwLock<Held>({ count: 4 });
		expect(givenRwLock(rwLock, given).value).toEqual({ count: 4, given: true });
		const reverse = newReverse<Held>({ count: 5 });
		expect(givenReverse(reverse, given)[0]).toEqual({ count: 5, given: true });
		const unwindSafe = newAssertUnwindSafe<Held>({ count: 6 });
		expect(givenAssertUnwindSafe(unwindSafe, given)[0]).toEqual({ count: 6, given: true });
	});

	it("makes a once cell's value where it holds one", () => {
		const full = fromOnceCell<Held>({ count: 7 });
		const remade = givenOnceCell(full, given);
		expect(remade.slot.full && remade.slot.value).toEqual({ count: 7, given: true });
		const empty = newOnceCell<Held>();
		expect(givenOnceCell(empty, given).slot.full).toBe(false);
	});

	it("makes a lazy cell's value, or the one its closure makes when it is forced", () => {
		const forced = lazyNew<Held>(() => ({ count: 8 }), "cell");
		force(forced);
		expect(force(givenLazyCell(forced, given))).toEqual({ count: 8, given: true });
		let made = 0;
		const unforced = lazyNew<Held>(() => {
			made += 1;
			return { count: 9 };
		}, "cell");
		const remade = givenLazyCell(unforced, given);
		expect(made).toBe(0);
		expect(force(remade)).toEqual({ count: 9, given: true });
		expect(made).toBe(1);
	});

	it("makes what a guard guards in the cell's or the lock's place", () => {
		const refCell = newRefCell<Held>({ count: 1 });
		const guard = borrowMut(refCell);
		expect(givenRefMut(guard, given)).toBe(guard);
		expect(refCell.value).toEqual({ count: 1, given: true });
		const mutex = newMutex<Held>({ count: 2 });
		const locked = lock(mutex);
		if (!locked.ok) throw new Error("the lock was poisoned");
		expect(givenMutexGuard(locked.value, given).v).toEqual({ count: 2, given: true });
		expect(mutex.value).toEqual({ count: 2, given: true });
		const rwLock = newRwLock<Held>({ count: 3 });
		const written = write(rwLock);
		if (!written.ok) throw new Error("the lock was poisoned");
		expect(givenRwLockWriteGuard(written.value, given).v).toEqual({ count: 3, given: true });
		expect(rwLock.value).toEqual({ count: 3, given: true });
	});

	it("makes what a poison error holds, and leaves a lock that would block", () => {
		const error = newPoisonError<Held>({ count: 4 });
		expect(givenPoisonError(error, given)).toBe(error);
		expect(error.value).toEqual({ count: 4, given: true });
		const poisoned: TryLockError<Held> = { tag: "Poisoned", 0: newPoisonError({ count: 5 }) };
		const remade = givenTryLockError(poisoned, given);
		expect(remade.tag === "Poisoned" && remade[0].value).toEqual({ count: 5, given: true });
		const blocked: TryLockError<Held> = { tag: "WouldBlock" };
		expect(givenTryLockError(blocked, given)).toBe(blocked);
	});

	it("makes a poll's and a bound's value anew, as they are values", () => {
		const ready: Poll<Held> = { tag: "Ready", 0: { count: 6 } };
		expect(givenPoll(ready, given)).toEqual({ tag: "Ready", 0: { count: 6, given: true } });
		const pending: Poll<Held> = { tag: "Pending" };
		expect(givenPoll(pending, given)).toBe(pending);
		const included: Bound<Held> = { tag: "Included", 0: { count: 7 } };
		expect(givenBound(included, given)).toEqual({ tag: "Included", 0: { count: 7, given: true } });
		const excluded: Bound<Held> = { tag: "Excluded", 0: { count: 8 } };
		expect(givenBound(excluded, given)).toEqual({ tag: "Excluded", 0: { count: 8, given: true } });
		const unbounded: Bound<Held> = { tag: "Unbounded" };
		expect(givenBound(unbounded, given)).toBe(unbounded);
	});
});
