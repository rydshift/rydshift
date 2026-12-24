// What the standard library lends a callable of a copy of an item it holds: a reference to the
// copy, which lies in a slot of the adapter's, apart from every place of the program's.
import { standingFor } from "../lang/closure.ts";
import { isRef, PlacedRef, type Ref } from "../lang/ref.ts";
import { fixed, objectPlace, storage } from "./ptr.ts";

/**
 * The reference to the copy `handed` of an item, which lies in storage of `size` bytes of its own.
 * What is handed is the item itself, whatever it holds, so a `Ref` handed is the value referred to.
 */
export function lentCopy<T>(handed: T | Ref<T>, size: bigint): Ref<T>;
export function lentCopy(handed: unknown, size: bigint): Ref<unknown> {
	return new PlacedRef(fixed(handed), storage(size));
}

/**
 * The same of an item of a type parameter's, which may be an object: that lies in itself, as
 * every reference to it does, and spans `size` bytes there.
 */
export function lentGenericCopy<T>(handed: T | Ref<T>, size: bigint): Ref<T>;
export function lentGenericCopy(handed: unknown, size: bigint): Ref<unknown> {
	if (!isRef(handed) && ((typeof handed === "object" && handed !== null) || typeof handed === "function")) {
		return new PlacedRef(fixed(handed), objectPlace(handed, size));
	}
	return new PlacedRef(fixed(handed), storage(size));
}

/** Where a function takes a copy: its position, the size of the copy, and whether it is generic. */
export type LentCopy = readonly [position: number, size: bigint, generic: boolean];

/** What each function of the crate is called as, by the copies it is lent. */
const copyingFunctions = new WeakMap<object, Map<string, (...handed: unknown[]) => unknown>>();

/**
 * `called`, a function of the crate the standard library calls with the item it holds where the
 * function takes a reference to it, at each position of `copies`: each item is made the reference
 * to a copy of it, which lies in storage of its own. One function for each, as a function's value
 * is one.
 */
export function lentCopies<Given>(
	called: (...handed: never[]) => Given,
	copies: readonly LentCopy[],
): (...handed: unknown[]) => Given;
export function lentCopies(
	called: (...handed: never[]) => unknown,
	copies: readonly LentCopy[],
): (...handed: unknown[]) => unknown {
	const known = copyingFunctions.get(called) ?? new Map<string, (...handed: unknown[]) => unknown>();
	copyingFunctions.set(called, known);
	const key = copies.map(([position, size, generic]) => `${position}:${size}:${generic}`).join(",");
	const found = known.get(key);
	if (found !== undefined) return found;
	const made = (...handed: unknown[]): unknown => {
		const given = handed.map((value, position) => {
			const copy = copies.find(([at]) => at === position);
			if (copy === undefined) return value;
			const [, size, generic] = copy;
			return generic ? lentGenericCopy(value, size) : lentCopy(value, size);
		});
		return Reflect.apply(called, undefined, given);
	};
	known.set(key, made);
	return standingFor(made, called);
}
