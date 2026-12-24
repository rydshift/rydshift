import { describe, expect, it } from "vitest";
import { givenIterator } from "../src/borrow/kept-iterators.ts";
import { map, peekable } from "../src/iter/adapters.ts";
import { collectVec } from "../src/iter/collect.ts";
import type { Iter } from "../src/iter/iter.ts";
import { of } from "../src/iter/sources.ts";

/** A value as generic code holds it, and as the caller does: the caller's is one of its own. */
type Held = { readonly count: number };
type Given = Held & { readonly given: true };

const given = (held: Held): Given => ({ count: held.count, given: true });

describe("what a call gives back as an iterator, each item made the caller's", () => {
	it("makes the items an array's iterator holds where they lie, which it gives after", () => {
		const items = of<Held>([{ count: 1 }, { count: 2 }, { count: 3 }]);
		expect(items.next()).toEqual({ count: 1 });
		const remade: Iter<Given> = givenIterator(items, given);
		expect(remade).toBe(items);
		expect(collectVec(remade)).toEqual([
			{ count: 2, given: true },
			{ count: 3, given: true },
		]);
	});

	it("makes the item a peekable holds and those of the iterator it adapts", () => {
		const items = peekable(of<Held>([{ count: 4 }, { count: 5 }]));
		expect(items.peek()).toEqual({ count: 4 });
		const remade: Iter<Given> = givenIterator(items, given);
		expect(remade).toBe(items);
		expect(collectVec(remade)).toEqual([
			{ count: 4, given: true },
			{ count: 5, given: true },
		]);
	});

	it("makes each item a closure makes as the iterator gives it", () => {
		let made = 0;
		const items = map(of([6, 7]), (count: number): Held => {
			made += 1;
			return { count };
		});
		const remade: Iter<Given> = givenIterator(items, given);
		expect(remade).toBe(items);
		expect(made).toBe(0);
		expect(remade.next()).toEqual({ count: 6, given: true });
		expect(remade.fold(0, (sum: number, held: Given) => (held.given ? sum + held.count : sum))).toBe(7);
		expect(made).toBe(2);
	});
});
