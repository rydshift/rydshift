import { describe, expect, it } from "vitest";
import type { Poll } from "../src/future/future.ts";
import { Context, Waker } from "../src/future/waker.ts";
import { future, type FutureRecord, pinnedFuture } from "../src/future/places.ts";
import { borrowed, heldBy } from "../src/lang/closure.ts";
import { asRef, cell, type Ref } from "../src/lang/ref.ts";

type Light = "Red" | "Green";

/** The record of a future that is the name of its own state, as a program's enum is. */
const light: FutureRecord<Light | Ref<Light>, number> = {
	poll(polled): Poll<number> {
		const place = asRef(polled);
		if (place.v === "Green") return { tag: "Ready", 0: 4 };
		place.v = "Green";
		return { tag: "Pending" };
	},
};

function red(): Light {
	return "Red";
}

describe("a future reached through what borrows it", () => {
	const context = new Context(new Waker());

	it("polls the place a borrow of a borrow leads to", () => {
		const place = cell(red());
		const record = future(light);
		expect(record.poll(cell<Light | Ref<Light>>(place), context)).toEqual({ tag: "Pending" });
		expect(place.v).toBe("Green");
		expect(record.poll(place, context)).toEqual({ tag: "Ready", 0: 4 });
	});

	it("reaches what a pinned pointer holds by its DerefMut, once a poll", () => {
		const pointer = { held: cell(red()), reached: 0 };
		const record = pinnedFuture(light, {
			derefMut(value: typeof pointer): Light | Ref<Light> {
				value.reached += 1;
				return value.held;
			},
		});
		expect(record.poll(pointer, context)).toEqual({ tag: "Pending" });
		expect(record.poll(pointer, context)).toEqual({ tag: "Ready", 0: 4 });
		expect(pointer.reached).toBe(2);
	});
});

describe("a function reached through a borrow", () => {
	const double = (value: number): number => value * 2;
	const triple = (value: number): number => value * 3;

	it("calls what the place holds when it is called, and gives the borrow back", () => {
		const place = cell(double);
		const call = borrowed(place);
		expect(call(2)).toBe(4);
		place.v = triple;
		expect(call(2)).toBe(6);
		expect(heldBy(call)).toBe(place);
	});

	it("calls through a borrow of a borrow", () => {
		const call = borrowed<unknown>(cell(cell(double)));
		expect(call).toBeTypeOf("function");
		if (typeof call === "function") expect(Reflect.apply(call, undefined, [5])).toBe(10);
	});

	it("refuses a borrow of anything else", () => {
		const place: Ref<unknown> = cell(3);
		const call = borrowed(place);
		expect(call).toBeTypeOf("function");
		if (typeof call === "function") expect(() => call()).toThrow("reaches no function");
	});
});
