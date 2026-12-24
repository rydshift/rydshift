import { describe, expect, it } from "vitest";
import { address as objectAddress } from "../src/lang/address.ts";
import type { Ref } from "../src/lang/ref.ts";
import { lentCopies, lentCopy, lentGenericCopy } from "../src/ptr/copies.ts";
import { address, at, fixed, placed, placeOf, storage } from "../src/ptr/ptr.ts";

describe("lent copies", () => {
	it("refers to the copy where it lies, in storage of its own", () => {
		const copy = lentCopy(3, 4n);
		expect(copy.v).toBe(3);
		const lying = placeOf(copy).address;
		expect(lying).not.toBe(0n);
		// Every pointer made of the one reference has the one address.
		expect(address(copy)).toBe(lying);
		expect(placeOf(copy).address).toBe(lying);
	});

	it("lies apart from every other place, each copy at an address of its own", () => {
		const first = lentCopy(1, 32n);
		const second = lentCopy(1, 32n);
		const other = placed(fixed(1), storage(4n));
		expect(address(first)).not.toBe(address(second));
		expect(address(first)).not.toBe(address(other));
		// No other place lies within the bytes the copy spans.
		expect(address(second) - address(first) >= 32n).toBe(true);
		expect(at(placeOf(first), 24n).address).toBe(address(first) + 24n);
	});

	it("holds a reference it is handed as the value referred to", () => {
		const item: Ref<number> = placed(fixed(5), storage(4n));
		const copy = lentCopy<Ref<number>>(item, 8n);
		expect(copy.v).toBe(item);
		expect(address(copy)).not.toBe(address(item));
	});

	it("is not written through, as Rust's shared reference is not", () => {
		const copy = lentCopy(2, 4n);
		expect(() => { copy.v = 3; }).toThrow();
	});
});

describe("lent copies of a type parameter's items", () => {
	it("places a value in storage of its own and an object where it lies", () => {
		const value = lentGenericCopy(6, 8n);
		expect(value.v).toBe(6);
		expect(address(value)).not.toBe(0n);
		const object = { x: 1 };
		const lent = lentGenericCopy(object, 8n);
		expect(lent.v).toBe(object);
		expect(address(lent)).toBe(objectAddress(object));
	});

	it("holds a reference it is handed as the value referred to", () => {
		const item: Ref<number> = placed(fixed(5), storage(4n));
		const copy = lentGenericCopy<Ref<number>>(item, 8n);
		expect(copy.v).toBe(item);
		expect(address(copy)).not.toBe(address(item));
	});
});

describe("functions lent copies", () => {
	it("makes the item at each copied position a reference to a copy and hands the rest", () => {
		const seen: unknown[] = [];
		const called = (first: Ref<number>, other: string, last: Ref<number>): boolean => {
			seen.push(first.v, other, last.v, address(first) === address(last));
			return true;
		};
		const made = lentCopies(called, [[0, 4n, false], [2, 4n, true]]);
		expect(made(1, "x", 2)).toBe(true);
		expect(seen).toEqual([1, "x", 2, false]);
	});

	it("is one function for each function and copies", () => {
		const called = (value: Ref<number>) => value.v;
		expect(lentCopies(called, [[0, 4n, false]])).toBe(lentCopies(called, [[0, 4n, false]]));
		expect(lentCopies(called, [[0, 4n, false]])).not.toBe(lentCopies(called, [[0, 8n, false]]));
	});
});
