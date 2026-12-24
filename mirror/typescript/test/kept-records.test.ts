import { describe, expect, it } from "vitest";
import { Clone as CloneCow, type Cow, Hash as HashCow, Ord as OrdCow, PartialEq as PartialEqCow, PartialOrd as PartialOrdCow, type ToOwned } from "../src/borrow/cow.ts";
import { keptClone, keptFmt, keptHash, keptOrd, keptPartialEq, keptPartialOrd } from "../src/borrow/kept-records.ts";
import type { Ordering } from "../src/cmp/cmp.ts";
import { Formatter } from "../src/fmt/fmt.ts";
import type { Hasher } from "../src/hash/hash.ts";
import { DefaultHasher } from "../src/hash/sip.ts";
import { cell, type Ref } from "../src/lang/ref.ts";
import type { Hash, Ord, PartialEq, PartialOrd } from "../src/lang/traits.ts";

const owned: ToOwned<number[], number[]> = {
	toOwned: (value) => [...value],
	owned_0: { borrow: (value) => value },
};

const sliceEq: PartialEq<number[]> = {
	eq: (left, right) => left.length === right.length && left.every((value, index) => value === right[index]),
};

/** Slices ordered by their first element. */
function byFirst(left: number[], right: number[]): Ordering {
	const first = left[0] ?? 0;
	const other = right[0] ?? 0;
	return first < other ? "Less" : first > other ? "Greater" : "Equal";
}

const sliceOrd: Ord<number[]> & PartialOrd<number[]> = { cmp: byFirst, partialCmp: byFirst };

type Kept = Cow<number[] | Ref<number[]>, number[]>;

/** `value` as a `Kept` of either variant, which a place may hold. */
function held(value: Kept): Kept {
	return value;
}

describe("the records of a Cow beside an impl that keeps where it borrows", () => {
	const row = [3, 4];
	const placed: Kept = { tag: "Borrowed", 0: cell(row) };
	const plainly: Kept = { tag: "Borrowed", 0: row };
	const ownedRow: Kept = { tag: "Owned", 0: [3, 4] };

	it("formats the value a Ref was placed as", () => {
		const written: unknown[] = [];
		const record = keptFmt<number[], number[]>({
			fmt: (value: Cow<number[], number[]>, _formatter: Formatter) => written.push(value[0]),
		});
		record.fmt(placed, new Formatter());
		record.fmt(plainly, new Formatter());
		expect(written).toEqual([row, row]);
	});

	it("compares and orders what each holds, placed or not", () => {
		const equal = keptPartialEq(PartialEqCow(sliceEq, owned, owned));
		expect(equal.eq(placed, ownedRow)).toBe(true);
		expect(equal.eq(placed, { tag: "Borrowed", 0: cell([5]) })).toBe(false);
		const ordered = keptPartialOrd(PartialOrdCow<number[], number[]>(sliceOrd, owned));
		expect(ordered.partialCmp(placed, { tag: "Owned", 0: [9] })).toBe("Less");
		expect(keptOrd(OrdCow<number[], number[]>(sliceOrd, owned)).cmp(placed, plainly)).toBe("Equal");
	});

	it("hashes the value a Ref was placed as", () => {
		const hashed: number[][] = [];
		const sliceHash: Hash<number[]> = {
			hash: (value: number[], _state: Hasher) => {
				hashed.push(value);
				return undefined;
			},
		};
		keptHash(HashCow(sliceHash, owned)).hash(placed, new DefaultHasher());
		expect(hashed).toEqual([row]);
	});

	it("clones a borrow as the same borrow, its Ref among them, and what it owns by to_owned", () => {
		const clone = keptClone(CloneCow(owned));
		const lent = placed.tag === "Borrowed" ? placed[0] : undefined;
		const copied = clone.clone(placed);
		expect(copied.tag === "Borrowed" && copied[0]).toBe(lent);
		const made = clone.clone(ownedRow);
		expect(made).toEqual(ownedRow);
		expect(made[0]).not.toBe(ownedRow[0]);
	});

	it("clones into a place what it owns in place, and a borrow as the same borrow", () => {
		const clone = keptClone(CloneCow(owned));
		const target = held({ tag: "Owned", 0: [0] });
		clone.cloneFrom?.(target, { tag: "Owned", 0: [5, 6] });
		expect(target).toEqual({ tag: "Owned", 0: [5, 6] });
		const lent = placed.tag === "Borrowed" ? placed[0] : undefined;
		clone.cloneFrom?.(target, placed);
		expect(target.tag === "Borrowed" && target[0]).toBe(lent);
		const place = cell<Kept>({ tag: "Borrowed", 0: [1] });
		clone.cloneFrom?.(place, ownedRow);
		expect(place.v).toEqual(ownedRow);
	});
});
