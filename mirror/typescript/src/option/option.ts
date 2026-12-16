import { Hasher, writeIsize as writeIsizeHasher } from "../hash/hash.ts";
import { FORMATTED, LITERAL, panic, withCleanup } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { calledOnce } from "../lang/called-once.ts";
import { type Ref, ref } from "../lang/ref.ts";
import type {
	Clone,
	Debug,
	Default,
	Hash,
	Ord,
	PartialEq,
	PartialOrd,
} from "../lang/traits.ts";
import type { Ordering } from "../cmp/cmp.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	OPTION_CLONED_VALUE,
	OPTION_CLONE_FROM_VALUE,
	OPTION_CLONE_VALUE,
	OPTION_EQ_VALUE,
	OPTION_PARTIAL_CMP_VALUE,
} from "../lang/std-locations.ts";
import { type ArrayIter, Iter } from "../iter/iter.ts";
import { cloneFromThrough, heldPlace, placed, replacedByClone } from "../mem/clone-from.ts";
import { empty, of, once } from "../iter/sources.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { debugTuple as debugTupleFormatter, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";

export type Option<T> =
	| (T extends null | undefined | Some<unknown> ? Some<T> : T)
	| null;

export type Payload<O> = O extends Some<infer T> ? T : Exclude<O, null>;
/** `T` as a payload read out of an option. A bare `null` argument infers `T` as `null`, and has no payload. */
export type Present<T> = [T] extends [null] ? never : T;

const SOME_BRAND: unique symbol = Symbol("rydshift.some");

export class Some<T> {
	readonly [SOME_BRAND] = true;
	readonly value: T;
	constructor(value: T) {
		this.value = value;
	}
}

export function some<T>(value: T): Option<T>;
export function some(value: unknown): unknown {
	return value === null || value === undefined || value instanceof Some
		? new Some(value)
		: value;
}

export function unwrapSome<O extends Option<unknown>>(
	present: null extends O ? never : O,
): Exclude<Payload<O>, null>;
export function unwrapSome(present: null): never;
export function unwrapSome<T>(present: Option<T>): T;
export function unwrapSome<O extends Option<unknown>>(present: O): Payload<O>;
export function unwrapSome(present: unknown): unknown {
	if (present === null) {
		return panic("called `Option::unwrap()` on a `None` value", LITERAL);
	}
	return present instanceof Some ? present.value : present;
}

/** A copy of `option` whose payload is duplicated by `copy`. */
export function copySome<T>(option: Option<T>, copy: (payload: T) => T): Option<T> {
	return option === null ? null : some(copy(unwrapSome<T>(option)));
}

function present(value: unknown): boolean {
	return value !== null;
}

function payload<T>(value: Option<T>): Present<T>;
function payload(value: unknown): unknown {
	return unwrapSome(value);
}

export function isSome<O extends Option<unknown>>(value: O): boolean {
		return present(value);
	}

export function isNone<O extends Option<unknown>>(value: O): boolean {
		return !present(value);
	}

export function isSomeAnd<T>(value: Option<T>, predicate: (inner: T) => boolean): boolean {
		if (present(value)) return calledOnce(predicate, unwrapSome<T>(value));
		dropClosure(predicate);
		return false;
	}

export function isNoneOr<T>(value: Option<T>, predicate: (inner: T) => boolean): boolean {
		if (present(value)) return calledOnce(predicate, unwrapSome<T>(value));
		dropClosure(predicate);
		return true;
	}

export function asRef<O extends Option<unknown>>(value: O): O {
		return value;
	}

export function asDeref<O extends Option<unknown>>(value: O): O {
		return value;
	}

export function map<T, U>(value: Option<T>, operation: (inner: T) => U): Option<U> {
		if (present(value)) return some(calledOnce(operation, unwrapSome<T>(value)));
		dropClosure(operation);
		return null;
	}

export function mapOr<T, U>(value: Option<T>, fallback: U, operation: (inner: T) => U): U {
		if (present(value)) return calledOnce(operation, unwrapSome<T>(value));
		dropClosure(operation);
		return fallback;
	}

export function mapOrElse<T, U>(
		value: Option<T>,
		fallback: () => U,
		operation: (inner: T) => U,
	): U {
		// The closure not called is dropped as the method returns, or as a panic in the other leaves it.
		return withCleanup(
			() => (present(value) ? calledOnce(operation, unwrapSome<T>(value)) : calledOnce(fallback)),
			() => dropClosure(present(value) ? fallback : operation),
		);
	}

export function inspect<T>(value: Option<T>, operation: (inner: T) => void): Option<T> {
		if (present(value)) calledOnce(operation, unwrapSome<T>(value));
		else dropClosure(operation);
		return value;
	}

export function andThen<T, U>(
		value: Option<T>,
		operation: (inner: T) => Option<U>,
	): Option<U> {
		if (present(value)) return calledOnce(operation, unwrapSome<T>(value));
		dropClosure(operation);
		return null;
	}

export function orElse<O extends Option<unknown>>(value: O, operation: () => O): O {
		if (!present(value)) return calledOnce(operation);
		dropClosure(operation);
		return value;
	}

export function filter<T>(value: Option<T>, predicate: (inner: T) => boolean): Option<T> {
		if (present(value)) return calledOnce(predicate, unwrapSome<T>(value)) ? value : null;
		dropClosure(predicate);
		return null;
	}

export function unwrap<T>(value: Option<T>, at?: Location): Present<T> {
		return present(value) ? payload(value) : panic("called `Option::unwrap()` on a `None` value", LITERAL, "report", at);
	}

/** The payload, on the author's word that there is one: `None` is not checked for. */
export function unwrapUnchecked<T>(value: Option<T>, _at?: Location): Present<T>;
export function unwrapUnchecked(value: unknown, _at?: Location): unknown {
	return value instanceof Some ? value.value : value;
}

/** `expect` on the author's word that there is a payload: the message is never shown. */
export function expectUnchecked<T>(value: Option<T>, _message: string): Present<T> {
	return unwrapUnchecked(value);
}

export function expect<T>(value: Option<T>, message: string, at?: Location): Present<T> {
		return present(value) ? payload(value) : panic(message, FORMATTED, "report", at);
	}

export function unwrapOr<T, F>(value: Option<T>, fallback: F): Present<T> | F {
		return present(value) ? payload(value) : fallback;
	}

export function unwrapOrElse<T, F>(value: Option<T>, operation: () => F, _at?: Location): Present<T> | F {
		if (!present(value)) return calledOnce(operation);
		dropClosure(operation);
		return payload(value);
	}

export function unwrapOrDefault<T, F>(
		value: Option<T>,
		defaultRecord: Default<F>,
	): Present<T> | F {
		return present(value) ? payload(value) : defaultRecord.default();
	}

export function okOr<T, E>(
		value: Option<T>,
		error: E,
	): { ok: true; value: Present<T> } | { ok: false; error: E } {
		return present(value)
			? { ok: true, value: payload(value) }
			: { ok: false, error };
	}

export function okOrElse<T, E>(
		value: Option<T>,
		operation: () => E,
	): { ok: true; value: Present<T> } | { ok: false; error: E } {
		if (!present(value)) return { ok: false, error: calledOnce(operation) };
		dropClosure(operation);
		return { ok: true, value: payload(value) };
	}

export function zip<L, R>(
		left: Option<L>,
		right: Option<R>,
	): Option<[Present<L>, Present<R>]> {
		return present(left) && present(right)
			? some<[Present<L>, Present<R>]>([payload(left), payload(right)])
			: null;
	}

export function xor<L extends Option<unknown>, R extends Option<unknown>>(
		left: L,
		right: R,
	): L | R | null {
		return present(left) === present(right)
			? null
			: present(left)
				? left
				: right;
	}

export function or<L extends Option<unknown>, R extends Option<unknown>>(
		left: L,
		right: R,
	): L | R {
		return present(left) ? left : right;
	}

export function and<L extends Option<unknown>, R extends Option<unknown>>(
		left: L,
		right: R,
	): R | null {
		return present(left) ? right : null;
	}

export function flatten<I>(value: Option<I>): I | null {
		return present(value) ? unwrapSome<I>(value) : null;
	}

export function copied<O extends Option<unknown>>(value: O): O {
		return value;
	}

export function cloned<T>(value: Option<T>, record: Clone<T>): Option<T> {
		return present(value) ? some(record.clone(unwrapSome<T>(value), stdAt(OPTION_CLONED_VALUE))) : null;
	}

export function unzip<T, U>(
		value: Option<[T, U]>,
		leftNullish: boolean,
		rightNullish: boolean,
	): [Option<T>, Option<U>] {
		if (!present(value)) return [null, null];
		const pair = unwrapSome(value);
		return [some(pair[0]), some(pair[1])];
	}

export function transpose<T, E>(
		value: Option<
			| { readonly ok: true; readonly value: T }
			| {
					readonly ok: false;
					readonly error: E;
			  }
		>,
	):
		| { readonly ok: true; readonly value: Option<T> }
		| {
				readonly ok: false;
				readonly error: E;
		  } {
		if (!present(value)) return { ok: true, value: null };
		const result = unwrapSome(value);
		return result.ok ? { ok: true, value: some(result.value) } : result;
	}

export function iter<T>(value: Option<T>): ArrayIter<Present<T>> {
		return present(value) ? once(payload(value)) : empty();
	}

export function PartialEq<T>(inner: PartialEq<T>): PartialEq<Option<T>> {
		return {
			eq: (left, right) =>
				!present(left)
					? !present(right)
					: present(right) && inner.eq(unwrapSome(left), unwrapSome(right), stdAt(OPTION_EQ_VALUE)),
		};
	}

export function Ord<T>(inner: Ord<T>): Ord<Option<T>> {
		return {
			cmp: (left, right) =>
				!present(left)
					? !present(right)
						? "Equal"
						: "Less"
					: !present(right)
						? "Greater"
						: inner.cmp(unwrapSome(left), unwrapSome(right)),
		};
	}

export function PartialOrd<T>(inner: PartialOrd<T>): PartialOrd<Option<T>> {
		return {
			partialCmp: (left, right) =>
				!present(left)
					? !present(right)
						? "Equal"
						: "Less"
					: !present(right)
						? "Greater"
						: inner.partialCmp(unwrapSome(left), unwrapSome(right), stdAt(OPTION_PARTIAL_CMP_VALUE)),
		};
	}

export function Debug<T>(inner: Debug<T>): Debug<Option<T>> {
		return {
			fmt: (value, formatter) => {
				if (!present(value)) writeStrFormatter(formatter, "None");
				else {
					finishDebugTuple(fieldDebugTuple(debugTupleFormatter(formatter, "Some"), unwrapSome(value), inner));
				}
			},
		};
	}

/**
 * Its `clone_from` Rust's: the payload cloned from the source's where both hold one, otherwise the
 * clone written over the place and the payload it held dropped by `dropPayload`.
 */
export function Clone<T>(inner: Clone<T>, dropPayload?: (value: T) => void): Clone<Option<T>> {
		const record: Clone<Option<T>> = {
			clone: (value) =>
				present(value) ? some(inner.clone(unwrapSome(value), stdAt(OPTION_CLONE_VALUE))) : null,
			cloneFrom: (target, source) => {
				if (present(placed(target)) && present(source)) {
					return cloneFromThrough(
						inner,
						heldPlace(target, (held: Option<T>) => unwrapSome<T>(held), (payload: T) => some(payload)),
						unwrapSome<T>(source),
						stdAt(OPTION_CLONE_FROM_VALUE),
						dropPayload,
					);
				}
				return replacedByClone(record, target, source, (replaced: Option<T>) => {
					if (present(replaced)) dropPayload?.(unwrapSome<T>(replaced));
				});
			},
		};
		return record;
	}

export function Hash<T>(inner: Hash<T>): Hash<Option<T>> {
		return {
			hash: (value, state: Hasher) => {
				writeIsizeHasher(state, present(value) ? 1 : 0);
				if (present(value)) inner.hash(unwrapSome(value), state);
				return undefined;
			},
		};
	}

export function Default<T>(): Default<Option<T>> {
		return { default: () => null };
	}

export function optionCmp<T>(
	left: Option<T>,
	right: Option<T>,
	compare: (left: T, right: T) => Ordering,
): Ordering {
	return !present(left)
		? !present(right)
			? "Equal"
			: "Less"
		: !present(right)
			? "Greater"
			: compare(unwrapSome(left), unwrapSome(right));
}

/** The iterator of an option taken by value, which owns the payload until it hands it on. */
export function intoIter<T>(value: Option<T>, dropValue?: (value: Present<T>) => void): ArrayIter<Present<T>> {
		return of(present(value) ? [payload(value)] : [], dropValue);
	}

/** `bool::then`: what the closure gives where the condition holds, and the closure dropped where it does not. */
export function boolThen<T>(condition: boolean, operation: () => T): Option<T> {
	if (condition) return some(calledOnce(operation));
	dropClosure(operation);
	return null;
}
