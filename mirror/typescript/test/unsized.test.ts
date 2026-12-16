import { describe, expect, it } from "vitest";
import { borrowMut, borrowRefCell, newRefCell, replaceRefCell, tryBorrow, tryBorrowMut } from "../src/cell/cell.ts";
import { dropBorrowRef, dropBorrowRefMut } from "../src/cell/borrow-guards.ts";
import { type BufWriter, newBufWriter } from "../src/io/buffered/writer.ts";
import { heldReach } from "../src/io/read/adapters.ts";
import { VecWrite } from "../src/io/write.ts";
import { address } from "../src/lang/address.ts";
import { RECORDS } from "../src/lang/destructor.ts";
import { field } from "../src/lang/dyn-places.ts";
import { counted, glue, type Holder, mutex, rc, ref, refCell, refMut, rwLock, source, struct, weak } from "../src/lang/unsized.ts";
import { clone, downgrade, dropRc, isUnique, newRc, ptrEq, strongCountRc, tryUnwrap, upgrade, weakCountRc } from "../src/rc/rc.ts";
import { dropMutexGuard, dropRwLockReadGuard, lock, newMutex, newRwLock, read, tryLock, tryWrite } from "../src/sync/sync.ts";

const vtable = { name: "number" };

/** The object of a value held by value, as generated code makes one. */
function object<T>(held: Holder<T>): { data: T } {
	return Object.defineProperties({ data: held.value }, Object.getOwnPropertyDescriptors(field(held, "value", { layout: undefined, vtable })));
}

describe("a shared pointer unsized", () => {
	it("shares the counts of the one it was made of", () => {
		const number = newRc(1);
		const shown = rc(clone(number), object);
		expect([strongCountRc(number), strongCountRc(shown)]).toEqual([2, 2]);
		const again = clone(shown);
		expect(strongCountRc(number)).toBe(3);
		expect(ptrEq(shown, again)).toBe(true);
		expect(ptrEq(shown, rc(clone(number), object))).toBe(true);
		expect(dropRc(again)).toBe(false);
	});

	it("reports the last reference dropped, whichever it is", () => {
		const number = newRc(1);
		const shown = rc(clone(number), object);
		expect(dropRc(number)).toBe(false);
		expect(isUnique(shown)).toBe(true);
		expect(dropRc(shown)).toBe(true);
	});

	it("writes its value where the one it was made of holds it", () => {
		const shown = rc(newRc(1), object);
		shown.value.data = 5;
		expect(counted<number>(shown).value).toBe(5);
	});

	it("keeps a weak reference to a value not made yet", () => {
		const number = newRc<number | undefined>(undefined);
		const early = weak(downgrade(number), object);
		number.allocation.value = 7;
		expect(weakCountRc(number)).toBe(1);
		const upgraded = upgrade(early);
		expect(upgraded?.value.data).toBe(7);
		expect(strongCountRc(number)).toBe(2);
	});

	it("gives its value out of the last reference", () => {
		const taken = tryUnwrap(rc(newRc(3), object));
		expect(taken.ok && taken.value.data).toBe(3);
	});
});

describe("a cell unsized", () => {
	it("shares the borrows of the one it was made of", () => {
		const number = newRefCell(1);
		const shown = refCell(number, object);
		const guard = borrowMut(shown);
		guard.v.data = 4;
		expect(tryBorrow(number).ok).toBe(false);
		dropBorrowRefMut(guard);
		expect(number.value).toBe(4);
		const shared = borrowRefCell(number);
		expect(tryBorrowMut(shown).ok).toBe(false);
		dropBorrowRef(shared);
		expect(tryBorrowMut(shown).ok).toBe(true);
	});

	it("reads a value the other was given since", () => {
		const number = newRefCell(1);
		const shown = refCell(number, object);
		replaceRefCell(number, 9);
		expect(shown.value.data).toBe(9);
	});

	it("takes a guard's borrow over", () => {
		const number = newRefCell(1);
		const guard = borrowMut(number);
		const shown = refMut(guard, object);
		shown.v.data = 2;
		dropBorrowRefMut(guard);
		expect(tryBorrow(number).ok).toBe(false);
		dropBorrowRefMut(shown);
		const lent = ref(borrowRefCell(number), object);
		expect(lent.v.data).toBe(2);
		expect(() => {
			lent.v.data = 3;
		}).toThrow("a shared borrow");
		dropBorrowRef(lent);
		expect(tryBorrowMut(number).ok).toBe(true);
	});

	it("lies where the one it was made of does", () => {
		const number = newRefCell(1);
		expect(address(refCell(number, object))).toBe(address(number));
	});
});

describe("a lock unsized", () => {
	it("shares a mutex's lock", () => {
		const number = newMutex(1);
		const shown = mutex(number, object);
		const guard = lock(shown);
		expect(tryLock(number).ok).toBe(false);
		if (guard.ok) dropMutexGuard(guard.value);
		expect(tryLock(number).ok).toBe(true);
	});

	it("shares an `RwLock`'s readers", () => {
		const number = newRwLock(1);
		const shown = rwLock(number, object);
		const guard = read(shown);
		expect(tryWrite(number).ok).toBe(false);
		if (guard.ok) dropRwLockReadGuard(guard.value);
		expect(tryWrite(number).ok).toBe(true);
	});
});

describe("a struct unsized", () => {
	it("reads and writes its other fields in the struct", () => {
		const held = { label: "a", value: 1 };
		const shown = struct({ value: held }, "value", object);
		shown.label = "b";
		shown.value.data = 2;
		expect(held).toEqual({ label: "b", value: 2 });
		expect(address(shown)).toBe(address(held));
	});

	it("follows the struct a cell is given", () => {
		const cell = newRefCell({ label: "a", value: 1 });
		const shown = refCell(cell, (held) => struct(held, "value", object));
		replaceRefCell(cell, { label: "b", value: 2 });
		expect([shown.value.label, shown.value.value.data]).toEqual(["b", 2]);
	});

	it("is destroyed as the struct it was made of", () => {
		const inner = { value: 1 };
		const held = { label: "a", inner };
		const shown = struct({ value: held }, "inner", (outer) => struct(outer, "value", object));
		expect(source(shown)).toBe(held);
		expect(source(held)).toBe(held);
		const dropped: unknown[] = [];
		glue(shown, (value: unknown) => dropped.push(value))?.(1);
		expect(dropped).toEqual([shown.inner.value]);
		expect(glue(shown, undefined)).toBeUndefined();
	});

	it("keeps no records of its own for its destructor, which reads the struct's", () => {
		type Holding<T> = { label: string; value: T; readonly [RECORDS]: [(value: T) => string] };
		const held: Holding<number> = { label: "a", value: 1, [RECORDS]: [(value) => String(value)] };
		const shown: Holding<{ data: number }> = struct({ value: held }, "value", object);
		expect(RECORDS in shown).toBe(false);
		expect(source(shown)).toBe(held);
	});

	it("is a buffered writer of the object a buffered writer's is", () => {
		const writer = newBufWriter<number[], number[]>([], VecWrite, heldReach);
		const shown: BufWriter<{ data: number[] }> = struct({ value: writer }, "inner", object);
		shown.buf.push(1);
		expect(writer.buf).toEqual([1]);
		expect(shown.inner.data).toBe(writer.inner);
	});
});
