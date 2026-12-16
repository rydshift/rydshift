import type { Option as OptionType } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import { ref, type Ref } from "../lang/ref.ts";
import { Hasher, writeIsize as writeIsizeHasher } from "../hash/hash.ts";
import { FORMATTED, panic, withCleanup } from "../lang/panic.ts";
import type { Location } from "../lang/location.ts";
import { drop as dropClosure } from "../lang/closure.ts";
import { calledOnce } from "../lang/called-once.ts";
import type { Clone, Debug, Default, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import { type ArrayIter, Iter } from "../iter/iter.ts";
import { stdAt } from "../lang/std-site.ts";
import {
	RESULT_CLONED_VALUE,
	RESULT_CLONE_ERR,
	RESULT_CLONE_FROM_ERR,
	RESULT_CLONE_FROM_OK,
	RESULT_CLONE_OK,
	RESULT_EQ_ERR,
	RESULT_EQ_OK,
	RESULT_PARTIAL_CMP_ERR,
	RESULT_PARTIAL_CMP_OK,
} from "../lang/std-locations.ts";

export type OkPayload<R> = R extends { readonly ok: true; readonly value: infer T } ? T : never;
export type ErrPayload<R> = R extends { readonly ok: false; readonly error: infer E } ? E : never;
export function ok<T>(value: T): Result<T, never> { return { ok: true, value }; }
export function err<E>(error: E): Result<never, E> { return { ok: false, error }; }

import {
	Formatter,
	toString as toStringFormatter,
} from "../fmt/fmt.ts";
import {
	debugTuple as debugTupleFormatter,
	fieldDebugTuple,
	finishDebugTuple,
} from "../fmt/builders.ts";
import { empty, of, once } from "../iter/sources.ts";
import { cloneFromThrough, heldPlace, placed, replacedByClone } from "../mem/clone-from.ts";

export type Result<T, E> = { readonly ok: true; readonly value: T } | { readonly ok: false; readonly error: E };

function rendered<T>(value: T, record: Debug<T>): string { const formatter = new Formatter(); record.fmt(value, formatter); return toStringFormatter(formatter); }

export function resultAsMut<T, E>(place: Ref<Result<T, E>>, okBoxed: true, errBoxed: true): Result<Ref<T>, Ref<E>>;
export function resultAsMut<T, E>(place: Ref<Result<T, E>>, okBoxed: true, errBoxed: false): Result<Ref<T>, E>;
export function resultAsMut<T, E>(place: Ref<Result<T, E>>, okBoxed: false, errBoxed: true): Result<T, Ref<E>>;
export function resultAsMut<T, E>(place: Ref<Result<T, E>>, okBoxed: false, errBoxed: false): Result<T, E>;
export function resultAsMut<T, E>(place: Ref<Result<T, E>>, okBoxed: boolean, errBoxed: boolean): Result<T | Ref<T>, E | Ref<E>> {
	const value = place.v;
	if (value.ok) {
		if (!okBoxed) return value;
		return { ok: true, value: ref(() => {
			const current = place.v;
			return current.ok ? current.value : panic("rydshift: invalidated Result::as_mut reference");
		}, (replacement) => { place.v = { ok: true, value: replacement }; }) };
	}
	if (!errBoxed) return value;
	return { ok: false, error: ref(() => {
		const current = place.v;
		return current.ok ? panic("rydshift: invalidated Result::as_mut reference") : current.error;
	}, (replacement) => { place.v = { ok: false, error: replacement }; }) };
}

export function resultIterMut<T, E>(place: Ref<Result<T, E>>, boxed: true): ArrayIter<Ref<T>>;
export function resultIterMut<T, E>(place: Ref<Result<T, E>>, boxed: false): ArrayIter<T>;
export function resultIterMut<T, E>(place: Ref<Result<T, E>>, boxed: boolean): ArrayIter<T | Ref<T>> {
	if (!place.v.ok) return empty();
	if (!boxed) {
		const current = place.v;
		return current.ok ? once<T | Ref<T>>(current.value) : empty();
	}
	return once<T | Ref<T>>(ref(() => {
		const current = place.v;
		return current.ok ? current.value : panic("rydshift: invalidated Result::iter_mut reference");
	}, (replacement) => { place.v = { ok: true, value: replacement }; }));
}

export function isOk<T, E>(value: Result<T, E>): boolean { return value.ok; }

export function isErr<T, E>(value: Result<T, E>): boolean { return !value.ok; }

export function isOkAnd<T, E>(value: Result<T, E>, predicate: (inner: T) => boolean): boolean {
  if (value.ok) return calledOnce(predicate, value.value);
  dropClosure(predicate);
  return false;
}

export function isErrAnd<T, E>(value: Result<T, E>, predicate: (errorValue: E) => boolean): boolean {
  if (!value.ok) return calledOnce(predicate, value.error);
  dropClosure(predicate);
  return false;
}

export function asRef<T, E>(value: Result<T, E>): Result<T, E> { return value; }

export function map<T, E, U>(value: Result<T, E>, operation: (inner: T) => U): Result<U, E> {
  if (value.ok) return { ok: true, value: calledOnce(operation, value.value) };
  dropClosure(operation);
  return value;
}

export function mapErr<T, E, F>(value: Result<T, E>, operation: (errorValue: E) => F): Result<T, F> {
  if (!value.ok) return { ok: false, error: calledOnce(operation, value.error) };
  dropClosure(operation);
  return value;
}

export function mapOr<T, E, U>(value: Result<T, E>, fallback: U, operation: (inner: T) => U): U {
  if (value.ok) return calledOnce(operation, value.value);
  dropClosure(operation);
  return fallback;
}

export function mapOrElse<T, E, U>(value: Result<T, E>, fallback: (errorValue: E) => U, operation: (inner: T) => U): U {
  // The closure not called is dropped as the method returns, or as a panic in the other leaves it.
  return withCleanup(
    () => (value.ok ? calledOnce(operation, value.value) : calledOnce(fallback, value.error)),
    () => dropClosure(value.ok ? fallback : operation),
  );
}

export function inspect<T, E>(value: Result<T, E>, operation: (inner: T) => void): Result<T, E> {
  if (value.ok) calledOnce(operation, value.value);
  else dropClosure(operation);
  return value;
}

export function inspectErr<T, E>(value: Result<T, E>, operation: (errorValue: E) => void): Result<T, E> {
  if (!value.ok) calledOnce(operation, value.error);
  else dropClosure(operation);
  return value;
}

export function andThen<T, E, U>(value: Result<T, E>, operation: (inner: T) => Result<U, E>): Result<U, E> {
  if (value.ok) return calledOnce(operation, value.value);
  dropClosure(operation);
  return value;
}

export function orElse<T, E, F>(value: Result<T, E>, operation: (errorValue: E) => Result<T, F>): Result<T, F> {
  if (!value.ok) return calledOnce(operation, value.error);
  dropClosure(operation);
  return value;
}

export function and<T, E, U>(value: Result<T, E>, other: Result<U, E>): Result<U, E> { return value.ok ? other : value; }

export function or<T, E, F>(value: Result<T, E>, other: Result<T, F>): Result<T, F> { return value.ok ? value : other; }

export function unwrap<T, E>(value: Result<T, E>, errorDebug: Debug<E>, at?: Location): T { return value.ok ? value.value : panic(`called \`Result::unwrap()\` on an \`Err\` value: ${rendered(value.error, errorDebug)}`, FORMATTED, "report", at); }

export function expect<T, E>(value: Result<T, E>, message: string, errorDebug: Debug<E>, at?: Location): T { return value.ok ? value.value : panic(`${message}: ${rendered(value.error, errorDebug)}`, FORMATTED, "report", at); }

export function unwrapErr<T, E>(value: Result<T, E>, okDebug: Debug<T>, at?: Location): E { return value.ok ? panic(`called \`Result::unwrap_err()\` on an \`Ok\` value: ${rendered(value.value, okDebug)}`, FORMATTED, "report", at) : value.error; }

export function expectErr<T, E>(value: Result<T, E>, message: string, okDebug: Debug<T>, at?: Location): E { return value.ok ? panic(`${message}: ${rendered(value.value, okDebug)}`, FORMATTED, "report", at) : value.error; }

/** The value, on the author's word that the result is `Ok`: nothing is checked. */
export function unwrapUnchecked<T, E>(value: Result<T, E>, _at?: Location): T;
export function unwrapUnchecked(value: { readonly ok: boolean; readonly value?: unknown }, _at?: Location): unknown { return value.value; }

/** The error, on the author's word that the result is `Err`: nothing is checked. */
export function unwrapErrUnchecked<T, E>(value: Result<T, E>, _at?: Location): E;
export function unwrapErrUnchecked(value: { readonly ok: boolean; readonly error?: unknown }, _at?: Location): unknown { return value.error; }

/** `expect` on the author's word that the result is `Ok`: the message is never shown. */
export function expectUnchecked<T, E>(value: Result<T, E>, _message: string): T { return unwrapUnchecked(value); }

/** `expect_err` on the author's word that the result is `Err`: the message is never shown. */
export function expectErrUnchecked<T, E>(value: Result<T, E>, _message: string): E { return unwrapErrUnchecked(value); }

export function unwrapOr<T, E>(value: Result<T, E>, fallback: T): T { return value.ok ? value.value : fallback; }

export function unwrapOrElse<T, E>(value: Result<T, E>, operation: (errorValue: E) => T, _at?: Location): T {
  if (!value.ok) return calledOnce(operation, value.error);
  dropClosure(operation);
  return value.value;
}

export function unwrapOrDefault<T, E>(value: Result<T, E>, defaultRecord: Default<T>): T { return value.ok ? value.value : defaultRecord.default(); }

export function okResult<T, E>(value: Result<T, E>): OptionType<T> { return value.ok ? some(value.value) : null; }

export function errResult<T, E>(value: Result<T, E>): OptionType<E> { return value.ok ? null : some(value.error); }

export function iter<T, E>(value: Result<T, E>): ArrayIter<T> { return value.ok ? once(value.value) : empty(); }

export function copied<T, E>(value: Result<T, E>): Result<T, E> { return value; }

export function cloned<T, E>(value: Result<T, E>, record: Clone<T>): Result<T, E> { return value.ok ? { ok: true, value: record.clone(value.value, stdAt(RESULT_CLONED_VALUE)) } : value; }

export function transpose<T, E>(value: Result<OptionType<T>, E>): OptionType<Result<T, E>> { return value.ok ? (value.value === null ? null : some({ ok: true, value: unwrapSome<T>(value.value) })) : some(value); }

export function flatten<T, E>(value: Result<Result<T, E>, E>): Result<T, E> { return value.ok ? value.value : value; }

export function PartialEq<T, E>(okRecord: PartialEq<T>, errorRecord: PartialEq<E>): PartialEq<Result<T, E>> { return { eq: (left, right) => left.ok ? right.ok && okRecord.eq(left.value, right.value, stdAt(RESULT_EQ_OK)) : !right.ok && errorRecord.eq(left.error, right.error, stdAt(RESULT_EQ_ERR)) }; }

export function Ord<T, E>(okRecord: Ord<T>, errorRecord: Ord<E>): Ord<Result<T, E>> { return { cmp: (left, right) => left.ok ? (right.ok ? okRecord.cmp(left.value, right.value) : "Less") : right.ok ? "Greater" : errorRecord.cmp(left.error, right.error) }; }

export function PartialOrd<T, E>(okRecord: PartialOrd<T>, errorRecord: PartialOrd<E>): PartialOrd<Result<T, E>> { return { partialCmp: (left, right) => left.ok ? (right.ok ? okRecord.partialCmp(left.value, right.value, stdAt(RESULT_PARTIAL_CMP_OK)) : "Less") : right.ok ? "Greater" : errorRecord.partialCmp(left.error, right.error, stdAt(RESULT_PARTIAL_CMP_ERR)) }; }

export function Debug<T, E>(okRecord: Debug<T>, errorRecord: Debug<E>): Debug<Result<T, E>> { return { fmt: (value, formatter) => { if (value.ok) finishDebugTuple(fieldDebugTuple(debugTupleFormatter(formatter, "Ok"), value.value, okRecord)); else finishDebugTuple(fieldDebugTuple(debugTupleFormatter(formatter, "Err"), value.error, errorRecord)); } }; }

/** The `Debug` of a `ControlFlow`, held as the result of what it continues with and what it breaks with. */
export function DebugControlFlow<C, B>(continueRecord: Debug<C>, breakRecord: Debug<B>): Debug<Result<C, B>> { return { fmt: (value, formatter) => { if (value.ok) finishDebugTuple(fieldDebugTuple(debugTupleFormatter(formatter, "Continue"), value.value, continueRecord)); else finishDebugTuple(fieldDebugTuple(debugTupleFormatter(formatter, "Break"), value.error, breakRecord)); } }; }

/** `Clone` of a `ControlFlow`, which derives it: its `clone_from` the provided one. */
export function CloneControlFlow<T, E>(okRecord: Clone<T>, errorRecord: Clone<E>): Clone<Result<T, E>> {
	return { clone: Clone(okRecord, errorRecord).clone };
}

/**
 * Its `clone_from` Rust's: the payload cloned from the source's where both are of one variant,
 * otherwise the clone written over the place and the payload it held dropped.
 */
export function Clone<T, E>(
	okRecord: Clone<T>,
	errorRecord: Clone<E>,
	dropOk?: (value: T) => void,
	dropErr?: (error: E) => void,
): Clone<Result<T, E>> {
	const record: Clone<Result<T, E>> = {
		clone: (value) => value.ok ? { ok: true, value: okRecord.clone(value.value, stdAt(RESULT_CLONE_OK)) } : { ok: false, error: errorRecord.clone(value.error, stdAt(RESULT_CLONE_ERR)) },
		cloneFrom: (target, source) => {
			const held = placed(target);
			if (held.ok && source.ok) {
				const place = heldPlace(target, (value: Result<T, E>) => value.ok ? value.value : held.value, (value: T): Result<T, E> => ({ ok: true, value }));
				return cloneFromThrough(okRecord, place, source.value, stdAt(RESULT_CLONE_FROM_OK), dropOk);
			}
			if (!held.ok && !source.ok) {
				const place = heldPlace(target, (value: Result<T, E>) => value.ok ? held.error : value.error, (error: E): Result<T, E> => ({ ok: false, error }));
				return cloneFromThrough(errorRecord, place, source.error, stdAt(RESULT_CLONE_FROM_ERR), dropErr);
			}
			return replacedByClone(record, target, source, (replaced: Result<T, E>) => {
				if (replaced.ok) dropOk?.(replaced.value);
				else dropErr?.(replaced.error);
			});
		},
	};
	return record;
}

export function Hash<T, E>(okRecord: Hash<T>, errorRecord: Hash<E>): Hash<Result<T, E>> { return { hash: (value, state: Hasher) => { writeIsizeHasher(state, value.ok ? 0 : 1); if (value.ok) okRecord.hash(value.value, state); else errorRecord.hash(value.error, state); return undefined; } }; }

/** The iterator of a result taken by value: it owns the value until it hands it on, and an error is dropped at once. */
export function intoIter<T, E>(value: Result<T, E>, dropValue?: (value: T) => void, dropError?: (error: E) => void): ArrayIter<T> {
  if (value.ok) return of([value.value], dropValue);
  dropError?.(value.error);
  return of<T>([], dropValue);
}
