import { Hasher, writeIsize as writeIsizeHasher } from "../hash/hash.ts";
import { panic } from "../lang/panic.ts";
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
import type { Ordering } from "../cmp/index.ts";
import { type ArrayIter, Iter } from "../iter/iter.ts";
import type { Option } from "./index.ts";
import { empty, of, once } from "../iter/sources.ts";
import { debugTuple as debugTupleFormatter, fieldDebugTuple, finishDebugTuple, writeStrFormatter } from "../fmt/fmt.ts";

export type Payload<O> = O extends Some<infer T> ? T : Exclude<O, null>;
/** `T` as a payload read out of an option. A bare `null` argument infers `T` as `null`, and has no payload. */
export type Present<T> = [T] extends [null] ? never : T;

export class Some<T> {
	readonly #some = true;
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
		return panic("called `Option::unwrap()` on a `None` value");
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

function mutablePayload<T>(place: Ref<Option<T>>, boxed: true): Ref<T>;
function mutablePayload<T>(place: Ref<Option<T>>, boxed: false): T;
function mutablePayload<T>(place: Ref<Option<T>>, boxed: boolean): T | Ref<T> {
	const payload = unwrapSome(place.v);
	if (!boxed) return payload;
	return ref(
		() => unwrapSome(place.v),
		(value) => {
			place.v = some(value);
		},
	);
}

export function optionAsMut<T>(place: Ref<Option<T>>, boxed: true): Option<Ref<T>>;
export function optionAsMut<T>(place: Ref<Option<T>>, boxed: false): Option<T>;
export function optionAsMut<T>(
	place: Ref<Option<T>>,
	boxed: boolean,
): Option<T | Ref<T>> {
	if (!present(place.v)) return null;
	return boxed
		? some(mutablePayload(place, true))
		: some(mutablePayload(place, false));
}

export function optionTakeIf<T>(
	place: Ref<Option<T>>,
	predicate: (inner: Ref<T>) => boolean,
	boxed: true,
): Option<T>;
export function optionTakeIf<T>(
	place: Ref<Option<T>>,
	predicate: (inner: T) => boolean,
	boxed: false,
): Option<T>;
export function optionTakeIf<T>(
	place: Ref<Option<T>>,
	predicate: (inner: T | Ref<T>) => boolean,
	boxed: boolean,
): Option<T> {
	if (!present(place.v)) return null;
	const matches = boxed
		? predicate(mutablePayload(place, true))
		: predicate(mutablePayload(place, false));
	if (!matches) return null;
	const old = place.v;
	place.v = null;
	return old;
}

export function optionGetOrInsert<T>(
	place: Ref<Option<T>>,
	fallback: T,
	boxed: true,
): Ref<T>;
export function optionGetOrInsert<T>(
	place: Ref<Option<T>>,
	fallback: T,
	boxed: false,
): T;
export function optionGetOrInsert<T>(
	place: Ref<Option<T>>,
	fallback: T,
	boxed: boolean,
): T | Ref<T> {
	if (!present(place.v)) place.v = some(fallback);
	return boxed ? mutablePayload(place, true) : mutablePayload(place, false);
}

export function optionGetOrInsertWith<T>(
	place: Ref<Option<T>>,
	operation: () => T,
	boxed: true,
): Ref<T>;
export function optionGetOrInsertWith<T>(
	place: Ref<Option<T>>,
	operation: () => T,
	boxed: false,
): T;
export function optionGetOrInsertWith<T>(
	place: Ref<Option<T>>,
	operation: () => T,
	boxed: boolean,
): T | Ref<T> {
	if (!present(place.v)) place.v = some(operation());
	return boxed ? mutablePayload(place, true) : mutablePayload(place, false);
}

export function optionGetOrInsertDefault<T>(
	place: Ref<Option<T>>,
	defaultRecord: Default<T>,
	boxed: true,
): Ref<T>;
export function optionGetOrInsertDefault<T>(
	place: Ref<Option<T>>,
	defaultRecord: Default<T>,
	boxed: false,
): T;
export function optionGetOrInsertDefault<T>(
	place: Ref<Option<T>>,
	defaultRecord: Default<T>,
	boxed: boolean,
): T | Ref<T> {
	if (!present(place.v)) place.v = some(defaultRecord.default());
	return boxed ? mutablePayload(place, true) : mutablePayload(place, false);
}

export function optionInsert<T>(
	place: Ref<Option<T>>,
	value: T,
	boxed: true,
	dropValue?: (value: T) => void,
): Ref<T>;
export function optionInsert<T>(
	place: Ref<Option<T>>,
	value: T,
	boxed: false,
	dropValue?: (value: T) => void,
): T;
export function optionInsert<T>(
	place: Ref<Option<T>>,
	value: T,
	boxed: boolean,
	dropValue?: (value: T) => void,
): T | Ref<T> {
	if (present(place.v)) dropValue?.(unwrapSome(place.v));
	place.v = some(value);
	return boxed ? mutablePayload(place, true) : mutablePayload(place, false);
}

export function optionIterMut<T>(place: Ref<Option<T>>, boxed: true): ArrayIter<Ref<T>>;
export function optionIterMut<T>(place: Ref<Option<T>>, boxed: false): ArrayIter<T>;
export function optionIterMut<T>(
	place: Ref<Option<T>>,
	boxed: boolean,
): ArrayIter<T | Ref<T>> {
	if (!present(place.v)) return empty();
	return once(
		boxed ? mutablePayload(place, true) : mutablePayload(place, false),
	);
}

export function isSome<O extends Option<unknown>>(value: O): boolean {
		return present(value);
	}

export function isNone<O extends Option<unknown>>(value: O): boolean {
		return !present(value);
	}

export function isSomeAnd<T>(value: Option<T>, predicate: (inner: T) => boolean): boolean {
		return present(value) && predicate(unwrapSome<T>(value));
	}

export function isNoneOr<T>(value: Option<T>, predicate: (inner: T) => boolean): boolean {
		return !present(value) || predicate(unwrapSome<T>(value));
	}

export function asRef<O extends Option<unknown>>(value: O): O {
		return value;
	}

export function asDeref<O extends Option<unknown>>(value: O): O {
		return value;
	}

export function map<T, U>(value: Option<T>, operation: (inner: T) => U): Option<U> {
		return present(value) ? some(operation(unwrapSome<T>(value))) : null;
	}

export function mapOr<T, U>(value: Option<T>, fallback: U, operation: (inner: T) => U): U {
		return present(value) ? operation(unwrapSome<T>(value)) : fallback;
	}

export function mapOrElse<T, U>(
		value: Option<T>,
		fallback: () => U,
		operation: (inner: T) => U,
	): U {
		return present(value) ? operation(unwrapSome<T>(value)) : fallback();
	}

export function inspect<T>(value: Option<T>, operation: (inner: T) => void): Option<T> {
		if (present(value)) operation(unwrapSome<T>(value));
		return value;
	}

export function andThen<T, U>(
		value: Option<T>,
		operation: (inner: T) => Option<U>,
	): Option<U> {
		return present(value) ? operation(unwrapSome<T>(value)) : null;
	}

export function orElse<O extends Option<unknown>>(value: O, operation: () => O): O {
		return present(value) ? value : operation();
	}

export function filter<T>(value: Option<T>, predicate: (inner: T) => boolean): Option<T> {
		return present(value) && predicate(unwrapSome<T>(value)) ? value : null;
	}

export function unwrap<T>(value: Option<T>): Present<T> {
		return payload(value);
	}

/** The payload, on the author's word that there is one: `None` is not checked for. */
export function unwrapUnchecked<T>(value: Option<T>): Present<T>;
export function unwrapUnchecked(value: unknown): unknown {
	return value instanceof Some ? value.value : value;
}

/** `expect` on the author's word that there is a payload: the message is never shown. */
export function expectUnchecked<T>(value: Option<T>, _message: string): Present<T> {
	return unwrapUnchecked(value);
}

export function expect<T>(value: Option<T>, message: string): Present<T> {
		return present(value) ? payload(value) : panic(message);
	}

export function unwrapOr<T, F>(value: Option<T>, fallback: F): Present<T> | F {
		return present(value) ? payload(value) : fallback;
	}

export function unwrapOrElse<T, F>(value: Option<T>, operation: () => F): Present<T> | F {
		return present(value) ? payload(value) : operation();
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
		return present(value)
			? { ok: true, value: payload(value) }
			: { ok: false, error: operation() };
	}

export function take<T>(place: Ref<Option<T>>): Option<T> {
		const old = place.v;
		place.v = null;
		return old;
	}

export function replace<T>(place: Ref<Option<T>>, value: NoInfer<T>): Option<T> {
		const old = place.v;
		place.v = some(value);
		return old;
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
		return present(value) ? some(record.clone(unwrapSome<T>(value))) : null;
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
					: present(right) && inner.eq(unwrapSome(left), unwrapSome(right)),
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
						: inner.partialCmp(unwrapSome(left), unwrapSome(right)),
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

export function Clone<T>(inner: Clone<T>): Clone<Option<T>> {
		return {
			clone: (value) =>
				present(value) ? some(inner.clone(unwrapSome(value))) : null,
		};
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
