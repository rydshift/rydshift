import { describe, expect, it } from "vitest";
import type { Cow } from "../src/borrow/cow.ts";
import { givenMut, givenPointer, givenSlice, givenUninit, placedRowIn, plainGivenIn } from "../src/borrow/kept-places.ts";
import { cell, isRef, type Ref } from "../src/lang/ref.ts";
import type { Slice } from "../src/vec/indexing.ts";
import { SliceMut } from "../src/vec/slice-mut.ts";

/** A value as generic code holds it, and as the caller does: the caller's is one of its own. */
type Held = { readonly count: number };
type Given = Held & { readonly given: true };

const given = (held: Held): Given => ({ count: held.count, given: true });

describe("a Cow generic code gives, made the caller's in itself", () => {
	it("takes the value out of the Ref it lends, and keeps the object", () => {
		const lent: Cow<number | Ref<number>, number> = { tag: "Borrowed", 0: cell(6) };
		const made = plainGivenIn(lent);
		expect(made).toBe(lent);
		expect(made).toEqual({ tag: "Borrowed", 0: 6 });
		expect(plainGivenIn(made)).toBe(lent);
		const owned: Cow<number | Ref<number>, number> = { tag: "Owned", 0: 7 };
		expect(plainGivenIn(owned)).toBe(owned);
	});
});

describe("a Cow the caller hands inside another value, placed in itself", () => {
	it("borrows the Ref of where its slice lies until plainGivenIn gives the slice back", () => {
		const row = [1, 2, 3];
		const handed: Cow<number[], number[]> = { tag: "Borrowed", 0: row };
		const placed = placedRowIn<number, number[]>(handed, 4n, 4n);
		expect(placed).toBe(handed);
		const lent: unknown = handed[0];
		expect(isRef(lent) && lent.v).toBe(row);
		expect(plainGivenIn(handed)).toEqual({ tag: "Borrowed", 0: row });
		expect(handed[0]).toBe(row);
		const owned: Cow<number[], number[]> = { tag: "Owned", 0: [4] };
		expect(placedRowIn(owned, 4n, 4n)).toEqual({ tag: "Owned", 0: [4] });
	});

	it("places each Cow a slice of them holds in its slot, which givenSlice gives back after", () => {
		const first = [5];
		const second = [6, 7];
		const slice: Cow<Slice<number>, number[]>[] = [
			{ tag: "Borrowed", 0: first },
			{ tag: "Owned", 0: second },
		];
		givenSlice(slice, (each) => placedRowIn<number, number[]>(each, 4n, 4n));
		const lent: unknown = slice[0]?.[0];
		expect(isRef(lent) && lent.v).toBe(first);
		givenSlice(slice, (each) => plainGivenIn(each));
		expect(slice).toEqual([
			{ tag: "Borrowed", 0: first },
			{ tag: "Owned", 0: second },
		]);
	});
});

describe("what a call gives back in a place the caller reaches, made the caller's where it lies", () => {
	it("writes through the Ref a &mut is, and makes an object a &mut is", () => {
		const place: Held | Ref<Held> = cell<Held>({ count: 1 });
		const remade = givenMut<Held, Given>(place, given);
		expect(remade).toBe(place);
		expect(isRef(remade) && remade.v).toEqual({ count: 1, given: true });
		const object: Held | Ref<Held> = { count: 2 };
		expect(givenMut<Held, Given>(object, given)).toEqual({ count: 2, given: true });
	});

	it("makes each element of a slice in its slot, an array whole or the part a SliceMut lends", () => {
		const array: Held[] = [{ count: 1 }, { count: 2 }];
		const remade = givenSlice(array, given);
		expect(remade).toBe(array);
		expect(array).toEqual([{ count: 1, given: true }, { count: 2, given: true }]);
		const whole: Held[] = [{ count: 1 }, { count: 2 }, { count: 3 }];
		const part = new SliceMut(whole, 1, 2);
		expect(givenSlice(part, given)).toBe(part);
		expect(whole).toEqual([{ count: 1 }, { count: 2, given: true }, { count: 3 }]);
	});

	it("makes the place a raw pointer points to, and leaves a null one null", () => {
		const place: Ref<Held> = cell<Held>({ count: 4 });
		const pointer: Ref<Held> | null = place;
		const made = givenPointer<Ref<Held>, Ref<Held>>(pointer, (held) => {
			held.v = given(held.v);
			return held;
		});
		expect(made).toBe(place);
		expect(place.v).toEqual({ count: 4, given: true });
		const none: Ref<Held> | null = null;
		expect(givenPointer<Ref<Held>, Ref<Held>>(none, (held) => held)).toBe(null);
	});

	it("makes what a MaybeUninit holds, and leaves one that holds nothing so", () => {
		const written: Held | undefined = { count: 5 };
		expect(givenUninit<Held | undefined, Given | undefined>(written, (held) => (held === undefined ? held : given(held)))).toEqual({
			count: 5,
			given: true,
		});
		const unwritten: Held | undefined = undefined;
		expect(givenUninit<Held | undefined, Held | undefined>(unwritten, (held) => held)).toBe(undefined);
	});
});
