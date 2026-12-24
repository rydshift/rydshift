import { hasElement } from "../vec/element.ts";
import { elementPlace, layElements, type PlaceAddress } from "./address.ts";
import { panic } from "./panic.ts";

/** Marks runtime `Ref` places, so generic code can tell a `Ref` from an object passed directly. */
export const REF_BRAND: unique symbol = Symbol("rydshift.ref");

export interface Ref<T> { v: T; readonly [REF_BRAND]?: true }

abstract class RuntimeRef<T> implements Ref<T> {
	get [REF_BRAND](): true { return true; }
	abstract get v(): T;
	abstract set v(value: T);
	/** Where the place the reference is of lies, where the runtime knows it. */
	get place(): PlaceAddress | undefined { return undefined; }
	/** Lays out the row of elements of `size` bytes the reference is of one of, where it is. */
	layOutRow(_size: bigint, _align: bigint): void {
		// A reference of no place the runtime knows has no row to lay out.
	}
}

class ClosureRef<T> extends RuntimeRef<T> {
	constructor(
		private readonly getValue: () => T,
		private readonly setValue: (value: T) => void,
	) { super(); }
	get v(): T { return this.getValue(); }
	set v(value: T) { this.setValue(value); }
}

class FieldRef<O, K extends keyof O> extends RuntimeRef<O[K]> {
	constructor(private readonly object: O, private readonly key: K) { super(); }
	get v(): O[K] { return this.object[this.key]; }
	set v(value: O[K]) { this.object[this.key] = value; }
}

class IndexRef<T> extends RuntimeRef<T> {
	constructor(private readonly array: T[], private readonly index: number) { super(); }
	get v(): T {
		const value = this.array[this.index];
		if (hasElement(this.array, this.index, value)) return value;
		return panic(`index out of bounds: the len is ${this.array.length} but the index is ${this.index}`);
	}
	set v(value: T) { this.array[this.index] = value; }
	override get place(): PlaceAddress | undefined { return elementPlace(this.array, this.index); }
	override layOutRow(size: bigint, align: bigint): void {
		if (elementPlace(this.array, 0) === undefined) layElements(this.array, size, align, undefined);
	}
}

/** `reference`, of an element of a vector or a slice of `size`-byte elements, which lie in a row. */
export function laidOutElement<T>(reference: Ref<T>, size: bigint, align: bigint): Ref<T> {
	if (reference instanceof RuntimeRef) reference.layOutRow(size, align);
	return reference;
}

/** A reference to a place the program holds by value, which keeps where the place lies. */
export class PlacedRef<T> extends RuntimeRef<T> {
	constructor(
		private readonly inner: Ref<T>,
		private readonly lying: PlaceAddress,
	) { super(); }
	get v(): T { return this.inner.v; }
	set v(value: T) { this.inner.v = value; }
	override get place(): PlaceAddress { return this.lying; }
}

/** The reference `inner`, whose place `lying` says where it lies once that is asked. */
export class LazilyPlacedRef<T> extends RuntimeRef<T> {
	constructor(
		private readonly inner: Ref<T>,
		private readonly lying: () => PlaceAddress,
	) { super(); }
	get v(): T { return this.inner.v; }
	set v(value: T) { this.inner.v = value; }
	override get place(): PlaceAddress { return this.lying(); }
}

/** The reference to what `inner` refers to, of a place no borrow named: reading where it lies throws. */
export class UnplacedRef<T> extends RuntimeRef<T> {
	constructor(private readonly inner: Ref<T>) { super(); }
	get v(): T { return this.inner.v; }
	set v(value: T) { this.inner.v = value; }
	override get place(): PlaceAddress {
		throw new Error("rydshift: the address of what a guard lends, which no borrow placed");
	}
}

/**
 * The reference to a slice, which lies where its first element does and not where the array that
 * keeps its elements does, so generic code keeps the reference and not the slice.
 */
export class SliceRef<T> extends PlacedRef<T> {}

/** Where the place `reference` is of lies, where the runtime knows it. */
export function placeOfRef<T>(reference: T | Ref<T>): PlaceAddress | undefined {
	return reference instanceof RuntimeRef ? reference.place : undefined;
}

class MappedRef<H, T extends H> extends RuntimeRef<T> {
	constructor(
		private readonly inner: Ref<H>,
		private readonly mapping: (value: H) => T,
	) { super(); }
	get v(): T { return this.mapping(this.inner.v); }
	set v(value: T) { this.inner.v = value; }
}

class CellRef<T> extends RuntimeRef<T> {
	constructor(private value: T) { super(); }
	get v(): T { return this.value; }
	set v(value: T) { this.value = value; }
}

/** The cell a box is where it has an address of its own, told apart from a reference to one. */
export class BoxCell<T> extends CellRef<T> {}

/** The cell a box of `value` is. */
export function boxedCell<T>(value: T): Ref<T> {
	return new BoxCell(value);
}

export function ref<T>(getValue: () => T, setValue: (value: T) => void): Ref<T> {
	return new ClosureRef(getValue, setValue);
}

export function isRef<T>(value: T | Ref<T>): value is Ref<T> {
	return typeof value === "object" && value !== null && REF_BRAND in value;
}

/** `*r` for `r: &mut T` with a generic `T`: the value behind a `Ref`, or the object itself. */
export function deref<T>(value: T | Ref<T>): T {
	return isRef(value) ? value.v : value;
}

/**
 * What a `&mut &mut T` lends as a `&mut T`: the place the outer borrow holds, or the borrow itself
 * where it is no place of a place.
 */
export function reborrowed<B>(borrow: B | Ref<B>): B;
export function reborrowed(borrow: unknown): unknown {
	if (!isRef(borrow)) return borrow;
	const held = borrow.v;
	return isRef(held) ? held : borrow;
}

/**
 * `value`, a `&mut` of an object that generic code may have made, as code that names the object
 * holds it: what the reference to its place holds, or the object itself. A guard is an object of
 * its own, whatever it lends.
 */
export function derefPlace<T>(value: T | Ref<T>): T {
	return isPlace(value) ? value.v : value;
}

/** Whether `value` is the reference object of a place, which a guard is not. */
function isPlace<T>(value: T | Ref<T>): value is Ref<T> {
	return value instanceof RuntimeRef;
}

/** `reference`, read as what `mapping` makes of the value its place holds, and written as it is. */
export function mappedRef<H, T extends H>(reference: Ref<H>, mapping: (value: H) => T): Ref<T> {
	return new MappedRef(reference, mapping);
}

/**
 * A `&mut` of what generic code steps or hashes into, an object unless it is a type that is the
 * name of its own state: the object itself, and the place of such a name.
 */
export function lent<T>(place: T | Ref<T>): T;
export function lent<T>(place: T | Ref<T>): T | Ref<T> {
	if (!isRef(place)) return place;
	const value = place.v;
	return isObject(value) ? value : place;
}

/** `lent` of the place of a field. */
export function lentField<O, K extends keyof O>(object: O, key: K): O[K];
export function lentField<O, K extends keyof O>(object: O, key: K): O[K] | Ref<O[K]> {
	const value = object[key];
	return isObject(value) ? value : new FieldRef(object, key);
}

/** What steps `value` by itself: `value`, or a place of its own for one that is no object. */
export function held<T>(value: T): T;
export function held<T>(value: T): T | Ref<T> {
	return isObject(value) ? value : new CellRef(value);
}

function isObject(value: unknown): boolean {
	return (typeof value === "object" && value !== null) || typeof value === "function";
}

/**
 * A `&mut T` returned by generic code to a caller whose `T` is value-like: generic code
 * borrows such places through a `Ref`, so anything else is a lowering bug.
 */
export function asRef<T>(value: T | Ref<T>): Ref<T> {
	return isRef(value) ? value : panic("rydshift: a mutable reference to a value-like type is not a Ref");
}

/** `*r = value` for `r: &mut T` with a generic `T`. */
export function assignThrough<T>(target: T | Ref<T>, value: T): undefined {
	if (isRef(target)) {
		target.v = value;
	} else if (typeof target === "object" && target !== null && typeof value === "object" && value !== null) {
		assignInPlace(target, value);
	} else {
		panic("rydshift: assignment through a reference to a value that is not an object or a Ref");
	}
}

export function fieldRef<O, K extends keyof O>(object: O, key: K): Ref<O[K]> {
	return new FieldRef(object, key);
}

export function indexRef<T>(array: T[], index: number): Ref<T> {
	if (!Number.isInteger(index) || index < 0 || index >= array.length) {
		panic(`index out of bounds: the len is ${array.length} but the index is ${index}`);
	}
	return new IndexRef(array, index);
}

export function indexRefUnchecked<T>(array: T[], index: number): Ref<T> {
	return new IndexRef(array, index);
}

export function cell<T>(value: T): Ref<T> {
	return new CellRef(value);
}

export function assignInPlace<T extends object>(target: T, source: T): undefined {
	if (target === source) return;
	for (const key of Reflect.ownKeys(target)) {
		if (!Object.hasOwn(source, key)) {
			if (!Reflect.deleteProperty(target, key) && key !== "length") {
				throw new Error(`cannot delete property ${String(key)} during in-place assignment`);
			}
		}
	}
	for (const key of Reflect.ownKeys(source)) {
		const descriptor = Reflect.getOwnPropertyDescriptor(source, key);
		if (descriptor === undefined) continue;
		if (
			"value" in descriptor &&
			descriptor.writable &&
			descriptor.enumerable &&
			descriptor.configurable
		) {
			const existing = Reflect.getOwnPropertyDescriptor(target, key);
			if (
				existing === undefined ||
				("value" in existing && existing.writable && existing.enumerable && existing.configurable)
			) {
				if (Reflect.set(target, key, descriptor.value)) continue;
			}
		}
		if (!Reflect.defineProperty(target, key, descriptor)) {
			throw new Error(`cannot define property ${String(key)} during in-place assignment`);
		}
	}
}
