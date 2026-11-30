import { describe, expect, it } from "vitest";
import { Cell, LocalKey, RefCell, type CellType, type LocalKeyType } from "../src/index.ts";
import type { Default } from "../src/lang/traits.ts";

const numberDefault: Default<number> = { default: () => 0 };

describe("LocalKey", () => {
	it("runs the initializer once, the first time the key is read", () => {
		const made: number[] = [];
		const key = LocalKey.new(() => {
			made.push(made.length);
			return Cell.new(5);
		});
		expect(made).toEqual([]);
		expect(LocalKey.get(key)).toBe(5);
		expect(LocalKey.with(key, (cell) => Cell.get(cell) + 1)).toBe(6);
		expect(made).toEqual([0]);
	});

	it("sets a value without the initializer where the key was never read", () => {
		const made: number[] = [];
		const key = LocalKey.new(() => {
			made.push(1);
			return Cell.new(5);
		});
		LocalKey.setCell(key, 9);
		expect(LocalKey.get(key)).toBe(9);
		expect(made).toEqual([]);
		LocalKey.setCell(key, 3);
		expect(LocalKey.get(key)).toBe(3);
	});

	it("drops values replaced through Cell and RefCell keys", () => {
		const dropped: string[] = [];
		const cellKey = LocalKey.new(() => Cell.new("cell old"));
		LocalKey.get(cellKey);
		LocalKey.setCell(cellKey, "cell new", (value) => dropped.push(value));
		const refCellKey = LocalKey.new(() => RefCell.new("ref old"));
		LocalKey.withBorrow(refCellKey, () => undefined);
		LocalKey.setRefCell(refCellKey, "ref new", (value) => dropped.push(value));
		expect(dropped).toEqual(["cell old", "ref old"]);
	});

	it("takes, replaces and updates a cell's value", () => {
		const key = LocalKey.new(() => Cell.new(4));
		expect(LocalKey.replaceCell(key, 7)).toBe(4);
		LocalKey.update(key, (value) => value * 2);
		expect(LocalKey.takeCell(key, numberDefault)).toBe(14);
		expect(LocalKey.get(key)).toBe(0);
	});

	it("keeps the value an initializer makes over one it made reading its own key", () => {
		let depth = 0;
		const seen: number[] = [];
		const key: LocalKeyType<CellType<number>> = LocalKey.new(() => {
			depth += 1;
			const level = depth;
			if (level === 1) seen.push(LocalKey.get(key));
			return Cell.new(level * 10);
		});
		expect(LocalKey.get(key)).toBe(10);
		expect(seen).toEqual([20]);
	});

	it("makes the value again after an initializer that panicked", () => {
		let attempts = 0;
		const key = LocalKey.new(() => {
			attempts += 1;
			if (attempts === 1) throw new Error("first attempt");
			return Cell.new(attempts);
		});
		expect(() => LocalKey.get(key)).toThrow("first attempt");
		expect(LocalKey.get(key)).toBe(2);
	});

	it("gives try_with's closure value as Ok", () => {
		const key = LocalKey.new(() => Cell.new(1));
		expect(LocalKey.tryWith(key, (cell) => Cell.get(cell))).toEqual({ ok: true, value: 1 });
	});

	it("borrows a RefCell's value for with_borrow and with_borrow_mut", () => {
		const key = LocalKey.new(() => RefCell.new(1));
		LocalKey.withBorrowMut(key, (place) => {
			place.v += 4;
		});
		expect(LocalKey.withBorrow(key, (value) => value)).toBe(5);
		const listKey = LocalKey.new(() => RefCell.new([1, 2]));
		LocalKey.withBorrowMutObject(listKey, (list) => list.push(3));
		expect(LocalKey.withBorrow(listKey, (list) => list.length)).toBe(3);
	});

	it("panics as RefCell does where a borrow conflicts, and gives the borrow back", () => {
		const key = LocalKey.new(() => RefCell.new(1));
		expect(() =>
			LocalKey.withBorrow(key, () => LocalKey.withBorrowMut(key, (place) => place.v)),
		).toThrow("RefCell already borrowed");
		expect(() =>
			LocalKey.withBorrowMut(key, () => LocalKey.withBorrow(key, (value) => value)),
		).toThrow("RefCell already mutably borrowed");
		expect(LocalKey.withBorrowMut(key, (place) => place.v)).toBe(1);
	});

	it("sets, takes and replaces a RefCell's value through a mutable borrow", () => {
		const key = LocalKey.new(() => RefCell.new(2));
		LocalKey.setRefCell(key, 6);
		expect(LocalKey.replaceRefCell(key, 8)).toBe(6);
		expect(LocalKey.takeRefCell(key, numberDefault)).toBe(8);
		expect(LocalKey.withBorrow(key, (value) => value)).toBe(0);
		expect(() =>
			LocalKey.withBorrow(key, () => LocalKey.setRefCell(key, 1)),
		).toThrow("RefCell already borrowed");
	});
});
