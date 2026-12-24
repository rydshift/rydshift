import type { Dyn } from "../lang/dyn.ts";
import { isRef, type Ref } from "../lang/ref.ts";
import { type Lending, returned } from "./kept-handed.ts";

/**
 * A trait object of a trait of the crate's whose methods give, or are lent by `&mut`, values
 * generic code holds otherwise than its caller, a `Cow` an impl for every `Cow` keeps the place of
 * what it borrows in: the same value with a vtable `wrap` makes of its own, each such method
 * wrapped by `givenMethod`, so the value and where it lies stay the object's.
 */
export function givenDyn<V extends object, W extends object, D>(object: Dyn<V, D>, wrap: (vtable: V) => W): Dyn<W, D>;
export function givenDyn<V extends object, W extends V, D>(object: Dyn<V, D>, wrap: (vtable: V) => W): Dyn<W, D> {
	return { ...object, vtable: wrap(object.vtable) };
}

/** What makes an argument as a method holds it, a method so one of a narrower argument is one. */
interface Lend {
	lend(part: unknown, lending: Lending): unknown;
}

/** What makes each argument a method is lent by `&mut`, by its position. */
type Lends = { readonly [position: number]: Lend["lend"] };

/**
 * A method of a vtable: what it gives made by `made`, and each argument it is lent by `&mut` made
 * by `lends` as the method holds it, and made back as it returns, however it returns.
 */
export function givenMethod<A extends unknown[], R, S>(
	method: (...handed: A) => R,
	made: (given: R) => S,
	lends: Lends,
): (...handed: A) => S {
	return (...handed: A) => {
		const lending: Lending = [];
		const lent: unknown[] = handed;
		try {
			for (const [position, lend] of Object.entries(lends)) {
				lent[Number(position)] = lend(lent[Number(position)], lending);
			}
			return made(method(...handed));
		} finally {
			returned(lending);
		}
	};
}

/**
 * An object of a trait of the crate's whose supertrait is a function's, which holds the function:
 * the same object, where it lies, holding the function `made` makes of the one it holds or of the
 * one in the place a `Ref` it holds is of, its vtable made as `givenDyn` makes it. Its methods,
 * generic code's, are still handed the function generic code made.
 */
export function givenCallable<V extends object, W extends object, F, G>(
	object: Dyn<V, F | Ref<F>>,
	wrap: (vtable: V) => W,
	made: (held: F) => G,
): Dyn<W, G>;
export function givenCallable<V extends object, W extends V, F, G>(
	object: Dyn<V, F | Ref<F>>,
	wrap: (vtable: V) => W,
	made: (held: F) => G,
): Dyn<W, G> {
	const data = object.data;
	const called = made(isRef(data) ? data.v : data);
	return { ...object, data: called, vtable: handedHeld(wrap(object.vtable), called, data) };
}

/** `vtable`, each method of which, and of each record it holds, is handed `held` where it is handed `called`. */
function handedHeld<V extends object>(vtable: V, called: unknown, held: unknown): V {
	const view: V = Object.create(Object.getPrototypeOf(vtable));
	for (const key of Reflect.ownKeys(vtable)) {
		const member: unknown = Reflect.get(vtable, key);
		let value = member;
		if (typeof member === "function") {
			value = (first: unknown, ...rest: unknown[]): unknown => Reflect.apply(member, vtable, [first === called ? held : first, ...rest]);
		} else if (typeof member === "object" && member !== null && !Array.isArray(member)) {
			value = handedHeld(member, called, held);
		}
		Object.defineProperty(view, key, { value, enumerable: true, configurable: true, writable: true });
	}
	return view;
}
