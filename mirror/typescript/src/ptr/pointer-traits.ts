import type { Ordering } from "../cmp/cmp.ts";
import { EQUAL } from "../cmp/ordering.ts";
import type { Formatter } from "../fmt/fmt.ts";
import { lengthPointer, objectPointer, pointer } from "../fmt/pointer.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Dyn } from "../lang/dyn.ts";
import type { Clone, Debug, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import type { Rc } from "../rc/rc.ts";
import { utf8Length } from "../str/utf8.ts";
import { address, counted, dynAddress, dynEq, eq, extent, isObject, ordered, type Thin, vtableAddress } from "./ptr.ts";

/** Thin pointers in Rust's order: by address, then by metadata. */
function thinOrdered(left: Thin, right: Thin): Ordering {
	const at = ordered(address(left), address(right));
	return at === EQUAL ? ordered(extent(left) ?? 0n, extent(right) ?? 0n) : at;
}

function dynOrdered(left: Dyn<unknown> | null, right: Dyn<unknown> | null): Ordering {
	const data = ordered(dynAddress(left), dynAddress(right));
	return data === EQUAL ? ordered(vtableAddress(left), vtableAddress(right)) : data;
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
