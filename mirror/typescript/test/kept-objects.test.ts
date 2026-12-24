import { describe, expect, it } from "vitest";
import { lentMut } from "../src/borrow/kept-handed.ts";
import { givenCallable, givenDyn, givenMethod } from "../src/borrow/kept-objects.ts";
import type { Dyn } from "../src/lang/dyn.ts";
import { cell, deref, isRef, type Ref } from "../src/lang/ref.ts";

/** A value as generic code holds it, and as the caller does: the caller's is one of its own. */
type Held = { readonly count: number };
type Given = Held & { readonly given: true };

const given = (held: Held): Given => ({ count: held.count, given: true });

type Vtable = {
	make(value: unknown): Held;
	change(value: unknown, place: Ref<Held>): void;
	readonly scale: number;
};

describe("a trait object whose methods give what generic code holds otherwise", () => {
	it("is the same value with a vtable whose methods make what they give", () => {
		const vtable: Vtable = {
			scale: 3,
			make(value: unknown): Held {
				return { count: typeof value === "number" ? value * this.scale : 0 };
			},
			change(_value: unknown, place: Ref<Held>): void {
				place.v = { count: place.v.count + 1 };
			},
		};
		const object: Dyn<Vtable, number> = { data: 2, vtable };
		const made = givenDyn(object, (held) => ({
			...held,
			make: givenMethod(held.make.bind(held), given, () => undefined),
		}));
		expect(made.data).toBe(2);
		expect(made.vtable.make(made.data)).toEqual({ count: 6, given: true });
		expect(object.vtable.make(object.data)).toEqual({ count: 6 });
	});

	it("lends what a method is lent by &mut as it holds it, and makes it back however it returns", () => {
		const lend = (handed: [unknown, Held | Ref<Held>], lending: (() => void)[]) => {
			handed[1] = lentMut<Held>(lending, handed[1], (held) => ({ count: held.count * 10 }), given);
		};
		const seen: number[] = [];
		const change = givenMethod(
			(_value: unknown, lent: Held | Ref<Held>) => {
				seen.push(deref(lent).count);
				if (isRef(lent)) lent.v = { count: lent.v.count + 1 };
			},
			() => undefined,
			lend,
		);
		const place = cell<Held>({ count: 1 });
		change(undefined, place);
		expect(seen).toEqual([10]);
		expect(place.v).toEqual({ count: 11, given: true });
		const failing = givenMethod(
			(_value: unknown, _lent: Held | Ref<Held>): void => {
				throw new Error("panicked");
			},
			() => undefined,
			lend,
		);
		const other = cell<Held>({ count: 4 });
		expect(() => failing(undefined, other)).toThrow("panicked");
		expect(other.v).toEqual({ count: 40, given: true });
	});
});

describe("an object of a trait whose supertrait is a function's", () => {
	it("holds the function made to make what each call gives, where it lies", () => {
		const vtable = { scale: 2 };
		const call = (value: number): Held => ({ count: value * 3 });
		const object: Dyn<typeof vtable, typeof call> = { data: call, vtable };
		const made = givenCallable(
			object,
			(held) => ({ ...held, scale: held.scale + 1 }),
			(held: typeof call) => (value: number) => given(held(value)),
		);
		expect(made.data(2)).toEqual({ count: 6, given: true });
		expect(made.vtable.scale).toBe(3);
		expect(object.data(2)).toEqual({ count: 6 });
	});

	it("hands its methods, generic code's, the function generic code made", () => {
		const call = (value: number): Held => ({ count: value });
		const vtable = {
			record: {
				reads(held: typeof call): Held {
					return held(4);
				},
			},
			produced(held: typeof call): Held {
				return held(3);
			},
		};
		const object: Dyn<typeof vtable, typeof call> = { data: call, vtable };
		const made = givenCallable(object, (held) => held, (held: typeof call) => (value: number) => given(held(value)));
		expect(made.vtable.produced(made.data)).toEqual({ count: 3 });
		expect(made.vtable.record.reads(made.data)).toEqual({ count: 4 });
		expect(made.data(5)).toEqual({ count: 5, given: true });
	});

	it("reads the function a Ref it holds is of", () => {
		const call = (value: number): Held => ({ count: value });
		const object: Dyn<{ readonly scale: number }, typeof call | Ref<typeof call>> = {
			data: cell(call),
			vtable: { scale: 1 },
		};
		const made = givenCallable(object, (held) => held, (held: typeof call) => (value: number) => given(held(value)));
		expect(made.data(5)).toEqual({ count: 5, given: true });
	});
});
