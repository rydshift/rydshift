import { isRef, type Ref } from "../lang/ref.ts";
import { placedSlice } from "../ptr/slices.ts";
import type { Slice } from "../vec/indexing.ts";
import type { SliceMut } from "../vec/slice-mut.ts";
import type { Cow } from "./cow.ts";
import { handedBack, plainIn } from "./kept-handed.ts";
import { Making, narrowed } from "./kept-holders.ts";

/**
 * What a call gives back in a place the caller reaches, behind a `&mut`, in a slice or behind a
 * raw pointer, each value of a type parameter an impl for every `Cow` keeps the place of what it
 * borrows in made the caller's where it lies: a `Ref` is written through, and an object, which is
 * its own place, is made the caller's in itself, so every other reach of the place reads it so.
 */

/**
 * The `Cow` `self` generic code gives where it keeps where what it borrows lies, made in itself
 * as code that holds what it borrows by value holds one: the value of a `Ref` in its place. A
 * shell the caller was handed gives back the caller's `Cow` it was made of (`kept-handed.ts`).
 */
export function plainGivenIn<B, O>(self: Cow<B | Ref<B>, O>): Cow<B, O> {
	const handed = handedBack(self);
	if (handed === undefined) return plainIn(self);
	return narrowed(
		handed.origin,
		(held: unknown): held is Cow<B, O> =>
			typeof held === "object" && held !== null && "tag" in held && (held.tag === "Borrowed" || held.tag === "Owned"),
	);
}

/**
 * The `Cow` `self` of a slice, which generic code holds and lends a method of the caller's that
 * gave it back placed: what it borrows placed in itself where its first element lies, of elements
 * `size` bytes each at `align`, as generic code holds it again.
 */
export function placedRowIn<T, O>(self: Cow<Slice<T>, O>, size: bigint, align: bigint): Cow<Slice<T> | Ref<Slice<T>>, O> {
	if (self.tag === "Borrowed") Object.assign(self, { 0: placedSlice(self[0], size, align) });
	return self;
}

/**
 * A `&mut` of a value of a type parameter, which generic code holds as the `Ref` of its place or
 * as the object it is: the value written through the one, the object made the caller's in itself
 * by `make`, which keeps it the object it is.
 */
export function givenMut<T, U>(place: T | Ref<T>, make: (value: T) => U): U | Ref<U>;
export function givenMut<T, U extends T>(place: T | Ref<T>, make: (value: T) => U): U | Ref<U> {
	if (isRef(place)) {
		const making = new Making(make);
		place.v = making.of(place.v);
		return narrowed(place, (held: Ref<T>): held is Ref<U> => making.is(held.v));
	}
	return make(place);
}

/**
 * A slice, the array it is or the part of one a `SliceMut` lends: each element in its slot, so
 * the vector the slice is of holds each as the caller does.
 */
export function givenSlice<T, U>(slice: T[] | SliceMut<T>, make: (value: T) => U): U[] | SliceMut<U>;
export function givenSlice<T, U extends T>(slice: T[] | SliceMut<T>, make: (value: T) => U): U[] | SliceMut<U> {
	const making = new Making(make);
	const array = Array.isArray(slice) ? slice : slice.array;
	const start = Array.isArray(slice) ? 0 : slice.start;
	const end = Array.isArray(slice) ? slice.length : slice.end;
	array.slice(start, end).forEach((value, offset) => {
		array[start + offset] = making.of(value);
	});
	const made = (held: T[]): held is U[] => held.slice(start, end).every((value) => making.is(value));
	if (Array.isArray(slice)) return narrowed<T[], U[]>(slice, made);
	return narrowed<SliceMut<T>, SliceMut<U>>(slice, (held): held is SliceMut<U> => made(held.array));
}

/** A raw pointer, null or what a `&mut` of what it points to is: its place made as `make` does. */
export function givenPointer<P, Q>(pointer: P | null, make: (place: P) => Q): Q | null;
export function givenPointer<P, Q extends P>(pointer: P | null, make: (place: P) => Q): Q | null {
	return pointer === null ? null : make(pointer);
}

/** A `MaybeUninit`, which holds nothing until it is written: what it holds, where it does. */
export function givenUninit<T, U>(value: T, make: (value: T) => U): U;
export function givenUninit<T, U extends T>(value: T, make: (value: T) => U): U {
	const making = new Making(make);
	const made = value === undefined ? value : making.of(value);
	return narrowed<T, U>(made, (held): held is U => held === undefined || making.is(held));
}
