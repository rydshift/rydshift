// Boxes in a crate that reads their addresses: a box of a value held by value is a cell, which has
// an address of its own, and a box of a zero-sized value lies at its alignment, as Rust's does.
import { address, danglingAt, elementPlace, fixedPlace, layElements, PlaceAddress, placePart } from "../lang/address.ts";
import { type ErrorRecord, isDyn } from "../lang/dyn.ts";
import { boxedCell, deref, isRef, placeOfRef, type Ref, SliceRef } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import { BOX_CLONE_FROM_VALUE, BOX_CLONE_VALUE } from "../lang/std-locations.ts";
import type { Clone, Default } from "../lang/traits.ts";
import { cloneFromThrough } from "../mem/clone-from.ts";
import { exactSize, type RustLayout } from "../slice/sort/rust-layout.ts";
import { isObject } from "./ptr.ts";

/** `Box::new(value)` of a zero-sized object, which lies at `align`. */
export function danglingObject<T extends object>(value: T, align: bigint): T {
	danglingAt(value, align);
	return value;
}

/**
 * `Box::new(value)` in generic code, of the layout `layout`: a zero-sized object lies at its
 * alignment, and any other box is its value, which generic code holds it as.
 */
export function boxedGeneric<T>(value: T, layout: RustLayout): T {
	if (exactSize(layout.size) === 0n && typeof value === "object" && value !== null) {
		danglingAt(value, BigInt(layout.align));
	}
	return value;
}

/**
 * `Box::new(value)` of a zero-sized value: the cell the box is, at `align`, and an object it holds,
 * which lies in itself, there too.
 */
export function danglingCell<T>(value: T, align: bigint): Ref<T> {
	const made = boxedCell(value);
	danglingAt(made, align);
	if ((typeof value === "object" && value !== null) || typeof value === "function") danglingAt(value, align);
	return made;
}

/**
 * `Box::new(value)` in generic code of a crate that holds every box as a cell, of the layout
 * `layout`: the cell, at its alignment where the value is zero-sized.
 */
export function cellGeneric<T>(value: T, layout: RustLayout): Ref<T> {
	return exactSize(layout.size) === 0n ? danglingCell(value, BigInt(layout.align)) : boxedCell(value);
}

/** Where the value of the box `boxed` lies: in the cell, or where an unsized value says. */
export function boxPlace(boxed: unknown): PlaceAddress {
	if ((typeof boxed !== "object" && typeof boxed !== "function") || boxed === null) {
		throw new Error("rydshift: the address of a box held as its value");
	}
	const held: object = boxed;
	if (Array.isArray(held)) {
		// The elements of an unsized slice, which the code that handed the box laid out.
		const row = elementPlace(held, 0);
		if (row === undefined) throw new Error("rydshift: the address of a boxed slice no code laid out");
		return row;
	}
	if (!isDyn(held)) return new PlaceAddress(held, 0n);
	return held.place ?? new PlaceAddress(isObject(held.data) ? held.data : held, 0n);
}

/** `boxed`, a box of a slice of `size`-byte elements or the place of one, whose elements lie in a row. */
export function laidBox<B>(boxed: B, size: bigint, align: bigint): B {
	const held: unknown = deref<unknown>(boxed);
	if (Array.isArray(held) && elementPlace(held, 0) === undefined) layElements(held, size, align, undefined);
	return boxed;
}

/** The object the box `boxed`, a cell, or the place that holds one, holds, which lies where the box does. */
export function boxObject<T extends object>(boxed: Ref<Ref<T>>): T;
export function boxObject<T extends object>(boxed: Ref<T>): T;
export function boxObject<T extends object>(boxed: Ref<T> | Ref<Ref<T>>): T {
	const held = boxed.v;
	if (isRef<T>(held)) return boxObject<T>(held);
	placePart(held, boxPlace(boxed));
	return held;
}

/** `Box::from_raw` of a pointer to an object, which is that object: the cell a box of it is, where it lies. */
export function boxOfObject<T extends object>(object: T): Ref<T> {
	const made = boxedCell(object);
	placePart(made, fixedPlace(address(object)));
	return made;
}

/**
 * `Clone` of a box that is a cell, by `inner`'s of its value: a box of its own. Its `clone_from` is
 * the value's in the cell, which goes on lying where it does.
 */
export function CellClone<T>(inner: Clone<T>, dropInner?: (value: T) => void): Clone<Ref<T>>;
export function CellClone(inner: Clone<unknown>, dropInner?: (value: unknown) => void): Clone<unknown> {
	const value = (boxed: unknown): unknown => (isRef(boxed) ? boxed.v : boxed);
	return {
		clone: (boxed) => {
			const cloned = inner.clone(value(boxed), stdAt(BOX_CLONE_VALUE));
			return isRef(boxed) ? boxedCell(cloned) : cloned;
		},
		cloneFrom: (place, source) => cloneFromThrough(inner, value(place), value(source), stdAt(BOX_CLONE_FROM_VALUE), dropInner),
	};
}

/** `Default` of a box that is a cell, by `inner`'s of its value. */
export function CellDefault<T>(inner: Default<T>): Default<Ref<T>> {
	return { default: () => boxedCell(inner.default()) };
}

/** `Error` of a box that is a cell, by `inner`'s of its value. */
export function CellError(inner: ErrorRecord): ErrorRecord {
	const value = (boxed: unknown): unknown => (isRef(boxed) ? boxed.v : boxed);
	return {
		source: (boxed) => inner.source(value(boxed)),
		description: (boxed) => inner.description(value(boxed)),
		cause: (boxed) => inner.cause(value(boxed)),
	};
}

/**
 * `Box::from_raw` of a box that is a cell: the cell the pointer lies in, which is what the box's
 * value lent as `Box::into_raw` made it (`boxLent`).
 */
export function boxFromRaw<T>(pointer: T | Ref<T>): Ref<T>;
export function boxFromRaw(pointer: object): unknown {
	// Generic code is handed a pointer to an object as that object.
	if (isDyn(pointer)) return pointer;
	if (pointer instanceof SliceRef) return pointer.v;
	if (!isRef<unknown>(pointer)) return boxOfObject(pointer);
	const place = placeOfRef(pointer);
	return place?.offset === 0n && isCellOf(pointer, place.storage) ? place.storage : pointer;
}

/** Whether `storage`, where `pointer` lies, is a cell: the box whose value it lent. */
function isCellOf<T>(pointer: Ref<T>, storage: object): storage is Ref<T> {
	return storage !== pointer && isRef<unknown>(storage);
}
