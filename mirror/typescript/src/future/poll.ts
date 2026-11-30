// `std::task::Poll`'s methods, and what `?` makes of a `Poll` of a `Result`.

import { writeStrFormatter } from "../fmt/fmt.ts";
import { debugTuple, fieldDebugTuple, finishDebugTuple } from "../fmt/builders.ts";
import { type Hasher, writeIsize } from "../hash/hash.ts";
import { panic } from "../lang/panic.ts";
import type { Clone, Debug, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some, unwrapSome } from "../option/option.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import type { Poll } from "./future.ts";
import { stdAt } from "../lang/std-site.ts";
import { POLL_CLONE_READY, POLL_EQ_READY, POLL_PARTIAL_CMP_READY } from "../lang/std-locations.ts";

function ready<T>(value: T): Poll<T> {
	return { tag: "Ready", 0: value };
}

function pending<T>(): Poll<T> {
	return { tag: "Pending" };
}

export function map<T, U>(self: Poll<T>, mapper: (value: T) => U): Poll<U> {
	return self.tag === "Ready" ? ready(mapper(self[0])) : pending();
}

/** `Poll<Result<T, E>>::map_ok`. */
export function mapOk<T, E, U>(self: Poll<Result<T, E>>, mapper: (value: T) => U): Poll<Result<U, E>> {
	return map(self, (result): Result<U, E> => (result.ok ? ok(mapper(result.value)) : err(result.error)));
}

/** `Poll<Result<T, E>>::map_err`. */
export function mapErr<T, E, F>(self: Poll<Result<T, E>>, mapper: (error: E) => F): Poll<Result<T, F>> {
	return map(self, (result): Result<T, F> => (result.ok ? ok(result.value) : err(mapper(result.error))));
}

/** `Poll<Option<Result<T, E>>>::map_ok`. */
export function mapOkOption<T, E, U>(
	self: Poll<Option<Result<T, E>>>,
	mapper: (value: T) => U,
): Poll<Option<Result<U, E>>> {
	return map(self, (present): Option<Result<U, E>> => {
		if (present === null) return null;
		const result = unwrapSome<Result<T, E>>(present);
		return some(result.ok ? ok(mapper(result.value)) : err(result.error));
	});
}

/** `Poll<Option<Result<T, E>>>::map_err`. */
export function mapErrOption<T, E, F>(
	self: Poll<Option<Result<T, E>>>,
	mapper: (error: E) => F,
): Poll<Option<Result<T, F>>> {
	return map(self, (present): Option<Result<T, F>> => {
		if (present === null) return null;
		const result = unwrapSome<Result<T, E>>(present);
		return some(result.ok ? ok(result.value) : err(mapper(result.error)));
	});
}

/** The error a `Poll<Result>` is ready with, which `?` returns; none for any other. */
export function resultError<T, E>(self: Poll<Result<T, E>>): Option<E> {
	return self.tag === "Ready" && !self[0].ok ? some(self[0].error) : null;
}

/** What `?` gives of a `Poll<Result>` that is not ready with an error: the value it is ready with. */
export function resultOutput<T, E>(self: Poll<Result<T, E>>): Poll<T> {
	if (self.tag === "Pending") return pending();
	if (!self[0].ok) panic("internal error: `?` gave the output of an error it returns");
	return ready(self[0].value);
}

/** The error a `Poll<Option<Result>>` is ready with, which `?` returns; none for any other. */
export function optionResultError<T, E>(self: Poll<Option<Result<T, E>>>): Option<E> {
	if (self.tag === "Pending" || self[0] === null) return null;
	const result = unwrapSome<Result<T, E>>(self[0]);
	return result.ok ? null : some(result.error);
}

/** What `?` gives of a `Poll<Option<Result>>` that is not ready with an error. */
export function optionResultOutput<T, E>(self: Poll<Option<Result<T, E>>>): Poll<Option<T>> {
	if (self.tag === "Pending") return pending();
	if (self[0] === null) return ready(null);
	const result = unwrapSome<Result<T, E>>(self[0]);
	if (!result.ok) panic("internal error: `?` gave the output of an error it returns");
	return ready(some(result.value));
}

/** What `?` returns from a function that gives a `Poll<Result>`. */
export function readyErr<T, E>(error: E): Poll<Result<T, E>> {
	return ready(err(error));
}

/** What `?` returns from a function that gives a `Poll<Option<Result>>`. */
export function readySomeErr<T, E>(error: E): Poll<Option<Result<T, E>>> {
	return ready(some<Result<T, E>>(err(error)));
}

// What `Poll` derives. Its variants are in the order `Ready`, `Pending`, which is the order
// they compare in and the discriminants they hash.

export function PartialEq<T>(inner: PartialEq<T>): PartialEq<Poll<T>> {
	return {
		eq: (left, right) =>
			left.tag === "Ready" ? right.tag === "Ready" && inner.eq(left[0], right[0], stdAt(POLL_EQ_READY)) : right.tag === "Pending",
	};
}

export function PartialOrd<T>(inner: PartialOrd<T>): PartialOrd<Poll<T>> {
	return {
		partialCmp: (left, right) => {
			if (left.tag === "Ready" && right.tag === "Ready") return inner.partialCmp(left[0], right[0], stdAt(POLL_PARTIAL_CMP_READY));
			if (left.tag === right.tag) return "Equal";
			return left.tag === "Ready" ? "Less" : "Greater";
		},
	};
}

export function Ord<T>(inner: Ord<T>): Ord<Poll<T>> {
	return {
		cmp: (left, right) => {
			if (left.tag === "Ready" && right.tag === "Ready") return inner.cmp(left[0], right[0]);
			if (left.tag === right.tag) return "Equal";
			return left.tag === "Ready" ? "Less" : "Greater";
		},
	};
}

export function Clone<T>(inner: Clone<T>): Clone<Poll<T>> {
	return { clone: (value) => (value.tag === "Ready" ? ready(inner.clone(value[0], stdAt(POLL_CLONE_READY))) : pending()) };
}

export function Debug<T>(inner: Debug<T>): Debug<Poll<T>> {
	return {
		fmt: (value, formatter) => {
			if (value.tag === "Pending") writeStrFormatter(formatter, "Pending");
			else finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Ready"), value[0], inner));
		},
	};
}

export function Hash<T>(inner: Hash<T>): Hash<Poll<T>> {
	return {
		hash: (value, state: Hasher) => {
			writeIsize(state, value.tag === "Ready" ? 0 : 1);
			if (value.tag === "Ready") inner.hash(value[0], state);
			return undefined;
		},
	};
}
