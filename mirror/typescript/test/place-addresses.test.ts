import { describe, expect, it } from "vitest";
import type { Dyn } from "../src/lang/dyn.ts";
import { viewed } from "../src/lang/dyn-places.ts";
import { ref } from "../src/lang/ref.ts";
import { clone, newRc } from "../src/rc/rc.ts";
import {
	address,
	at,
	counted,
	dynAddress,
	dynPlaced,
	eq,
	fixed,
	objectPlace,
	placeAddress,
	placed,
	placedGeneric,
	storage,
} from "../src/ptr/ptr.ts";

describe("place addresses", () => {
	it("gives each variable's storage an address of its own, spanning its size", () => {
		const first = storage(16n);
		const second = storage(16n);
		expect(address(placed(fixed(1), first))).toBe(address(placed(fixed(2), first)));
		const apart = address(placed(fixed(2), second)) - address(placed(fixed(1), first));
		const distance = apart < 0n ? -apart : apart;
		expect(distance >= 16n).toBe(true);
	});

	it("puts a part at its offset in the variable's storage", () => {
		const whole = storage(8n);
		const part = at(whole, 4n);
		expect(part).toBeDefined();
		if (part === undefined) return;
		expect(address(placed(fixed(0), part)) - address(placed(fixed(0), whole))).toBe(4n);
		expect(at(undefined, 4n)).toBeUndefined();
	});

	it("leaves a reference as it is where nothing says where it lies", () => {
		const reference = fixed(3);
		expect(placed(reference, undefined)).toBe(reference);
	});

	it("lays a variable that holds an object in the object, at the object's own address", () => {
		const held = { across: 4, down: 5 };
		const whole = objectPlace(held, 32n);
		expect(address(placed(fixed(0), whole))).toBe(address(held));
		expect(address(placed(fixed(0), at(whole, 2n))) - address(held)).toBe(2n);
		expect(objectPlace(held, 32n).address).toBe(whole.address);
		const other = objectPlace({ across: 4, down: 5 }, 32n);
		const apart = other.address - whole.address;
		expect((apart < 0n ? -apart : apart) >= 32n).toBe(true);
	});

	it("compares pointers made of the same place as the same pointer", () => {
		let value = 1;
		const place = storage(4n);
		const written = placed(ref(() => value, (given: number) => { value = given; }), place);
		const read = placed(fixed(value), place);
		expect(eq(written, read)).toBe(true);
		written.v = 5;
		expect(value).toBe(5);
		expect(placeAddress(written)).toBe(place);
		expect(placeAddress(fixed(1))).toBeUndefined();
	});

	it("places a generic pointer held by value and leaves an object in itself", () => {
		const place = storage(4n);
		const object = { field: 1 };
		expect(placedGeneric(object, place)).toBe(object);
		const number = placedGeneric<number>(3, place);
		expect(address(number)).toBe(address(placed(fixed(3), place)));
	});

	it("gives a trait object made of a place that place's address, through an upcast too", () => {
		const place = storage(4n);
		const object: Dyn<{ readonly name: string }> = dynPlaced({ data: 7, vtable: { name: "Show" } }, place);
		expect(dynAddress(object)).toBe(address(placed(fixed(7), place)));
		const upcast = viewed(object, { name: "Base" });
		expect(dynAddress(upcast)).toBe(dynAddress(object));
	});

	it("puts the value of a counted pointer in its allocation", () => {
		const shared = newRc(1);
		const given = address(placed(fixed(1), counted(shared)));
		expect(given).toBe(address(shared.allocation));
		expect(given).toBe(address(placed(fixed(1), counted(clone(shared)))));
	});
});
