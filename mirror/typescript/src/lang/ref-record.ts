import type { Formatter } from "../fmt/fmt.ts";
import { cell, deref, type Ref } from "./ref.ts";
import type { Clone, Hash, Ord, PartialEq, PartialOrd } from "./traits.ts";
import { forwardPartialOrd, notEqual, wrappedEqAt } from "../cmp/cmp.ts";

interface Formats<T> { fmt(value: T, formatter: Formatter): unknown }

/** The independent empty place that is the default mutable string reference. */
export function defaultStr(): Ref<string> { return cell(""); }

/**
 * Records of `&mut T`. A borrow of a value-like `T` is a `Ref`, and one generic code holds of a
 * `T` it does not know may be the object itself; each record reads the value either way and
 * hands it to the record of `T`.
 */
export function fmt<T>(inner: Formats<T>): Formats<T | Ref<T>> {
  return { fmt: (value, formatter) => inner.fmt(deref(value), formatter) };
}

export function partialEq<T>(inner: PartialEq<T>): PartialEq<T | Ref<T>> {
  return {
    eq: (left, right) => inner.eq(deref(left), deref(right), wrappedEqAt("mutRef")),
    ne: (left, right) => notEqual(inner, deref(left), deref(right)),
  };
}

export function partialOrd<T>(inner: PartialOrd<T>): PartialOrd<T | Ref<T>> {
  return forwardPartialOrd(inner, (left, right, compare) => compare(deref(left), deref(right)), "mutRef");
}

/** `PartialEq` of `&T`, which is the value it refers to: `T`'s, called at the library's site of `&T`'s. */
export function sharedPartialEq<T, U = T>(inner: PartialEq<T, U>): PartialEq<T, U> {
  return {
    eq: (left, right) => inner.eq(left, right, wrappedEqAt("ref")),
    ne: (left, right) => notEqual(inner, left, right),
  };
}

/** `PartialOrd` of `&T`: `T`'s, each method called at the library's site of `&T`'s. */
export function sharedPartialOrd<T>(inner: PartialOrd<T>): PartialOrd<T> {
  return forwardPartialOrd(inner, (left, right, compare) => compare(left, right), "ref");
}

/** `PartialEq` of `&T` held as the `Ref` of its place: `T`'s, called at the library's site of `&T`'s. */
export function placedPartialEq<T>(inner: PartialEq<T>): PartialEq<T | Ref<T>> {
  return {
    eq: (left, right) => inner.eq(deref(left), deref(right), wrappedEqAt("ref")),
    ne: (left, right) => notEqual(inner, deref(left), deref(right)),
  };
}

/** `PartialOrd` of `&T` held as the `Ref` of its place: `T`'s, called at the library's site of `&T`'s. */
export function placedPartialOrd<T>(inner: PartialOrd<T>): PartialOrd<T | Ref<T>> {
  return forwardPartialOrd(inner, (left, right, compare) => compare(deref(left), deref(right)), "ref");
}

export function ord<T>(inner: Ord<T>): Pick<Ord<T | Ref<T>>, "cmp"> {
  return { cmp: (left, right) => inner.cmp(deref(left), deref(right)) };
}

export function hash<T>(inner: Hash<T>): Hash<T | Ref<T>> {
  return { hash: (value, state) => inner.hash(deref(value), state) };
}

/** `AsRef` and `Borrow` of `&mut T`: `T`'s, of the value the borrow reaches. */
export function asRef<T, U>(inner: { asRef(value: T): U }): { asRef(value: T | Ref<T>): U } {
  return { asRef: (value) => inner.asRef(deref(value)) };
}

export function borrow<T, U>(inner: { borrow(value: T): U }): { borrow(value: T | Ref<T>): U } {
  return { borrow: (value) => inner.borrow(deref(value)) };
}

/** `AsFd` of `&mut T`: `T`'s, of the value the borrow reaches. */
export function asFd<T, Lent>(inner: { asFd(value: T): Lent }): { asFd(value: T | Ref<T>): Lent } {
  return { asFd: (value) => inner.asFd(deref(value)) };
}

/** `Clone` of a shared borrow, which copies the borrow: the value it refers to, not a clone of it. */
export function cloneShared<T>(): Clone<T> {
  return { clone: (value) => value };
}
