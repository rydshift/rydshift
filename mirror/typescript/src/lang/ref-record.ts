import type { Formatter } from "../fmt/fmt.ts";
import type { Ref } from "./ref.ts";
import type { Clone, Hash, Ord, PartialEq, PartialOrd } from "./traits.ts";
import { forwardPartialOrd, notEqual } from "../cmp/cmp.ts";

interface Formats<T> { fmt(value: T, formatter: Formatter): unknown }

/**
 * Records of `&mut T` for a value-like `T`. Such a borrow is a `Ref`, so each record reads the
 * value the `Ref` holds and hands it to the record of `T`.
 */
export function fmt<T>(inner: Formats<T>): Formats<Ref<T>> {
		return { fmt: (value, formatter) => inner.fmt(value.v, formatter) };
	}

export function partialEq<T>(inner: PartialEq<T>): PartialEq<Ref<T>> {
		return {
			eq: (left, right) => inner.eq(left.v, right.v),
			ne: (left, right) => notEqual(inner, left.v, right.v),
		};
	}

export function partialOrd<T>(inner: PartialOrd<T>): PartialOrd<Ref<T>> {
		return forwardPartialOrd(inner, (left, right, compare) => compare(left.v, right.v));
	}

export function ord<T>(inner: Ord<T>): Ord<Ref<T>> {
		return { cmp: (left, right) => inner.cmp(left.v, right.v) };
	}

export function hash<T>(inner: Hash<T>): Hash<Ref<T>> {
		return { hash: (value, state) => inner.hash(value.v, state) };
	}

/** `Clone` of a shared borrow, which copies the borrow: the value it refers to, not a clone of it. */
export function cloneShared<T>(): Clone<T> {
		return { clone: (value) => value };
	}
