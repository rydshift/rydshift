// What the records of `Index`, `Deref`, `AsRef` and `Borrow` lend generic code that reads the
// address of it: a part of what they are of, at the place it lies.
import type { Cow } from "../borrow/cow.ts";
import { force, type LazyCell } from "../cell/once.ts";
import { PlaceAddress } from "../lang/address.ts";
import { BoxCell, isRef, laidOutElement, type Ref } from "../lang/ref.ts";
import type { Rc } from "../rc/rc.ts";
import { placedText, type TextSource } from "../str/placed.ts";
import type { Slice } from "../vec/indexing.ts";
import { SliceMut } from "../vec/slice-mut.ts";
import { boxPlace } from "./boxes.ts";
import { genericPlace } from "./handed.ts";
import { objectPart } from "./parts.ts";
import { counted, fixed, kept, laidOut, objectPlace, placed } from "./ptr.ts";
import { placedSlice } from "./slices.ts";

/**
 * `lends`, by which a record says where what it lends lies. One of an impl whose part has no place
 * the runtime knows has none, and generic code that reads the address of that part throws.
 */
export function lentBy<Handed extends unknown[], Lent>(
	lends: ((...handed: Handed) => Lent) | undefined,
): (...handed: Handed) => Lent {
	if (lends !== undefined) return lends;
	throw new Error("rydshift: the address of what an impl lends generic code, which it gives no place of");
}

/** The record `record` of an impl, with the members of `lends`, which say where what it lends lies. */
export function lending<R extends object, L extends object>(record: R, lends: L): R & L {
	return { ...record, ...lends };
}

/** `values`, an array generic code holds, its elements laid out in the array itself. */
export function arrayRow<V extends unknown[]>(values: V, size: bigint, align: bigint): V {
	return laidOut(values, size, align, objectPlace(values, size * BigInt(values.length)));
}

/** All of `values`, an array generic code holds, as the slice that starts where the array does. */
export function arrayLent<V extends unknown[]>(values: V, size: bigint, align: bigint): Ref<V> {
	return placedSlice(arrayRow(values, size, align), size, align);
}

/**
 * What the reference `holder` refers to refers to: generic code keeps a reference to a reference as
 * the one it refers to where that is an object or keeps its place itself.
 */
export function referredLent<T>(holder: T | Ref<T> | Ref<Ref<T>>): Ref<T> {
	if (!isRef<T | Ref<T>>(holder)) return fixed(holder);
	const held = holder.v;
	return isRef<T>(held) ? held : placedAs(holder, held);
}

/** `value`, which `reference` refers to, where that lies. */
function placedAs<T>(reference: Ref<unknown>, value: T): Ref<T> {
	const place = genericPlace(reference);
	return place === undefined ? fixed(value) : placed(fixed(value), place);
}

/** What the box `boxed` holds, held by value, where the box, a cell, keeps it. */
export function boxLent<T>(boxed: Ref<T> | Ref<Ref<T>> | Ref<T | Ref<T>>): Ref<T>;
export function boxLent(boxed: Ref<unknown>): Ref<unknown> {
	// Generic code is handed a box of an unsized value as that, which is its own reference.
	if (!isRef<unknown>(boxed)) return boxed;
	const cell = boxCell(boxed);
	return placed(cell, boxPlace(cell));
}

/** The cell a box is, itself or behind the reference to where the program holds it. */
function boxCell(boxed: Ref<unknown>): Ref<unknown> {
	if (boxed instanceof BoxCell) return boxed;
	const held = boxed.v;
	return isRef(held) ? held : boxed;
}

/** What the counted pointer `shared` holds, in the allocation its clones share. */
export function countedLent<T>(shared: Rc<T>): Ref<T> {
	return placed(fixed(shared.value), counted(shared));
}

/** What the counted pointer `shared` holds, an object, which lies in the same. */
export function countedObject<T>(shared: Rc<T>): T {
	return objectPart(countedLent(shared));
}

/** The text the `Cow` `cow` borrows, or what it owns, where its buffer lies. */
export function cowText(cow: Cow<Ref<string>, TextSource | string>): Ref<string> {
	if (cow.tag === "Borrowed") return cow[0];
	return typeof cow[0] === "string" ? fixed(cow[0]) : placedText(cow[0]);
}

/** The slice the `Cow` `cow` borrows or owns, of elements of `size` bytes each at `align`. */
export function cowSlice<T>(cow: Cow<Slice<T>, T[]>, size: bigint, align: bigint): Ref<Slice<T>> {
	return placedSlice(cow[0], size, align);
}

/**
 * What the `Cow` that `holder`, a reference generic code keeps, refers to borrows, or what it owns,
 * `offset` bytes into it.
 */
export function cowLent<T>(cow: Cow<Ref<T>, T>, holder: unknown, offset: bigint): Ref<T> {
	if (cow.tag === "Borrowed") return cow[0];
	const place = genericPlace(holder);
	return place === undefined ? fixed(cow[0]) : placed(fixed(cow[0]), place.at(offset));
}

/**
 * What the `Cow` `cow` of generic code, which `holder` refers to, lends: what it borrows as it was
 * handed it, or what the value it owns, `offset` bytes into it, lends by the `Borrow` of `owned`.
 */
export function cowKept<B, O>(
	cow: Cow<B | Ref<B>, O>,
	holder: unknown,
	offset: bigint,
	owned: { readonly owned_0: { borrowLent?(value: O | Ref<O>): Ref<B> } },
): Ref<B> {
	if (cow.tag === "Borrowed") return kept(cow[0]);
	const place = genericPlace(holder);
	const lends = owned.owned_0;
	return lentBy(lends.borrowLent?.bind(lends))(place === undefined ? fixed(cow[0]) : placed(fixed(cow[0]), place.at(offset)));
}

/** The value the lazy cell or lock `lazy` makes, `offset` bytes into it, as Rust lays it out. */
export function lazyLent<T>(lazy: LazyCell<T>, offset: bigint): Ref<T> {
	return placed(fixed(force(lazy)), new PlaceAddress(lazy, offset));
}

/** The same, an object. */
export function lazyObject<T>(lazy: LazyCell<T>, offset: bigint): T {
	return objectPart(lazyLent(lazy, offset));
}

/**
 * `reached`, what a `SliceIndex` record lends of a row of elements of `size` bytes each at `align`
 * laid out as `placedRow` lays it, where it lies: a run of the row, the place of an element, or an
 * element that is an object.
 */
export function indexedLent<T>(reached: T | Ref<T>, size: bigint, align: bigint): Ref<T>;
export function indexedLent(reached: unknown, size: bigint, align: bigint): Ref<unknown> {
	if (reached instanceof SliceMut) return placedSlice(reached, size, align);
	if (isRef(reached)) return laidOutElement(reached, size, align);
	return firstPart(reached, reached);
}

/** `part`, which starts where `holder`, a reference generic code keeps, refers to. */
export function firstPart<T>(part: T, holder: unknown): Ref<T> {
	const made = fixed(part);
	const place = genericPlace(holder);
	return place === undefined ? made : placed(made, place);
}
