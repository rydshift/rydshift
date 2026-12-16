// Boxes in a crate that reads their addresses: a box of a value held by value is a cell, which has
// an address of its own, and a box of a zero-sized value lies at its alignment, as Rust's does.
import { danglingAt, PlaceAddress } from "../lang/address.ts";
import type { ErrorRecord } from "../lang/dyn.ts";
import { cell, isRef, type Ref } from "../lang/ref.ts";
import type { Clone, Default } from "../lang/traits.ts";

/** `Box::new(value)` of a zero-sized object, which lies at `align`. */
export function danglingObject<T extends object>(value: T, align: bigint): T {
	danglingAt(value, align);
	return value;
}

/** `Box::new(value)` of a zero-sized value held by value: the cell the box is, at `align`. */
export function danglingCell<T>(value: T, align: bigint): Ref<T> {
	const made = cell(value);
	danglingAt(made, align);
	return made;
}

/** Where the value of the box `boxed`, a cell, lies: in the cell. */
export function boxPlace<T>(boxed: Ref<T>): PlaceAddress {
	return new PlaceAddress(boxed, 0n);
}

/** `Clone` of a box that is a cell, by `inner`'s of its value: a box of its own. */
export function CellClone<T>(inner: Clone<T>): Clone<Ref<T>> {
	return { clone: (boxed, at) => cell(inner.clone(boxed.v, at)) };
}

/** `Default` of a box that is a cell, by `inner`'s of its value. */
export function CellDefault<T>(inner: Default<T>): Default<Ref<T>> {
	return { default: () => cell(inner.default()) };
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
