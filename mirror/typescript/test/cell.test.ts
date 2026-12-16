import { describe, expect, it } from "vitest";
import { Formatter, toString as toStringFormatter, writeStrFormatter } from "../src/fmt/fmt.ts";
import { unwrapSome } from "../src/option/option.ts";
import { cell } from "../src/lang/ref.ts";
import { len } from "../src/vec/basics.ts";
import { sliceMut } from "../src/vec/indexing.ts";
import type { Clone, Debug, Default } from "../src/lang/traits.ts";
import {
	BorrowRef,
	BorrowRefMut,
	clone as cloneBorrowRef,
	dropBorrowRef,
	dropBorrowRefMut,
	map as mapBorrowRef,
	mapObjectToRef as mapObjectToRefBorrowRefMut,
	mapRef as mapRefBorrowRefMut,
	mapRefToObject as mapRefToObjectBorrowRefMut,
} from "../src/cell/borrow-guards.ts";
import {
	Cell,
	RefCell,
	DebugRefCell,
	borrowMut as borrowMutRefCell,
	borrowRefCell,
	get as getCell,
	getMutCell,
	getMutRefCell,
	intoInnerCell,
	newCell,
	newRefCell,
	replaceCell,
	replaceWithRef as replaceWithRefRefCell,
	set as setCell,
	fromMutCell,
	swapCell,
	swapRefCell,
	takeCell,
	tryBorrow as tryBorrowRefCell,
	tryBorrowMut as tryBorrowMutRefCell,
} from "../src/cell/cell.ts";
import {
	Rc,
	Weak,
	clone as cloneRc,
	downgrade as downgradeRc,
	dropRc,
	intoInner as intoInnerRc,
	makeMutRef as makeMutRefRc,
	newRc,
	newWeak,
	strongCountRc,
	strongCountWeak,
	tryUnwrap as tryUnwrapRc,
	upgrade as upgradeWeak,
	weakCountRc,
	weakCountWeak,
} from "../src/rc/rc.ts";
import {
	Mutex,
	PoisonError,
	RwLock,
	DebugMutex,
	DebugRwLock,
	dropMutexGuard,
	dropRwLockReadGuard,
	dropRwLockWriteGuard,
	intoInner as intoInnerMutex,
	lock as lockMutex,
	newMutex,
	newRwLock,
	read as readRwLock,
	tryLock as tryLockMutex,
	write as writeRwLock,
} from "../src/sync/sync.ts";
import { Mem, PoisonError as PoisonErrorNamespace, TryLockError } from "../src/index.ts";

const numberDefault: Default<number> = { default: () => 0 };
const numberClone: Clone<number> = { clone: (value) => value };
const numberDebug: Debug<number> = {
  fmt: (value, formatter) => writeStrFormatter(formatter, String(value)),
};

function rendered<T>(value: T, record: Debug<T>): string {
  const formatter = new Formatter();
  record.fmt(value, formatter);
  return toStringFormatter(formatter);
}

describe("Cell and RefCell", () => {
  it("implements Cell replacement, defaults, and swapping", () => {
    const left = newCell(3);
    const right = newCell(7);
    expect(getCell(left)).toBe(3);
    setCell(left, 4);
    expect(replaceCell(left, 5)).toBe(4);
    swapCell(left, right);
    expect([getCell(left), getCell(right)]).toEqual([7, 5]);
    expect(takeCell(left, numberDefault)).toBe(7);
    expect(intoInnerCell(left)).toBe(0);
  });

  it("drops the value Cell.set replaces after storing the new one", () => {
    const events: string[] = [];
    const source = newCell("old");
    setCell(source, "new", (value) => events.push(`${value} while ${source.value}`));
    expect(events).toEqual(["old while new"]);
  });

  it("tracks shared and mutable borrows until every guard is dropped", () => {
    const value = newRefCell(2);
    const first = borrowRefCell(value);
    const second = cloneBorrowRef(first);
    dropBorrowRef(first);
    expect(() => borrowMutRefCell(value)).toThrow(
      "RefCell already borrowed",
    );
    dropBorrowRef(second);
    const mutable = borrowMutRefCell(value);
    expect(() => borrowRefCell(value)).toThrow(
      "RefCell already mutably borrowed",
    );
    mutable.v = 8;
    dropBorrowRefMut(mutable);
    expect(borrowRefCell(value).v).toBe(8);
  });

  it("returns Result values from non-panicking borrows", () => {
    const value = newRefCell(1);
    const mutable = borrowMutRefCell(value);
    expect(tryBorrowRefCell(value).ok).toBe(false);
    expect(tryBorrowMutRefCell(value).ok).toBe(false);
    dropBorrowRefMut(mutable);
    const shared = tryBorrowRefCell(value);
    expect(shared.ok).toBe(true);
    if (shared.ok) dropBorrowRef(shared.value);
  });

  it("transfers borrow ownership through mapped guards", () => {
    const value = newRefCell({ count: 3 });
    const shared = mapBorrowRef(borrowRefCell(value), (inner) => inner.count);
    expect(shared.v).toBe(3);
    expect(() => borrowMutRefCell(value)).toThrow("RefCell already borrowed");
    dropBorrowRef(shared);

    const number = newRefCell(4);
    const mapped = mapRefBorrowRefMut(borrowMutRefCell(number), (inner) => inner);
    mapped.v = 9;
    dropBorrowRefMut(mapped);
    expect(borrowRefCell(number).v).toBe(9);
  });

  it("implements replacement, swapping, and Debug", () => {
    const left = newRefCell(2);
    const right = newRefCell(5);
    expect(replaceWithRefRefCell(left, (value) => {
      value.v += 4;
      return value.v + 1;
    })).toBe(6);
    swapRefCell(left, right);
    const leftGuard = borrowRefCell(left);
    const rightGuard = borrowRefCell(right);
    expect([leftGuard.v, rightGuard.v]).toEqual([5, 7]);
    dropBorrowRef(rightGuard);
    dropBorrowRef(leftGuard);
    expect(rendered(left, DebugRefCell(numberDebug))).toBe(
      "RefCell { value: 5 }",
    );
    const held = borrowMutRefCell(left);
    expect(rendered(left, DebugRefCell(numberDebug))).toBe(
      "RefCell { value: <borrowed> }",
    );
    dropBorrowRefMut(held);
    expect(() => swapRefCell(left, left)).toThrow(
      "RefCell already borrowed",
    );
  });
});
describe("Mutex and RwLock", () => {
  it("releases mutex guards and exposes mutable values", () => {
    const mutex = newMutex(5);
    const first = lockMutex(mutex);
    expect(first.ok).toBe(true);
    if (first.ok) {
      first.value.v += 1;
      expect(tryLockMutex(mutex).ok).toBe(false);
      expect(rendered(mutex, DebugMutex(numberDebug))).toBe(
        'Mutex { data: "<locked>", poisoned: false, .. }',
      );
      dropMutexGuard(first.value);
    }
    const second = lockMutex(mutex);
    expect(second.ok).toBe(true);
    if (second.ok) dropMutexGuard(second.value);
    expect(intoInnerMutex(mutex)).toEqual({ ok: true, value: 6 });
  });

  it("gives back the guard a poisoned lock was taken with", () => {
    const poisoned = new PoisonError("guard");
    expect(PoisonErrorNamespace.intoInner(poisoned)).toBe("guard");
    expect(PoisonErrorNamespace.getRef(poisoned)).toBe("guard");
  });

  it("supports shared reads, exclusive writes, and exact Debug output", () => {
    const lock = newRwLock(5);
    const first = readRwLock(lock);
    const second = readRwLock(lock);
    expect(first.ok && second.ok).toBe(true);
    if (first.ok) dropRwLockReadGuard(first.value);
    if (second.ok) dropRwLockReadGuard(second.value);
    const writer = writeRwLock(lock);
    if (writer.ok) {
      writer.value.v = 7;
      dropRwLockWriteGuard(writer.value);
    }
    expect(rendered(lock, DebugRwLock(numberDebug))).toBe(
      "RwLock { data: 7, poisoned: false, .. }",
    );
    expect(rendered(newMutex(5), DebugMutex(numberDebug))).toBe(
      "Mutex { data: 5, poisoned: false, .. }",
    );
  });

  it("formats held locks like std", () => {
    const lock = newRwLock(5);
    const writer = writeRwLock(lock);
    expect(rendered(lock, DebugRwLock(numberDebug))).toBe(
      "RwLock { data: <locked>, poisoned: false, .. }",
    );
    if (writer.ok) dropRwLockWriteGuard(writer.value);
    const mutex = newMutex(5);
    const guard = lockMutex(mutex);
    const attempt = tryLockMutex(mutex);
    expect(attempt.ok).toBe(false);
    if (!attempt.ok) {
      expect(rendered(attempt.error, TryLockError.Debug)).toBe('"WouldBlock"');
    }
    if (guard.ok) dropMutexGuard(guard.value);
  });
});

describe("Rc, Weak, and Mem", () => {
  it("maintains strong and weak counts and upgrades Weak pointers", () => {
    const original = newRc(4);
    const weak = downgradeRc(original);
    const clone = cloneRc(original);
    expect([strongCountRc(original), weakCountRc(original)]).toEqual([2, 1]);
    const upgraded = upgradeWeak(weak);
    expect(upgraded).not.toBeNull();
    if (upgraded !== null) dropRc(unwrapSome(upgraded));
    dropRc(clone);
    dropRc(original);
    expect(strongCountWeak(weak)).toBe(0);
    expect(weakCountWeak(weak)).toBe(0);
    expect(upgradeWeak(weak)).toBeNull();
  });

  it("implements consuming and copy-on-write Rc operations", () => {
    const unique = newRc(3);
    expect(tryUnwrapRc(unique)).toEqual({ ok: true, value: 3 });

    const shared = newRc(7);
    const clone = cloneRc(shared);
    const failed = tryUnwrapRc(clone);
    expect(failed.ok).toBe(false);
    if (!failed.ok) dropRc(failed.error);
    expect(intoInnerRc(shared)).toBe(7);

    const cow = newRc(10);
    const cowClone = cloneRc(cow);
    makeMutRefRc(cow, numberClone).v = 11;
    expect([cow.value, cowClone.value]).toEqual([11, 10]);
    dropRc(cow);
    dropRc(cowClone);
  });

  it("supports empty Weak pointers", () => {
    const empty = newWeak<number>();
    expect(strongCountWeak(empty)).toBe(0);
    expect(weakCountWeak(empty)).toBe(0);
    expect(upgradeWeak(empty)).toBeNull();
  });

  it("swaps and replaces value-like and object-like places", () => {
    const left = cell(1);
    const right = cell(2);
    Mem.swap(left, right);
    expect([left.v, right.v]).toEqual([2, 1]);
    expect(Mem.take(left, numberDefault)).toBe(2);

    const leftObject = { value: 3 };
    const rightObject = { value: 8 };
    Mem.swapObjects(leftObject, rightObject);
    expect([leftObject.value, rightObject.value]).toEqual([8, 3]);
    const previous = Mem.replaceObject(leftObject, { value: 9 });
    expect([previous.value, leftObject.value]).toEqual([8, 9]);

    const array = [1, 2];
    expect(Mem.replaceArray(array, [3])).toEqual([1, 2]);
    expect(array).toEqual([3]);
    expect(Mem.cloneSlice([4, 5], numberClone)).toEqual([4, 5]);
  });

  it("replaces and swaps through whatever the holder of a generic reference keeps", () => {
    const held = { value: 1 };
    // What the object held is moved out: the holder's object is the same one.
    const previous = Mem.replaceThrough(held, { value: 2 });
    expect(previous).not.toBe(held);
    expect([previous.value, held.value]).toEqual([1, 2]);
    const boxed = cell(1);
    expect(Mem.replaceThrough(boxed, 2)).toBe(1);
    expect(boxed.v).toBe(2);
    const list = [1, 2];
    expect(Mem.replaceThrough(list, [7])).toEqual([1, 2]);
    expect(list).toEqual([7]);
    expect(() => Mem.replaceThrough(1, 2)).toThrow("not an object or a Ref");

    const other = { value: 9 };
    Mem.swapThrough(held, other);
    expect([held.value, other.value]).toEqual([9, 2]);
    const rebound = cell({ value: 5 });
    Mem.swapThrough(held, rebound);
    expect([held.value, rebound.v.value]).toEqual([5, 9]);
    Mem.swapThrough(rebound, held);
    expect([held.value, rebound.v.value]).toEqual([9, 5]);
    const left = cell(1);
    const right = cell(2);
    Mem.swapThrough(left, right);
    expect([left.v, right.v]).toEqual([2, 1]);
  });
});

describe("a mutable guard mapped across a value and an object", () => {
  it("borrows a value-like part of an object through the place the closure gives", () => {
    const owner = newRefCell({ level: 3, name: "a" });
    const level = mapObjectToRefBorrowRefMut(
      borrowMutRefCell(owner),
      (value) => ({ get v() { return value.level; }, set v(next: number) { value.level = next; } }),
    );
    level.v += 1;
    expect(level.v).toBe(4);
    dropBorrowRefMut(level);
    expect(borrowRefCell(owner).v).toEqual({ level: 4, name: "a" });
  });

  it("reaches an object through a value-like one, and keeps the borrow until it is dropped", () => {
    const owner = newRefCell<number[] | null>([1, 2]);
    const items = mapRefToObjectBorrowRefMut(borrowMutRefCell(owner), (place) => unwrapSome(place.v));
    items.v.push(3);
    expect(() => borrowRefCell(owner)).toThrow("already mutably borrowed");
    dropBorrowRefMut(items);
    expect(borrowRefCell(owner).v).toEqual([1, 2, 3]);
  });
});

describe("Cell::get_mut", () => {
	it("reaches the value of a cell, or of the place that holds one", () => {
		const held = newCell(3);
		expect(getMutCell(held)).toBe(3);
		const place = cell(newCell(4));
		getMutRefCell(place).v = 8;
		expect(getCell(place.v)).toBe(8);
	});
});

describe("Cell::from_mut", () => {
	it("reads and writes the place a reference object reaches", () => {
		const place = cell(4);
		const made = fromMutCell(place);
		expect(getCell(made)).toBe(4);
		setCell(made, 9);
		expect(place.v).toBe(9);
		place.v = 2;
		expect(getCell(made)).toBe(2);
	});

	it("replaces an object in place, keeping it the one the borrow reached", () => {
		const point = { x: 1, y: 2 };
		const made = fromMutCell(point);
		expect(made.value).toBe(point);
		setCell(made, { x: 5, y: 6 });
		expect(point).toEqual({ x: 5, y: 6 });
		expect(made.value).toBe(point);
	});

	it("takes an object out to one of its own, leaving the default in the borrowed one", () => {
		const point = { x: 1, y: 2 };
		const made = fromMutCell(point);
		setCell(made, { x: 5, y: 6 });
		const taken = takeCell(made, { default: () => ({ x: 0, y: 0 }) });
		expect(taken).toEqual({ x: 5, y: 6 });
		expect(taken).not.toBe(point);
		expect(point).toEqual({ x: 0, y: 0 });
	});

	it("swaps two borrowed objects, each keeping its own identity", () => {
		const left = { x: 1 };
		const right = { x: 2 };
		swapCell(fromMutCell(left), fromMutCell(right));
		expect([left.x, right.x]).toEqual([2, 1]);
	});

	it("holds a slice as the run the borrow lends, so a write to the slice is seen", () => {
		const numbers = [1, 2, 3];
		const made = fromMutCell(sliceMut(numbers, 0, 3));
		expect(len(made.value)).toBe(3);
		numbers[0] = 4;
		expect([...made.value]).toEqual([4, 2, 3]);
	});
});
