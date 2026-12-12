import { describe, expect, it } from "vitest";
import { adapted, mapRemaining } from "../src/lang/closure.ts";
import { derefPlace, mappedRef, ref } from "../src/lang/ref.ts";
import type { IteratorRecord } from "../src/iter/iter.ts";
import { fromRecord, of } from "../src/iter/sources.ts";
import { turnedRecord } from "../src/iter/turned.ts";

type Counter = { count: number };

describe("mutable references generic code makes", () => {
	it("opens a reference to a place, and leaves an object and what only looks like one", () => {
		const counter: Counter = { count: 1 };
		expect(derefPlace<unknown>(ref(() => counter, () => undefined))).toBe(counter);
		expect(derefPlace(counter)).toBe(counter);
		const holder = { v: counter };
		expect(derefPlace(holder)).toBe(holder);
	});

	it("reads through a mapped reference and writes the place it maps", () => {
		let held: number | string = 1;
		const place = mappedRef<number | string, number>(ref(() => held, (value) => { held = value; }), Number);
		held = "7";
		expect(place.v).toBe(7);
		place.v = 9;
		expect(held).toBe(9);
	});

	it("makes one function of a function, whoever asks", () => {
		const call = (value: number): number => value;
		const wrap = (inner: (value: number) => number) => (value: number): number => inner(value) + 1;
		const made = adapted(call, wrap);
		expect(made(1)).toBe(2);
		expect(adapted(call, wrap)).toBe(made);
		expect(adapted((value: number): number => value, wrap)).not.toBe(made);
	});

	it("turns what a mutable iterator has left, in place", () => {
		const places = [1, 2, 3].map((value) => ({ value }));
		const iterator = of(places);
		iterator.next();
		expect(mapRemaining(iterator, (entry) => ({ value: entry.value * 10 }))).toBe(iterator);
		expect([...iterator]).toEqual([{ value: 20 }, { value: 30 }]);
	});
});

describe("a record whose items are turned", () => {
	const record: IteratorRecord<{ at: number }, number> = {
		next: (iterator) => iterator.at < 3 ? ++iterator.at : null,
		nth: (iterator, index) => { iterator.at += index; return record.next(iterator); },
		fold: (iterator, initial, folder) => {
			let held = initial;
			for (let item = record.next(iterator); item !== null; item = record.next(iterator)) held = folder(held, item);
			return held;
		},
		tryFind: (iterator, predicate) => {
			for (let item = record.next(iterator); item !== null; item = record.next(iterator)) {
				const found = predicate(item);
				if (found.tag === "Break") return found;
				if (found[0]) return { tag: "Continue", "0": item };
			}
			return { tag: "Continue", "0": null };
		},
	};
	const turned = turnedRecord(record, (item: number) => item * 10);

	it("gives each item turned, and the end as it is", () => {
		const iterator = { at: 0 };
		expect([turned.next(iterator), turned.nth?.(iterator, 1), turned.next(iterator)]).toEqual([10, 30, null]);
		expect([...fromRecord({ at: 1 }, turned)]).toEqual([20, 30]);
	});

	it("hands a folder each item turned and what it gathers as it is", () => {
		expect(turned.fold?.({ at: 0 }, 1, (sum, item) => sum + item)).toBe(61);
	});

	it("goes on with a found item turned", () => {
		expect(turned.tryFind?.({ at: 0 }, (item) => ({ tag: "Continue", "0": item === 20 }))).toEqual({ tag: "Continue", "0": 20 });
		expect(turned.tryFind?.({ at: 3 }, () => ({ tag: "Continue", "0": true }))).toEqual({ tag: "Continue", "0": null });
	});

	it("leaves a member the record has none of absent", () => {
		expect(turned.nextBack).toBeUndefined();
	});
});
