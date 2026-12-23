import { describe, expect, it } from "vitest";
import { borrowMut, newRefCell } from "../src/cell/cell.ts";
import { dropBorrowRefMut } from "../src/cell/borrow-guards.ts";
import { address } from "../src/ptr/ptr.ts";
import { guardLent } from "../src/ptr/payloads.ts";

describe("what a guard lends generic code through a bound", () => {
	it("changes what the cell holds where no borrow placed the guard, and has no address", () => {
		const cell = newRefCell(6);
		const guard = borrowMut(cell);
		const lent = guardLent(guard);
		lent.v = 8;
		expect(lent.v).toBe(8);
		expect(() => address(lent)).toThrow("the address of what a guard lends, which no borrow placed");
		dropBorrowRefMut(guard);
		expect(cell.value).toBe(8);
	});
});
