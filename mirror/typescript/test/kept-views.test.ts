import { describe, expect, it } from "vitest";
import type { Cow } from "../src/borrow/cow.ts";
import { keptAsRef, keptBorrow, keptDeref } from "../src/borrow/kept-views.ts";
import { cell, deref, type Ref } from "../src/lang/ref.ts";

type Plain = Cow<number[], number[]>;
type Kept = Cow<number[] | Ref<number[]>, number[]>;

/** `value` as a `Kept` of either variant, which a place may hold. */
function held(value: Kept): Kept {
	return value;
}

/** What the standard record says a plain `Cow` lends: a place of its own of what it borrows or owns. */
function lentOf(holder: Plain | Ref<Plain>): Ref<number[]> {
	return cell(deref(holder)[0]);
}

const drop = () => undefined;

describe("the records of a Cow's views beside an impl that keeps where it borrows", () => {
	const row = [3, 4];
	const place = cell(row);
	const placed = held({ tag: "Borrowed", 0: place });
	const plainly = held({ tag: "Borrowed", 0: row });
	const ownedRow = held({ tag: "Owned", 0: [5, 6] });

	it("derefs the value a placed borrow was made of, and lends the borrow's own place", () => {
		const kept = keptDeref({
			deref: (value: Plain) => value[0],
			derefLent: lentOf,
			Target_drop: drop,
		});
		expect(kept.deref(placed)).toBe(row);
		expect(kept.deref(ownedRow)).toEqual([5, 6]);
		expect(kept.derefLent?.(placed)).toBe(place);
		expect(kept.derefLent?.(cell(placed))).toBe(place);
		expect(kept.derefLent?.(plainly)?.v).toBe(row);
		expect(kept.derefLent?.(ownedRow)?.v).toEqual([5, 6]);
		expect(kept.Target_drop).toBe(drop);
	});

	it("views and borrows as it derefs", () => {
		const viewed = keptAsRef({ asRef: (value: Plain) => value[0], asRefLent: lentOf });
		expect(viewed.asRef(placed)).toBe(row);
		expect(viewed.asRefLent?.(placed)).toBe(place);
		expect(viewed.asRefLent?.(ownedRow)?.v).toEqual([5, 6]);
		const borrowed = keptBorrow({ borrow: (value: Plain) => value[0], borrowLent: lentOf });
		expect(borrowed.borrow(placed)).toBe(row);
		expect(borrowed.borrowLent?.(cell(placed))).toBe(place);
		expect(borrowed.borrow(plainly)).toBe(row);
	});

	it("says nothing of where a record that says nothing lends", () => {
		const kept = keptDeref({ deref: (value: Plain) => value[0] });
		expect(kept.deref(placed)).toBe(row);
		expect("derefLent" in kept).toBe(false);
	});
});
