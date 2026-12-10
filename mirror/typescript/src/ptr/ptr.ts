import type { Ordering } from "../cmp/cmp.ts";
import { EQUAL, GREATER, LESS } from "../cmp/ordering.ts";
import type { Formatter } from "../fmt/fmt.ts";
import { pointer } from "../fmt/pointer.ts";
import type { Hasher } from "../hash/hash.ts";
import { address as objectAddress, Placed } from "../lang/address.ts";
import type { Dyn } from "../lang/dyn.ts";
import type { Location } from "../lang/location.ts";
import { panicNounwind } from "../lang/panic.ts";
import { deref, type Ref, ref } from "../lang/ref.ts";
import type { Clone, Debug, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import type { Rc } from "../rc/rc.ts";
import type { RustLayout } from "../slice/sort/rust-layout.ts";

/**
 * A raw pointer is the reference it was made of, or null. One to a trait object is that object,
 * its data and its vtable; one to anything else is what it points at.
 */
export type Thin = unknown;

/**
 * The address of what a thin pointer points at, 0 for null. Only an object has one: the back end
 * refuses the address of a value the program holds by value, and a pointer erased to `*const ()`
 * is made only of one to an object. A value an island keeps is at the island's address of it.
 */
export function address(target: Thin): bigint {
	if (target === null) return 0n;
	if (target instanceof Placed) return target.address;
	if (typeof target === "object" || typeof target === "function") return objectAddress(target);
	throw new Error("rydshift: the address of a value held by value, which has none");
}

/** The same address in programs configured to represent pointer-sized integers as numbers. */
export function addressNumber(target: Thin): number {
	return Number(address(target));
}

/** The address of a trait object's data, 0 for null. */
export function dynAddress(target: Dyn<unknown> | null): bigint {
	return target === null ? 0n : address(target.data);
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
export function dynData(target: Dyn<unknown> | null): Thin {
	return target === null ? null : target.data;
}

/** `<*const T>::as_ref`: the reference a pointer is, unless it is null. */
export function asRef<T>(target: T | null): Option<T> {
	return target === null ? null : some(target);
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
	return shared.value;
}

/** `into_raw` of an `Rc` of a trait object, which is that object with the `Rc` as its data. */
export function dynIntoRaw<Vtable>(shared: Dyn<Vtable, Rc<unknown>>): Dyn<Vtable> {
	return { data: shared.data.value, layout: shared.layout, vtable: shared.vtable };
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

function ordered(left: bigint, right: bigint): Ordering {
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
	fmt: (target: Thin, formatter: Formatter) => pointer(formatter, address(target)),
};

const DYN_POINTER: Debug<Dyn<unknown> | null> = {
	fmt: (target: Dyn<unknown> | null, formatter: Formatter) => pointer(formatter, dynAddress(target)),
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

/** `fmt::Pointer` and `Debug` of a pointer to a trait object: the address of its data. */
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
