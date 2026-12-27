import { standingFor } from "../lang/closure.ts";
import type { Ordering } from "../cmp/cmp.ts";
import { EQUAL, GREATER, LESS } from "../cmp/ordering.ts";
import { address as objectAddress, layElements, PlaceAddress, Placed, placeElements, placePart, reserved, rowAddress, viewing } from "../lang/address.ts";
import { type Dyn, isDyn } from "../lang/dyn.ts";
import type { Location } from "../lang/location.ts";
import { panicNounwind } from "../lang/panic.ts";
import { deref, isRef, PlacedRef, placeOfRef, type Ref, ref, UnplacedRef } from "../lang/ref.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { type Allocation, originOf, Rc, unsizedAllocation } from "../rc/rc.ts";
import type { RustLayout } from "../slice/sort/rust-layout.ts";
import { SliceMut } from "../vec/slice-mut.ts";

/**
 * A raw pointer is the reference it was made of, or null. One to a trait object is that object,
 * its data and its vtable; one to anything else is what it points at.
 */
export type Thin = unknown;

/**
 * The address of what a thin pointer points at, 0 for null: an object's own, the island's of a
 * value an island keeps, and where the place lies of a value the program holds by value, which
 * the reference the pointer is keeps.
 */
export function address(target: Thin): bigint {
	if (target === null) return 0n;
	if (target instanceof Placed) return target.address;
	const placed = placeOfRef(target);
	if (placed !== undefined) return placed.address;
	if (typeof target === "object" || typeof target === "function") return objectAddress(target);
	throw new Error("rydshift: the address of a value held by value, which has none");
}

/** The same address in programs configured to represent pointer-sized integers as numbers. */
export function addressNumber(target: Thin): number {
	return Number(address(target));
}

/** The address of a trait object's data, 0 for null: where it lies, where it was made of a place. */
export function dynAddress(target: Dyn<unknown> | null): bigint {
	if (target === null) return 0n;
	return target.place === undefined ? address(target.data) : target.place.address;
}

/**
 * `values`, whose elements are `size` bytes each, so a reference to one of them lies where Rust's
 * does: at `lying`, the storage of the variable that holds the array, or else among the elements
 * the array keeps. A mutable view's elements are its array's.
 */
export function laidOut<V extends readonly unknown[] | SliceMut<unknown>>(
	values: V, size: bigint, align: bigint, lying?: PlaceAddress,
): V {
	layElements(values instanceof SliceMut ? values.array : values, size, align, lying);
	return values;
}

/**
 * `values`, whose elements are objects of `size` bytes each, each of which the getter it is handed
 * to gives where it lies in the row: at `lying`, the storage of the variable that holds the array,
 * or else among the elements the array keeps.
 */
export function placedRow<V extends readonly unknown[] | SliceMut<unknown>>(
	values: V, size: bigint, align: bigint, lying?: PlaceAddress,
): V {
	const array = elementsOf(values);
	layElements(array, size, align, lying);
	placeElements(array, rowAddress(array, size, align), size);
	return values;
}

/**
 * `value`, borrowed as the part of another at `place`: an object lies there, and a pointer to it
 * has that place's address.
 */
export function placedPart<T>(value: T, place: PlaceAddress): T {
	if (typeof value === "object" && value !== null) placePart(value, place);
	return value;
}

/** The array that holds the elements of `values`: its own, or the one a mutable view is of. */
function elementsOf(values: readonly unknown[] | SliceMut<unknown>): readonly unknown[] {
	return values instanceof SliceMut ? values.array : values;
}

/** The storage of a variable of `size` bytes that a pointer is made of a place of. */
export function storage(size: bigint): PlaceAddress {
	const held = {};
	reserved(held, size);
	return new PlaceAddress(held, 0n);
}

/**
 * Where a variable that holds `object`, of `size` bytes, lies: in the object, which a reference to
 * the variable's value has the address of.
 */
export function objectPlace(object: object, size: bigint): PlaceAddress {
	reserved(object, size);
	return new PlaceAddress(object, 0n);
}

/** Where the part `offset` bytes into the place at `place` lies. */
export function at(place: PlaceAddress, offset: bigint): PlaceAddress;
export function at(place: PlaceAddress | undefined, offset: bigint): PlaceAddress | undefined;
export function at(place: PlaceAddress | undefined, offset: bigint): PlaceAddress | undefined {
	return place === undefined ? undefined : place.at(offset);
}

/** The reference `pointer` to a place held by value, which lies at `place`, where that is known. */
export function placed<T>(pointer: Ref<T>, place: PlaceAddress | undefined): Ref<T> {
	return place === undefined ? pointer : new PlacedRef(pointer, place);
}

/**
 * The pointer `pointer` of generic code, at `place`: an object lies in itself, and a value held by
 * value, which a shared reference is a copy of, lies where its place does, where that is known.
 */
export function placedGeneric<T>(pointer: T | Ref<T>, place: PlaceAddress | undefined): T | Ref<T> {
	if (isRef(pointer)) return place === undefined ? pointer : new PlacedRef(pointer, place);
	if (place === undefined || typeof pointer === "object" || typeof pointer === "function") return pointer;
	return new PlacedRef(fixed(pointer), place);
}

/** Where the place `pointer` points at lies, if it was made where it does. */
export function placeAddress(pointer: unknown): PlaceAddress | undefined {
	return placeOfRef(pointer);
}

/**
 * Where the place the addressed reference `pointer` was made of lies. The back end hands only a
 * reference it made of a place it names, and refuses a crate that reads the address of any other.
 */
export function placeOf<T>(pointer: Ref<T>): PlaceAddress {
	const placed = placeOfRef(pointer);
	if (placed !== undefined) return placed;
	throw new Error("rydshift: the address of a reference made of no place the back end names");
}

/** What each function a crate made a value of is called as, by how it is adapted. */
const adaptedFunctions = new WeakMap<object, Map<string, (...handed: unknown[]) => unknown>>();

/**
 * `called`, a function of the crate, as code that hands addressed references as their `Ref`s or as
 * their values calls it: those at `valued` it takes as values, which are read through, and those at
 * `refs` as `Ref`s, which a value is made one of; where `returns`, the value it gives is made a
 * `Ref`. One function for each, as a function's value is one.
 */
export function adapted(
	called: (...handed: never[]) => unknown,
	valued: readonly number[],
	refs: readonly number[],
	returns: boolean,
): (...handed: unknown[]) => unknown {
	const adaptations = adaptedFunctions.get(called) ?? new Map<string, (...handed: unknown[]) => unknown>();
	adaptedFunctions.set(called, adaptations);
	const adaptation = `${valued.join(",")};${refs.join(",")};${returns}`;
	const known = adaptations.get(adaptation);
	if (known !== undefined) return known;
	const made = (...handed: unknown[]): unknown => {
		const given = handed.map((value, position) => {
			if (valued.includes(position)) return deref(value);
			return refs.includes(position) ? kept(value) : value;
		});
		const result: unknown = Reflect.apply(called, undefined, given);
		return returns ? fixed(result) : result;
	};
	adaptations.set(adaptation, made);
	return standingFor(made, called);
}

/** `called`, which takes each reference as its `Ref` or as the value, for code that hands it values. */
export function takesEither(called: (...handed: never[]) => unknown): (...handed: unknown[]) => unknown;
export function takesEither(called: unknown): unknown {
	return called;
}

/**
 * The reference to `value`, a value of a type parameter's, that lies at `place`, where it has one: an
 * object as itself, which lies there, and any other value as the `Ref` of its place.
 */
export function placedValueGeneric<T>(value: T, place?: PlaceAddress): T | Ref<T> {
	if (typeof value === "function") return value;
	if (typeof value === "object" && value !== null && !isRef(value)) {
		return place === undefined ? value : placedPart(value, place);
	}
	const reference = fixed(value);
	return place === undefined ? reference : new PlacedRef(reference, place);
}

/** `value`, the part of a type parameter's that lies at `place`: an object lies there itself. */
export function placedGenericPart<T>(value: T | Ref<T>, place: PlaceAddress): T | Ref<T> {
	if (isRef(value)) return new PlacedRef(value, place);
	return typeof value === "object" && value !== null ? placedPart(value, place) : new PlacedRef(fixed(value), place);
}

/** The trait object `object`, made of a place that lies at `place`. */
export function dynPlaced<D extends Dyn<unknown>>(object: D, place: PlaceAddress | undefined): D {
	object.place = place;
	return object;
}

/** The allocation each value `into_raw` gave a pointer to lies in, by what the pointer keeps. */
const given = new WeakMap<object, Allocation<unknown>>();

/** Whether a pointer to `value` is that object, rather than the place a value lies at. */
export function isObject(value: unknown): value is object {
	return (typeof value === "object" && value !== null) || typeof value === "function";
}

/** Where the value of a counted pointer lies: in its allocation, which its clones share. */
export function counted(shared: Rc<unknown>): PlaceAddress {
	const allocation = originOf(shared.allocation);
	given.set(allocation, allocation);
	return new PlaceAddress(allocation, 0n);
}

/** Whether `allocation` is the one that holds `value`. */
function holds<T>(allocation: Allocation<unknown>, value: T): allocation is Allocation<T> {
	return Object.is(allocation.value, value);
}

/** The allocation `value`, which a pointer that keeps `kept` points at, was given of. */
function allocationOf<T>(kept: unknown, value: T): Allocation<T> {
	const allocation = isObject(kept) ? given.get(kept) : undefined;
	if (allocation === undefined || !holds(allocation, value)) {
		throw new Error("rydshift: `from_raw` of a pointer `into_raw` gave none of");
	}
	return allocation;
}

/** The same address in programs configured to represent pointer-sized integers as numbers. */
export function dynAddressNumber(target: Dyn<unknown> | null): number {
	return Number(dynAddress(target));
}

/** The address of a trait object's vtable, which its pointer carries beside its data. */
export function vtableAddress(target: Dyn<unknown> | null): bigint {
	return target === null ? 0n : address(target.vtable);
}

/** The data a pointer to a trait object points at, as a thin pointer: `ptr as *const T`. */
export function dynData(target: unknown): Thin {
	if (target === null) return null;
	if (!isDyn(target)) return target;
	if (target.place === undefined) return target.data;
	// Data held by value lies where the object was made of it.
	const data = target.data;
	return new PlacedRef(isRef(data) ? data : fixed(data), target.place);
}

/**
 * `object as *mut Outer`, a pointer to a trait object made one to `made`, a struct that holds the
 * object in its last field beside fields that take no bytes: which lies where the object's data
 * does.
 */
export function wrapping<Outer extends object>(made: Outer, object: Dyn<unknown>): Outer {
	const data = object.data;
	if (object.place !== undefined) placePart(made, object.place);
	else if ((typeof data === "object" && data !== null) || typeof data === "function") viewing(made, data);
	return made;
}

/**
 * `text as *mut Outer`, a pointer to text made one to `made`, a struct that holds the text in its
 * last field beside fields that take no bytes, `path` the key of that field in each struct on the
 * way: the field reads and writes the text where it lies, and the struct lies where the text
 * does.
 */
export function wrappingText<Outer extends object>(made: Outer, text: Ref<string>, path: readonly string[]): Outer {
	let holder: object = made;
	for (const key of path.slice(0, -1)) {
		const next: unknown = Reflect.get(holder, key);
		if (typeof next !== "object" || next === null) throw new Error(`rydshift: no struct at \`${key}\` on the way to the text`);
		holder = next;
	}
	const last = path.at(-1);
	if (last === undefined) throw new Error("rydshift: text wrapped in no struct");
	Object.defineProperty(holder, last, {
		configurable: true,
		enumerable: true,
		get: (): string => text.v,
		set: (value: string) => {
			text.v = value;
		},
	});
	const place = placeOfRef(text);
	if (place !== undefined) placePart(made, place);
	else viewing(made, text);
	return made;
}

/** `<*const T>::as_ref`: the reference a pointer is, unless it is null. */
export function asRef<T>(target: T | null): Option<T> {
	return target === null ? null : some(target);
}

/** A reference generic code or the runtime hands as the value or as the `Ref` of its place. */
export function kept<T>(handed: T | Ref<T>): Ref<T> {
	return isRef(handed) ? handed : fixed(handed);
}

/** The same of a type parameter's value: an object, handed as itself, lies in itself. */
export function keptGeneric<T>(handed: T | Ref<T>): T | Ref<T> {
	return isRef(handed) ? handed : placedValueGeneric(handed);
}

/**
 * A pointer to a value held by value that no place a later write reaches holds: one made of a
 * shared reference, or of a place Rust never writes. Writing through it is undefined in Rust.
 */
export function fixed<T>(value: T): Ref<T> {
	return ref(
		() => value,
		() => {
			throw new Error("rydshift: a write through a pointer made of a shared reference, or of a place Rust never writes, whose behavior Rust does not define");
		},
	);
}

/**
 * The reference to `value` inside what another crate gives, which holds it as the value and says
 * nothing of where it lies: reading that throws.
 */
export function unplaced<T>(value: T): Ref<T> {
	return new UnplacedRef(fixed(value));
}

/** `<*const T>::as_ref` of a pointer to a value held by value: the value it reads, unless null. */
export function asRefValue<T>(target: Ref<T> | null): Option<T> {
	return target === null ? null : some(target.v);
}

/** `as_ref` of a pointer to a value of generic code's, which may be held as its place. */
export function asRefDeref<T>(target: T | Ref<T> | null): Option<T> {
	return target === null ? null : some(deref(target));
}

/** `Rc::into_raw` and `Arc::into_raw`: a pointer to the value, whose count is left as it is. */
export function intoRaw<T>(shared: Rc<T>): T {
	const value = shared.value;
	if (isObject(value)) given.set(value, shared.allocation);
	return value;
}

/** `into_raw` of generic code's `Rc`, whose value may be held by value, in its allocation. */
export function intoRawGeneric<T>(shared: Rc<T>): T | Ref<T> {
	return placedGeneric(intoRaw(shared), counted(shared));
}

/** `into_raw` of an `Rc` of a trait object, which is that object. */
export function dynIntoRaw<Vtable>(shared: Rc<Dyn<Vtable>>): Dyn<Vtable> {
	const pointer = intoRaw(shared);
	const data = pointer.data;
	if (!isObject(data)) return dynPlaced(pointer, counted(shared));
	given.set(data, originOf(shared.allocation));
	return pointer;
}

/** `Rc::from_raw` and `Arc::from_raw`: the reference `into_raw` gave `pointer` for. */
export function fromRaw<T>(pointer: T | Ref<T> | null): Rc<T> {
	if (pointer === null) throw new Error("rydshift: `from_raw` of a null pointer");
	const kept = pointer instanceof PlacedRef ? pointer.place.storage : pointer;
	return new Rc(allocationOf(kept, deref(pointer)));
}

/** `from_raw` of a pointer to a trait object. */
export function dynFromRaw<Vtable>(pointer: Dyn<Vtable> | null): Rc<Dyn<Vtable>> {
	if (pointer === null) throw new Error("rydshift: `from_raw` of a null pointer");
	const allocation = allocationOf(pointer.place?.storage ?? pointer.data, pointer.data);
	return new Rc(unsizedAllocation(allocation, () => pointer));
}

/** `&*pointer`, which Rust's checks of undefined behavior refuse null, at `location`. */
export function referenced<T>(pointer: T | null, location: Location): T {
	if (pointer === null) return panicNounwind("null reference produced", location);
	return pointer;
}

/** `*pointer` of a pointee not zero-sized, which those checks refuse null. */
export function dereferenced<T>(pointer: T | null, location: Location): T {
	if (pointer === null) return panicNounwind("null pointer dereference occurred", location);
	return pointer;
}

/** `*pointer` of a pointee laid out as `layout`, which those checks refuse null unless it is zero-sized. */
export function dereferencedSized<T>(pointer: T | null, layout: Pick<RustLayout, "size">, location: Location): T | null {
	if (pointer === null && Number(layout.size) !== 0) {
		return panicNounwind("null pointer dereference occurred", location);
	}
	return pointer;
}

export function ordered(left: bigint, right: bigint): Ordering {
	return left < right ? LESS : left > right ? GREATER : EQUAL;
}

/**
 * The metadata of a pointer to a value an island keeps whose size only the pointer knows, which
 * Rust compares, orders and hashes after the address.
 */
export function extent(target: Thin): bigint | undefined {
	return target instanceof Placed ? target.extent : undefined;
}

/** `ptr::eq` of thin pointers: the same address, and the same metadata. */
export function eq(left: Thin, right: Thin): boolean {
	return address(left) === address(right) && extent(left) === extent(right);
}

/** `ptr::eq` of pointers to trait objects: the same data, through the same vtable. */
export function dynEq(left: Dyn<unknown> | null, right: Dyn<unknown> | null): boolean {
	return dynAddress(left) === dynAddress(right) && vtableAddress(left) === vtableAddress(right);
}

/** `ptr::addr_eq` of pointers to trait objects: the same data, whatever the vtable. */
export function dynAddrEq(left: Dyn<unknown> | null, right: Dyn<unknown> | null): boolean {
	return dynAddress(left) === dynAddress(right);
}
