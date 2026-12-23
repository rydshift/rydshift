import { describe, expect, it } from "vitest";
import { Clone as CloneCow, type Cow, deref, intoOwned, PartialEq as PartialEqCow, plain, toMut, type ToOwned } from "../src/borrow/cow.ts";
import { cell } from "../src/lang/ref.ts";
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
});
