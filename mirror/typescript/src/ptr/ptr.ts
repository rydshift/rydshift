import type { Ordering } from "../cmp/cmp.ts";
import { EQUAL, GREATER, LESS } from "../cmp/ordering.ts";
import type { Formatter } from "../fmt/fmt.ts";
import { lengthPointer, objectPointer, pointer } from "../fmt/pointer.ts";
import type { Hasher } from "../hash/hash.ts";
import { address as objectAddress, layElements, PlaceAddress, Placed, placeElements, placePart, reserved, rowAddress } from "../lang/address.ts";
import { type Dyn, isDyn } from "../lang/dyn.ts";
import type { Location } from "../lang/location.ts";
import { panicNounwind } from "../lang/panic.ts";
import { deref, isRef, PlacedRef, placeOfRef, type Ref, ref } from "../lang/ref.ts";
import type { Clone, Debug, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { type Allocation, originOf, Rc, unsizedAllocation } from "../rc/rc.ts";
import type { RustLayout } from "../slice/sort/rust-layout.ts";
import { utf8Length } from "../str/utf8.ts";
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
	if (lying !== undefined) layElements(array, size, align, lying);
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

/** The reference `pointer` to a place held by value, which lies at `place`. */
export function placed<T>(pointer: Ref<T>, place: PlaceAddress): Ref<T> {
	return new PlacedRef(pointer, place);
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
	return made;
}

/** The trait object `object`, made of a place that lies at `place`. */
export function dynPlaced<D extends Dyn<unknown>>(object: D, place: PlaceAddress | undefined): D {
	object.place = place;
	return object;
}

/** The allocation each value `into_raw` gave a pointer to lies in, by what the pointer keeps. */
const given = new WeakMap<object, Allocation<unknown>>();

/** Whether a pointer to `value` is that object, rather than the place a value lies at. */
function isObject(value: unknown): value is object {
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
function vtableAddress(target: Dyn<unknown> | null): bigint {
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

/** `<*const T>::as_ref`: the reference a pointer is, unless it is null. */
export function asRef<T>(target: T | null): Option<T> {
	return target === null ? null : some(target);
}

/**
 * A pointer to a value held by value that no place a later write reaches holds: one made of a
 * shared reference, or of a place Rust never writes. Writing through it is undefined in Rust.
 */
/** A part a placed getter gives as the reference to its place, where the program keeps that. */
export function keptPart<T>(reference: Ref<T>): Ref<T> {
	return reference;
}

/**
 * A part a placed getter gives as the object it refers to, which lies where its `Ref` is placed:
 * the program reads the addresses of references to it.
 */
export function objectPart<T>(reference: Ref<T>): T {
	const value = reference.v;
	const place = placeOfRef(reference);
	if (typeof value === "object" && value !== null && place !== undefined) placePart(value, place);
	return value;
}

/** A part a placed getter gives as the value it refers to, where the program reads no place of it. */
export function valuePart<T>(reference: Ref<T>): T {
	return reference.v;
}

/** A reference generic code or the runtime hands as the value or as the `Ref` of its place. */
export function kept<T>(handed: T | Ref<T>): Ref<T> {
	return isRef(handed) ? handed : fixed(handed);
}

export function fixed<T>(value: T): Ref<T> {
	return ref(
		() => value,
		() => {
			throw new Error("rydshift: a write through a pointer made of a shared reference, or of a place Rust never writes, whose behavior Rust does not define");
		},
	);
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

function dynOrdered(left: Dyn<unknown> | null, right: Dyn<unknown> | null): Ordering {
	const data = ordered(dynAddress(left), dynAddress(right));
	return data === EQUAL ? ordered(vtableAddress(left), vtableAddress(right)) : data;
}

/**
 * The metadata of a pointer to a value an island keeps whose size only the pointer knows, which
 * Rust compares, orders and hashes after the address.
 */
function extent(target: Thin): bigint | undefined {
	return target instanceof Placed ? target.extent : undefined;
}

/** `ptr::eq` of thin pointers: the same address, and the same metadata. */
export function eq(left: Thin, right: Thin): boolean {
	return address(left) === address(right) && extent(left) === extent(right);
}

/** Thin pointers in Rust's order: by address, then by metadata. */
function thinOrdered(left: Thin, right: Thin): Ordering {
	const at = ordered(address(left), address(right));
	return at === EQUAL ? ordered(extent(left) ?? 0n, extent(right) ?? 0n) : at;
}

/** `ptr::eq` of pointers to trait objects: the same data, through the same vtable. */
export function dynEq(left: Dyn<unknown> | null, right: Dyn<unknown> | null): boolean {
	return dynAddress(left) === dynAddress(right) && vtableAddress(left) === vtableAddress(right);
}

/** `ptr::addr_eq` of pointers to trait objects: the same data, whatever the vtable. */
export function dynAddrEq(left: Dyn<unknown> | null, right: Dyn<unknown> | null): boolean {
	return dynAddress(left) === dynAddress(right);
}

// Each record is one value for every pointer, handed as a record of the pointer type `T` the
// generated code names, so what it is handed to is of `T` and not of every value.

const THIN_POINTER: Debug<Thin> = {
	fmt: (target: Thin, formatter: Formatter) => {
		const metadata = extent(target);
		return metadata === undefined ? pointer(formatter, address(target)) : lengthPointer(formatter, address(target), metadata);
	},
};

const DYN_POINTER: Debug<Dyn<unknown> | null> = {
	fmt: (target: Dyn<unknown> | null, formatter: Formatter) => objectPointer(formatter, dynAddress(target), vtableAddress(target)),
};

/** Where the value of a counted pointer lies: an object in itself, as `into_raw` points at it. */
export function countedAddress(shared: Rc<unknown>): bigint {
	return isObject(shared.value) ? address(shared.value) : counted(shared).address;
}

const COUNTED_POINTER: Debug<Rc<unknown>> = {
	fmt: (shared: Rc<unknown>, formatter: Formatter) => pointer(formatter, countedAddress(shared)),
};

const COUNTED_DYN_POINTER: Debug<Rc<Dyn<unknown>>> = {
	fmt: (shared: Rc<Dyn<unknown>>, formatter: Formatter) => {
		const { data } = shared.value;
		return objectPointer(formatter, isObject(data) ? address(data) : counted(shared).address, vtableAddress(shared.value));
	},
};

const COUNTED_SLICE_POINTER: Debug<Rc<{ readonly length: number }>> = {
	fmt: (shared: Rc<{ readonly length: number }>, formatter: Formatter) => lengthPointer(formatter, countedAddress(shared), BigInt(shared.value.length)),
};

const COUNTED_STR_POINTER: Debug<Rc<string>> = {
	fmt: (shared: Rc<string>, formatter: Formatter) => lengthPointer(formatter, counted(shared).address, BigInt(utf8Length(shared.value))),
};

const THIN_PARTIAL_EQ: PartialEq<Thin> = { isEq: true, eq };

const DYN_PARTIAL_EQ: PartialEq<Dyn<unknown> | null> = { isEq: true, eq: dynEq };

// An `Ord` hands no `max`, `min` or `clamp`, which would give back the pointer type.
const THIN_ORD: Ord<never> = { cmp: thinOrdered };

const THIN_PARTIAL_ORD: PartialOrd<Thin> = { partialCmp: thinOrdered };

const DYN_ORD: Ord<never> = { cmp: dynOrdered };

const DYN_PARTIAL_ORD: PartialOrd<Dyn<unknown> | null> = { partialCmp: dynOrdered };

const THIN_HASH: Hash<Thin> = {
	hash: (target: Thin, state: Hasher) => {
		state.writeUsize(address(target));
		const metadata = extent(target);
		return metadata === undefined ? undefined : state.writeUsize(metadata);
	},
};

const DYN_HASH: Hash<Dyn<unknown> | null> = {
	hash: (target: Dyn<unknown> | null, state: Hasher) => {
		state.writeUsize(dynAddress(target));
		return state.writeUsize(vtableAddress(target));
	},
};

const POINTER_CLONE = { clone: <T>(target: T): T => target };

/** `fmt::Pointer` and `Debug` of a thin pointer, and `fmt::Pointer` of a reference. */
export function ThinPointer<T>(): Debug<T> {
	return THIN_POINTER;
}

/** `fmt::Pointer` of an `Rc` or an `Arc`: where the value lies, in the allocation its clones share. */
export function CountedPointer<T extends Rc<unknown>>(): Debug<T> {
	return COUNTED_POINTER;
}

/** `fmt::Pointer` of an `Rc` of a trait object. */
export function CountedDynPointer<T extends Rc<Dyn<unknown>>>(): Debug<T> {
	return COUNTED_DYN_POINTER;
}

/** `fmt::Pointer` of an `Rc` of a slice. */
export function CountedSlicePointer<T extends Rc<{ readonly length: number }>>(): Debug<T> {
	return COUNTED_SLICE_POINTER;
}

/** `fmt::Pointer` of an `Rc` of text. */
export function CountedStrPointer<T extends Rc<string>>(): Debug<T> {
	return COUNTED_STR_POINTER;
}

/** `fmt::Pointer` and `Debug` of a pointer to a trait object: the address of its data, and its vtable's. */
export function DynPointer<T extends Dyn<unknown> | null>(): Debug<T> {
	return DYN_POINTER;
}

export function ThinPartialEq<T>(): PartialEq<T> {
	return THIN_PARTIAL_EQ;
}

export function DynPartialEq<T extends Dyn<unknown> | null>(): PartialEq<T> {
	return DYN_PARTIAL_EQ;
}

export function ThinOrd<T>(): Ord<T> {
	return THIN_ORD;
}

export function ThinPartialOrd<T>(): PartialOrd<T> {
	return THIN_PARTIAL_ORD;
}

export function DynOrd<T extends Dyn<unknown> | null>(): Ord<T> {
	return DYN_ORD;
}

export function DynPartialOrd<T extends Dyn<unknown> | null>(): PartialOrd<T> {
	return DYN_PARTIAL_ORD;
}

/** A thin pointer hashes its address, as `write_usize`. */
export function ThinHash<T>(): Hash<T> {
	return THIN_HASH;
}

/** A pointer to a trait object hashes its data's address, then its vtable's. */
export function DynHash<T extends Dyn<unknown> | null>(): Hash<T> {
	return DYN_HASH;
}

/** A pointer is `Copy`: its copy is the same reference. */
export function PointerClone<T>(): Clone<T> {
	return POINTER_CLONE;
}
