import { describe, expect, it } from "vitest";
import type { Cow } from "../src/borrow/cow.ts";
import {
	handedBack,
	handedCopy,
	handedElements,
	handedParts,
	handedRef,
	handedShell,
	handedSlice,
	lending,
	lentMut,
	lentMutRef,
	plainIn,
	returned,
} from "../src/borrow/kept-handed.ts";
import { plainGivenIn } from "../src/borrow/kept-places.ts";
import { address, rowAddress } from "../src/lang/address.ts";
import { cell, isRef, placeOfRef, type Ref } from "../src/lang/ref.ts";
import { placedSlice } from "../src/ptr/slices.ts";
import type { Slice } from "../src/vec/indexing.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";

type Row = Cow<Slice<number>, number[]>;
/** A row as generic code holds it, its borrow placed. */
type Shell = Cow<Slice<number> | Ref<Slice<number>>, number[]>;

/** Where what a shell borrows lies, which is none where it is owned. */
const lyingAt = (shell: Cow<unknown, unknown>): bigint | undefined => {
	const lent: unknown = shell[0];
	return isRef(lent) ? placeOfRef(lent)?.address : undefined;
};

describe("a Cow the caller hands generic code, as a shell of its own", () => {
	it("borrows where the caller's slice lies, and leaves the caller's as it holds it", () => {
		const row = [1, 2, 3];
		const caller: Row = { tag: "Borrowed", 0: row };
		const shell = handedShell(caller, 4n, 4n, false);
		expect(shell).not.toBe(caller);
		expect(caller).toEqual({ tag: "Borrowed", 0: row });
		expect(lyingAt(shell)).toBe(rowAddress(row, 4n, 4n));
		expect(address(shell)).toBe(address(caller));
		expect(plainGivenIn(shell)).toBe(caller);
		expect(caller[0]).toBe(row);
	});

	it("gives back the caller's as it was where it is shared, and with what it wrote where it is lent", () => {
		const shared: Row = { tag: "Borrowed", 0: [1] };
		const seen = handedShell(shared, 4n, 4n, false);
		Object.assign(seen, { tag: "Owned", 0: [9] });
		expect(plainGivenIn(seen)).toEqual({ tag: "Borrowed", 0: [1] });
		const owned: Row = { tag: "Borrowed", 0: [1] };
		const written = handedShell(owned, 4n, 4n, true);
		Object.assign(written, { tag: "Owned", 0: [9] });
		expect(plainGivenIn(written)).toBe(owned);
		expect(owned).toEqual({ tag: "Owned", 0: [9] });
		expect(handedBack({ tag: "Owned", 0: [] })).toBeUndefined();
	});

	it("hands a shell in place of a &mut to a Cow, and writes it back through the &mut as the call ends", () => {
		const place: Row | Ref<Row> = cell<Row>({ tag: "Borrowed", 0: [4, 5] });
		const lent = lending();
		const handed = lentMut<Row, Shell>(
			lent,
			place,
			(value) => handedShell(value, 4n, 4n, true),
			(value) => plainGivenIn<Slice<number>, number[]>(value),
		);
		expect(handed).not.toBe(place);
		expect(isRef(place) && place.v).toEqual({ tag: "Borrowed", 0: [4, 5] });
		if (!isRef(handed)) Object.assign(handed, { tag: "Owned", 0: [6] });
		returned(lent);
		expect(isRef(place) && place.v).toEqual({ tag: "Owned", 0: [6] });
	});

	it("keeps a &mut of a &mut to a Cow the place of what it lends, the shell in it until the call ends", () => {
		const caller: Row = { tag: "Borrowed", 0: [4, 5] };
		const place = cell<Row>(caller);
		const lent = lending();
		const handed = lentMutRef<Row, Shell>(
			lent,
			place,
			(value) => handedShell(value, 4n, 4n, true),
			(value) => plainGivenIn<Slice<number>, number[]>(value),
		);
		expect(isRef(handed)).toBe(true);
		expect(handed.v).not.toBe(caller);
		Object.assign(handed.v, { tag: "Owned", 0: [6] });
		returned(lent);
		expect(place.v).toBe(caller);
		expect(caller).toEqual({ tag: "Owned", 0: [6] });
	});

	it("lends an object that is its own place as itself where what it lends may be a reference", () => {
		const caller: Row = { tag: "Borrowed", 0: [4, 5] };
		const lent = lending();
		const handed = lentMutRef<Row, Shell>(
			lent,
			caller,
			(value) => handedShell(value, 4n, 4n, true),
			(value) => plainGivenIn<Slice<number>, number[]>(value),
		);
		expect(isRef(handed)).toBe(false);
		Object.assign(handed, { tag: "Owned", 0: [6] });
		returned(lent);
		expect(caller).toEqual({ tag: "Owned", 0: [6] });
	});

	it("places what else a &mut lends in itself, and makes it the caller's again last first", () => {
		type Counted = { readonly count: number };
		const order: string[] = [];
		const first = cell<Counted>({ count: 1 });
		const second = cell<Counted>({ count: 2 });
		const lent = lending();
		lentMut<Counted, Counted>(
			lent,
			first,
			(held) => ({ count: held.count * 10 }),
			(held) => {
				order.push("first");
				return { count: held.count + 1 };
			},
		);
		lentMut<Counted, Counted>(
			lent,
			second,
			(held) => held,
			(held) => {
				order.push("second");
				return held;
			},
		);
		expect(first.v).toEqual({ count: 10 });
		returned(lent);
		expect(order).toEqual(["second", "first"]);
		expect(first.v).toEqual({ count: 11 });
		expect(lent).toEqual([]);
	});
});

describe("what generic code is shared, as copies that lie where what they copy does", () => {
	it("copies a vector's elements, each lying where the element it copies does", () => {
		const values: Row[] = [
			{ tag: "Borrowed", 0: [1] },
			{ tag: "Owned", 0: [2] },
		];
		const copy = handedElements(values, (value) => handedShell(value, 4n, 4n, false));
		expect(copy).not.toBe(values);
		expect(values[0]).toEqual({ tag: "Borrowed", 0: [1] });
		expect(rowAddress(copy, 16n, 8n)).toBe(rowAddress(values, 16n, 8n));
	});

	it("copies what a slice lends, lying where its range does", () => {
		const array = [10, 20, 30, 40];
		const copy = handedSlice(new SliceMut(array, 1, 3), (value: number) => value + 1);
		expect(copy).toEqual([21, 31]);
		expect(rowAddress(copy, 4n, 4n)).toBe(rowAddress(array, 4n, 4n) + 4n);
	});

	it("copies a struct with its parts written over, of the same prototype and address", () => {
		class Pair {
			constructor(
				readonly left: Row,
				readonly right: number,
			) {}
		}
		const pair = new Pair({ tag: "Borrowed", 0: [1] }, 2);
		const made = handedParts<Pair, { readonly left: Shell; readonly right: number }>(pair, { left: handedShell(pair.left, 4n, 4n, false) });
		expect(made).toBeInstanceOf(Pair);
		expect(made.right).toBe(2);
		expect(made.left).not.toBe(pair.left);
		expect(address(made)).toBe(address(pair));
		expect(handedCopy([1, 2])).toEqual([1, 2]);
	});

	it("reads a shared reference as a Ref of what it makes, at the same place", () => {
		const row = [3];
		const place = placedSlice(row, 4n, 4n);
		const made = handedRef<number[], number[]>(place, (value) => value.map((each) => each * 2));
		expect(isRef(made) && made.v).toEqual([6]);
		expect(isRef(made) && placeOfRef(made)?.address).toBe(placeOfRef(place)?.address);
		expect(row).toEqual([3]);
		expect(handedRef<{ count: number }, number>({ count: 1 }, (held) => held.count)).toBe(1);
	});
});

describe("a Cow generic code holds, made the caller's in itself for a method of the caller's", () => {
	it("takes the slice out of the Ref it lends", () => {
		const row = [7];
		const held: Cow<number[] | Ref<number[]>, number[]> = { tag: "Borrowed", 0: cell(row) };
		const made = plainIn(held);
		expect(made).toBe(held);
		expect(made[0]).toBe(row);
	});
});
