import { describe, expect, it } from "vitest";
import {
	handedCell,
	handedDeque,
	handedGuard,
	handedLazyCell,
	handedList,
	handedOnceCell,
	handedRc,
	handedRefCell,
} from "../src/borrow/kept-handed-holders.ts";
import { dropBorrowRefMut } from "../src/cell/borrow-guards.ts";
import { borrowMut, get, newCell, newRefCell, set } from "../src/cell/cell.ts";
import { laidOutCell, valuePlace } from "../src/cell/cell-places.ts";
import { force, fromOnceCell, type LazyCell, lazyNew } from "../src/cell/once.ts";
import type { Location } from "../src/lang/location.ts";
import { tracking } from "../src/lang/tracked.ts";
import { newLinkedList, pushBack as pushList } from "../src/collections/linked-list/linked-list.ts";
import { newVecDeque, pushBack as pushDeque } from "../src/collections/vec-deque/vec-deque.ts";
import { address, rowAddress, viewedOrigin } from "../src/lang/address.ts";
import { fixed } from "../src/ptr/ptr.ts";
import { clone, newRc } from "../src/rc/rc.ts";

/** A value as the caller holds it, and as generic code is handed it: a copy of its own. */
type Held = { readonly count: number; readonly handed?: true };

const handed = (held: Held): Held => ({ count: held.count, handed: true });
const lent = (held: Held): Held => ({ count: held.count, handed: true });
const given = (held: Held): Held => ({ count: held.count });

describe("a cell or a lock the caller shares with generic code, as a view of its own", () => {
	it("reads a copy of a cell's value, and writes what it sets as the caller's", () => {
		const cell = newCell<Held>({ count: 1 });
		const view = handedCell(cell, handed, given);
		expect(get(view)).toEqual({ count: 1, handed: true });
		expect(cell.value).toEqual({ count: 1 });
		set(view, { count: 2, handed: true });
		expect(cell.value).toEqual({ count: 2 });
		expect(address(view)).toBe(address(cell));
	});

	it("lends a RefCell's value in place while it is mutably borrowed, and makes it the caller's as the borrow ends", () => {
		const cell = newRefCell<Held>({ count: 3 });
		const view = handedRefCell(cell, handed, lent, given);
		expect(view.value).toEqual({ count: 3, handed: true });
		expect(cell.value).toEqual({ count: 3 });
		const guard = borrowMut(view);
		expect(cell.mutableBorrowed).toBe(true);
		expect(view.value).toEqual({ count: 3, handed: true });
		view.value = { count: 4, handed: true };
		expect(cell.value).toEqual({ count: 3 });
		dropBorrowRefMut(guard);
		expect(cell.mutableBorrowed).toBe(false);
		expect(cell.value).toEqual({ count: 4 });
		expect(() => borrowMut(cell)).not.toThrow();
	});

	it("reads a once cell's value as one copy for as long as the caller's is the same", () => {
		const cell = fromOnceCell<Held>({ count: 5 });
		const view = handedOnceCell(cell, handed, given);
		const first = view.slot;
		expect(first.full && first.value).toEqual({ count: 5, handed: true });
		expect(view.slot).toBe(first);
		expect(cell.slot.full && cell.slot.value).toEqual({ count: 5 });
	});
});

describe("a view of a cell, the cell it views to the rest of the runtime", () => {
	it("hands a closure that tracks its caller, forced through the view, the lines the caller's force would", () => {
		const seen: Location[] = [];
		const make = tracking<[], Held>((caller: Location) => {
			seen.push(caller);
			return { count: 8 };
		});
		const direct = lazyNew<Held>(make, "cell");
		force(direct);
		const viewed = handedLazyCell(lazyNew<Held>(make, "cell"), handed, given);
		expect(force(viewed)).toEqual({ count: 8, handed: true });
		expect(seen).toHaveLength(2);
		expect(seen[1]).toEqual(seen[0]);
	});

	it("is the cell it views where a borrow lays its value out, and as what it is a view of", () => {
		const cell = laidOutCell(newRefCell<Held>({ count: 9 }), 16n, 8n);
		const view = handedRefCell(cell, handed, lent, given);
		expect(viewedOrigin(view)).toBe(cell);
		expect(valuePlace(view)?.address).toBe(valuePlace(cell)?.address);
	});

	it("poisons the cell it views while the closure forced through it runs", () => {
		const lazy: LazyCell<Held> = lazyNew<Held>(() => force(lazy), "cell");
		const view = handedLazyCell(lazy, handed, given);
		expect(() => force(view)).toThrow("LazyCell instance has previously been poisoned");
	});
});

describe("a pointer or a guard the caller shares with generic code", () => {
	it("reads an Rc's value as a copy through an allocation that shares the counts", () => {
		const pointer = newRc<Held>({ count: 6 });
		const view = handedRc(pointer, handed);
		expect(view.value).toEqual({ count: 6, handed: true });
		expect(pointer.value).toEqual({ count: 6 });
		const other = clone(view);
		expect(pointer.allocation.strong).toBe(2);
		expect(other.value).toEqual({ count: 6, handed: true });
	});

	it("reads what a guard guards as a copy, and leaves the guard as it is", () => {
		const guard = fixed<Held>({ count: 7 });
		const view = handedGuard(guard, handed);
		expect(view.v).toEqual({ count: 7, handed: true });
		expect(guard.v).toEqual({ count: 7 });
	});
});

describe("a collection the caller shares with generic code, as a copy lying where it does", () => {
	it("copies a deque's ring, which lies where the caller's does", () => {
		const deque = newVecDeque<Held>();
		for (const count of [1, 2]) pushDeque(deque, { count });
		const view = handedDeque(deque, handed);
		expect(Array.from(view)).toEqual([
			{ count: 1, handed: true },
			{ count: 2, handed: true },
		]);
		expect(Array.from(deque)).toEqual([{ count: 1 }, { count: 2 }]);
		expect(rowAddress(view.ring, 16n, 8n)).toBe(rowAddress(deque.ring, 16n, 8n));
	});

	it("copies a list's nodes, each lying where the caller's does", () => {
		const list = newLinkedList<Held>();
		for (const count of [3, 4]) pushList(list, { count });
		const view = handedList(list, handed);
		expect(Array.from(view)).toEqual([
			{ count: 3, handed: true },
			{ count: 4, handed: true },
		]);
		expect(Array.from(list)).toEqual([{ count: 3 }, { count: 4 }]);
		expect(view.head).not.toBe(list.head);
		const [copied, original] = [view.head, list.head];
		expect(copied !== null && original !== null && address(copied) === address(original)).toBe(true);
	});
});
