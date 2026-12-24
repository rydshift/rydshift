// Pointers to slices and to their elements: a slice lies where its first element does, in the
// array that keeps it, and elements a vector has allocated none for at their alignment.
import type { Ordering } from "../cmp/cmp.ts";
import { EQUAL } from "../cmp/ordering.ts";
import { lengthPointer } from "../fmt/pointer.ts";
import { danglingAt, fixedPlace, layElements, type PlaceAddress, placeElements, placePart, rowAddress, rowPlace } from "../lang/address.ts";
import { indexRefUnchecked, laidOutElement, PlacedRef, type Ref, SliceRef } from "../lang/ref.ts";
import type { Debug, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { SortLayout } from "../slice/sort/layout.ts";
import { exactSize, type RustLayout } from "../slice/sort/rust-layout.ts";
import type { Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import { fixed, ordered } from "./ptr.ts";

/** The array that keeps a slice's elements, and where in it the slice starts and ends. */
function bounds<T>(slice: Slice<T>): readonly [T[], number, number] {
	return slice instanceof SliceMut ? [slice.array, slice.start, slice.end] : [slice, 0, slice.length];
}

/** Where the first element of a slice of elements laid out as `layout` lies, in the array that keeps it. */
export function sliceAddress(slice: Slice<unknown> | null, layout: RustLayout): bigint {
	if (slice === null) return 0n;
	const [array, start] = bounds(slice);
	const size = exactSize(layout.size);
	return rowAddress(array, size, BigInt(layout.align)) + BigInt(start) * size;
}

/**
 * `slice`, of elements of `size` bytes each at `align`, as the reference to a value of a type
 * parameter that generic code takes: it lies where its first element does.
 */
export function placedSlice<S extends Slice<unknown>>(slice: S, size: bigint, align: bigint): Ref<S> {
	const [array, start] = bounds(slice);
	return new SliceRef(fixed(slice), rowPlace(array, size, align, BigInt(start) * size));
}

/**
 * The range `view` of a row, of elements of `size` bytes each at `align`, as a copy of what it
 * holds that lies where the range does: what a shared index by a range lends generic code.
 */
export function placedRange<T>(view: Slice<T>, size: bigint, align: bigint): Ref<T[]> {
	const [array, start, end] = bounds(view);
	return new SliceRef(fixed(array.slice(start, end)), rowPlace(array, size, align, BigInt(start) * size));
}

/**
 * `slice as *mut Outer`, a pointer to a slice made one to `made`, a struct that holds the slice in
 * its last field beside fields that take no bytes, its elements laid out as `layout`: which lies
 * where the first element does.
 */
export function wrappingSlice<Outer extends object>(made: Outer, slice: Slice<unknown>, layout: RustLayout): Outer {
	const [array, start] = bounds(slice);
	const size = exactSize(layout.size);
	placePart(made, rowPlace(array, size, BigInt(layout.align), BigInt(start) * size));
	return made;
}

/** `<*const [T]>::addr`: where the first element of the slice lies, its elements laid out as `layout`. */
export function sliceLayoutAddress(slice: Slice<unknown> | null, layout: SortLayout): bigint {
	return sliceAddress(slice, layout);
}

/**
 * `slice`, of elements laid out as `layout`, erased to `*const ()`: what keeps where its first
 * element lies, which the erased pointer's address reads, or `null`.
 */
export function sliceErased(slice: Slice<unknown> | null, layout: SortLayout): Ref<Slice<unknown>> | null {
	if (slice === null) return null;
	return placedSlice(slice, exactSize(layout.size), BigInt(layout.align));
}

/** The same address in programs configured to represent pointer-sized integers as numbers. */
export function sliceLayoutAddressNumber(slice: Slice<unknown> | null, layout: SortLayout): number {
	return Number(sliceAddress(slice, layout));
}

/**
 * `as_ptr` and `as_mut_ptr` of a slice or a vector of values held by value: the reference to its
 * first element, which lies where `&slice[0]` does, or, where it has none or they take no bytes,
 * one at where it would lie, which nothing reads through. An array's lie at `lying`, its place.
 */
export function elementsPointer<T>(slice: Slice<T>, layout?: SortLayout, lying?: PlaceAddress): Ref<T> {
	const [array, start, end] = bounds(slice);
	const first = indexRefUnchecked(array, start);
	if (layout === undefined) return first;
	const size = exactSize(layout.size);
	const align = BigInt(layout.align);
	if (lying !== undefined) layElements(array, size, align, lying);
	if (start < end && size > 0n) return laidOutElement(first, size, align);
	return new PlacedRef(first, fixedPlace(rowAddress(array, size, BigInt(layout.align)) + BigInt(start) * size));
}

/**
 * `as_ptr` and `as_mut_ptr` of a slice or a vector of objects, a pointer to which is the object:
 * its first element, or, where it has none, an object of no type at where the element would lie.
 */
export function elementsObject<T>(slice: Slice<T>, layout?: SortLayout, lying?: PlaceAddress): T | object {
	const [array, start, end] = bounds(slice);
	const first = array[start];
	if (layout === undefined) return start < end && first !== undefined ? first : {};
	const size = exactSize(layout.size);
	const align = BigInt(layout.align);
	if (lying !== undefined) layElements(array, size, align, lying);
	const row = rowAddress(array, size, align);
	if (start < end && first !== undefined) {
		placeElements(array, row, size);
		return first;
	}
	const none = {};
	danglingAt(none, row + BigInt(start) * size);
	return none;
}

/** `ptr::eq` of pointers to slices: they start at one address and are as long. */
export function sliceEq(left: Slice<unknown> | null, right: Slice<unknown> | null, layout: SortLayout): boolean {
	return sliceOrdered(left, right, layout) === EQUAL;
}

function sliceOrdered(left: Slice<unknown> | null, right: Slice<unknown> | null, layout: RustLayout): Ordering {
	const at = ordered(sliceAddress(left, layout), sliceAddress(right, layout));
	return at === EQUAL ? ordered(BigInt(left?.length ?? 0), BigInt(right?.length ?? 0)) : at;
}

/**
 * `fmt::Pointer` and `Debug` of a mutable pointer to a slice, or a box of one, whose elements are
 * laid out as `layout`: the address beside the length.
 */
export function SlicePointer<T extends Slice<unknown> | null>(layout: SortLayout): Debug<T> {
	return {
		fmt: (slice, formatter) => lengthPointer(formatter, sliceAddress(slice, layout), BigInt(slice?.length ?? 0)),
	};
}

export function SlicePartialEq<T extends Slice<unknown> | null>(layout: SortLayout): PartialEq<T> {
	return { isEq: true, eq: (left, right) => sliceOrdered(left, right, layout) === EQUAL };
}

export function SliceOrd<T extends Slice<unknown> | null>(layout: SortLayout): Ord<T> {
	return { cmp: (left, right) => sliceOrdered(left, right, layout) };
}

export function SlicePartialOrd<T extends Slice<unknown> | null>(layout: SortLayout): PartialOrd<T> {
	return { partialCmp: (left, right) => sliceOrdered(left, right, layout) };
}

/** A pointer to a slice hashes its address, then its length. */
export function SliceHash<T extends Slice<unknown> | null>(layout: SortLayout): Hash<T> {
	return {
		hash: (slice, state) => {
			state.writeUsize(sliceAddress(slice, layout));
			return state.writeUsize(BigInt(slice?.length ?? 0));
		},
	};
}
