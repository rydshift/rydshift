import { crossed, REMAKE, type Remade, remade } from "../lang/closure.ts";
import { type Option, some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";

/**
 * What a call gives back that holds values generic code holds otherwise than its caller, a `Cow`
 * an impl for every `Cow` keeps the place of what it borrows in, each made the caller's by `made`:
 * an option and a result anew, as they are values, and a vector, an array, a tuple, a struct and an
 * enum in place, so each stays the object generic code made, with its buffer and where it lies.
 */

export function givenSome<T, U>(option: Option<T>, made: (payload: T) => U): Option<U> {
	return option === null ? null : some(made(unwrapSome<T>(option)));
}

export function givenResult<T, E, U, F>(
	result: Result<T, E>,
	madeOk: (value: T) => U,
	madeErr: (error: E) => F,
): Result<U, F> {
	return result.ok ? { ok: true, value: madeOk(result.value) } : { ok: false, error: madeErr(result.error) };
}

export function givenElements<T, U>(values: T[], made: (value: T) => U): U[] {
	return Object.assign(values, values.map((value) => made(value)));
}

/** A function, a closure or a pointer: what it gives, made the caller's as each call gives it. */
export function givenFunction<A extends unknown[], R, S>(
	called: (...handed: A) => R,
	made: (result: R) => S,
): (...handed: A) => S;
export function givenFunction<A extends unknown[], R, S extends R>(
	called: (...handed: A) => R,
	made: (result: R) => S,
): (...handed: A) => S {
	return (...handed: A) => made(called(...handed));
}

/** A closure that holds values a clone copies, as `givenFunction`: its drop drops `called`'s, and its clone is a clone of `called` made the same. */
export function givenRemade<A extends unknown[], R, S>(
	called: Remade<(...handed: A) => R>,
	made: (result: R) => S,
): Remade<(...handed: A) => S>;
export function givenRemade<A extends unknown[], R, S extends R>(
	called: Remade<(...handed: A) => R>,
	made: (result: R) => S,
): Remade<(...handed: A) => S> {
	const wrapper = crossed(called, (call: (...handed: A) => R) => givenFunction(call, made));
	return remade(wrapper, () => givenRemade(called[REMAKE](), made));
}

/** `value`, an object of the program's or a tuple, with `parts` written over its own. */
export function givenParts<V extends object, P extends object>(value: V, parts: P): V & P {
	return Object.assign(value, parts);
}
