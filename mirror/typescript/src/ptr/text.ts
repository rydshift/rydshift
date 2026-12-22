// The records of pointers to text, whose metadata is its length in UTF-8 bytes: what `fmt::Pointer`
// prints beside the address, and what equality, order and hashing read after it.
import type { Ordering } from "../cmp/cmp.ts";
import { EQUAL } from "../cmp/ordering.ts";
import { lengthPointer } from "../fmt/pointer.ts";
import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import { isRef } from "../lang/ref.ts";
import type { Debug, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import { utf8Length } from "../str/utf8.ts";
import { address, extent, ordered, type Thin } from "./ptr.ts";

/** The length of the text `target` points at: a raw pointer's own, or that of the text a `Ref` reads. */
function textLength(target: Thin): bigint {
	const metadata = extent(target);
	if (metadata !== undefined) return metadata;
	return isRef(target) && typeof target.v === "string" ? BigInt(utf8Length(target.v)) : 0n;
}

/** Pointers to text in Rust's order: by address, then by length. */
function textOrdered(left: Thin, right: Thin): Ordering {
	const at = ordered(address(left), address(right));
	return at === EQUAL ? ordered(textLength(left), textLength(right)) : at;
}

/** `ptr::eq` of pointers to text: the same address, and the same length. */
export function textEq(left: Thin, right: Thin): boolean {
	return address(left) === address(right) && textLength(left) === textLength(right);
}

const TEXT_POINTER: Debug<Thin> = {
	fmt: (target: Thin, formatter: Formatter) => lengthPointer(formatter, address(target), textLength(target)),
};

const TEXT_PARTIAL_EQ: PartialEq<Thin> = { isEq: true, eq: textEq };

// An `Ord` hands no `max`, `min` or `clamp`, which would give back the pointer type.
const TEXT_ORD: Ord<never> = { cmp: textOrdered };

const TEXT_PARTIAL_ORD: PartialOrd<Thin> = { partialCmp: textOrdered };

const TEXT_HASH: Hash<Thin> = {
	hash: (target: Thin, state: Hasher) => {
		state.writeUsize(address(target));
		return state.writeUsize(textLength(target));
	},
};

/** `fmt::Pointer` and `Debug` of a pointer to text, and `fmt::Pointer` of a reference to it. */
export function StrPointer<T>(): Debug<T> {
	return TEXT_POINTER;
}

export function StrPartialEq<T>(): PartialEq<T> {
	return TEXT_PARTIAL_EQ;
}

export function StrOrd<T>(): Ord<T> {
	return TEXT_ORD;
}

export function StrPartialOrd<T>(): PartialOrd<T> {
	return TEXT_PARTIAL_ORD;
}

/** A pointer to text hashes its address, then its length, each as `write_usize`. */
export function StrHash<T>(): Hash<T> {
	return TEXT_HASH;
}
