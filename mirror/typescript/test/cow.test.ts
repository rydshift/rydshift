import { describe, expect, it } from "vitest";
import { Clone as CloneCow, type Cow, deref, derefKept, intoOwned, PartialEq as PartialEqCow, plain, plainGiven, placedRow, toMut, type ToOwned } from "../src/borrow/cow.ts";
import { cell, isRef, type Ref } from "../src/lang/ref.ts";
import type { RustString } from "../src/string/rust-string.ts";
import { ToOwnedStr } from "../src/string/records.ts";
import type { PartialEq } from "../src/lang/traits.ts";

/** `ToOwned` of a slice of numbers, which counts the copies it makes. */
function counting(): { copies: number[]; owned: ToOwned<number[], number[]> } {
	const copies: number[] = [];
	return {
		copies,
		owned: {
			toOwned: (value) => { copies.push(value.length); return [...value]; },
			owned_0: { borrow: (owned) => owned },
		},
	};
}

const sliceEq: PartialEq<number[]> = {
	eq: (left, right) => left.length === right.length && left.every((value, index) => value === right[index]),
};

describe("Cow", () => {
	it("makes what it borrows its own once, by to_owned, and changes that", () => {
		const { copies, owned } = counting();
		const borrowed = [1, 2];
		const cow: Cow<number[], number[]> = { tag: "Borrowed", 0: borrowed };
		toMut(cow, owned).push(3);
		toMut(cow, owned).push(4);
		expect(cow).toEqual({ tag: "Owned", 0: [1, 2, 3, 4] });
		expect(borrowed).toEqual([1, 2]);
		expect(copies).toEqual([2]);
	});

	it("gives what it owns, and copies what it borrows", () => {
		const { copies, owned } = counting();
		const kept = [5];
		expect(intoOwned({ tag: "Owned", 0: kept }, owned)).toBe(kept);
		expect(intoOwned({ tag: "Borrowed", 0: kept }, owned)).not.toBe(kept);
		expect(copies).toEqual([1]);
	});

	it("clones a borrow as the borrow, and what it owns by to_owned", () => {
		const { copies, owned } = counting();
		const kept = [7, 8];
		const clone = CloneCow(owned);
		expect(clone.clone({ tag: "Borrowed", 0: kept })[0]).toBe(kept);
		expect(clone.clone({ tag: "Owned", 0: kept })[0]).not.toBe(kept);
		expect(copies).toEqual([2]);
	});

	it("compares what each holds, borrowed or owned", () => {
		const { owned } = counting();
		const equal = PartialEqCow(sliceEq, owned, owned);
		expect(equal.eq({ tag: "Borrowed", 0: [1] }, { tag: "Owned", 0: [1] })).toBe(true);
		expect(equal.eq({ tag: "Borrowed", 0: [1] }, { tag: "Owned", 0: [2] })).toBe(false);
	});

	it("borrows what it owns through ToOwned, where the two are held apart", () => {
		const owned: Cow<string, RustString> = { tag: "Owned", 0: ToOwnedStr.toOwned("text") };
		expect(deref(owned, ToOwnedStr)).toBe("text");
		expect(deref<string, RustString>({ tag: "Borrowed", 0: "lent" }, ToOwnedStr)).toBe("lent");
		const textEq: PartialEq<string> = { eq: (left, right) => left === right };
		expect(PartialEqCow<string, RustString, string, RustString>(textEq, ToOwnedStr, ToOwnedStr).eq(owned, { tag: "Borrowed", 0: "text" })).toBe(true);
	});
});

describe("a Cow whose borrow keeps where it lies", () => {
	it("is the Cow of the value it borrows to generic code, and of what it owns as it is", () => {
		const borrowed: Cow<ReturnType<typeof cell<number>>, number> = { tag: "Borrowed", 0: cell(4) };
		expect(plain(borrowed)).toEqual({ tag: "Borrowed", 0: 4 });
		const owned: Cow<ReturnType<typeof cell<number>>, number> = { tag: "Owned", 0: 5 };
		expect(plain(owned)).toBe(owned);
	});

	it("is the Cow of the value generic code that keeps the place gives, an object as itself", () => {
		const lent: Cow<number | Ref<number>, number> = { tag: "Borrowed", 0: cell(6) };
		expect(plainGiven(lent)).toEqual({ tag: "Borrowed", 0: 6 });
		const row = [1, 2];
		const object: Cow<number[] | Ref<number[]>, number[]> = { tag: "Borrowed", 0: row };
		const given = plainGiven(object);
		expect(given.tag === "Borrowed" && given[0]).toBe(row);
		const owned: Cow<number | Ref<number>, number> = { tag: "Owned", 0: 7 };
		expect(plainGiven(owned)).toBe(owned);
	});

	it("dereferences what generic code that keeps the place holds, a Ref or an object", () => {
		const { owned } = counting();
		const row = [1];
		expect(derefKept<number[], number[]>({ tag: "Borrowed", 0: cell(row) }, owned)).toBe(row);
		expect(derefKept<number[], number[]>({ tag: "Borrowed", 0: row }, owned)).toBe(row);
		const kept = [2];
		expect(derefKept<number[], number[]>({ tag: "Owned", 0: kept }, owned)).toBe(kept);
	});

	it("lends generic code that keeps the place a slice it borrows as the reference to where it lies", () => {
		const row = [1, 2, 3];
		const placed = placedRow<number, number[]>({ tag: "Borrowed", 0: row }, 4n, 4n);
		const lent = placed.tag === "Borrowed" ? placed[0] : undefined;
		expect(lent !== undefined && isRef(lent) && lent.v).toBe(row);
		const owned: Cow<number[], number[]> = { tag: "Owned", 0: [4] };
		expect(placedRow(owned, 4n, 4n)).toBe(owned);
	});
});
