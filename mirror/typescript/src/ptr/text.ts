// The records of pointers to text, whose metadata is its length in UTF-8 bytes: what `fmt::Pointer`
// prints beside the address, and what equality, order and hashing read after it.
import type { Ordering } from "../cmp/cmp.ts";
import { EQUAL } from "../cmp/ordering.ts";
import { lengthPointer } from "../fmt/pointer.ts";
import type { Formatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import { fixedPlace } from "../lang/address.ts";
import { isRef, LazilyPlacedRef, type Ref, ref } from "../lang/ref.ts";
import type { Debug, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import { utf8Bytes, utf8Length } from "../str/utf8.ts";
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

/**
 * `as_ptr` and `as_mut_ptr` of text, handed the pointer to it: the reference to its first byte,
 * which lies where the text does. A byte written through it is written to the text, which Rust
 * keeps valid UTF-8.
 */
export function textFirstByte(text: Ref<string> | null): Ref<number> | null {
	if (text === null) return null;
	const byte = ref(
		() => firstByte(text.v),
		(written: number) => {
			text.v = withFirstByte(text.v, written);
		},
	);
	return new LazilyPlacedRef(byte, () => fixedPlace(address(text)));
}

/** The first byte of `value`'s UTF-8, that of its first character's encoding. */
function firstByte(value: string): number {
	const point = value.codePointAt(0);
	if (point === undefined) throw new Error(NO_BYTE);
	if (point < 0x80) return point;
	if (point < 0x800) return 0xc0 | (point >> 6);
	if (point < 0x10000) return 0xe0 | (point >> 12);
	return 0xf0 | (point >> 18);
}

/** `value` with the first byte of its UTF-8 made `byte`. */
function withFirstByte(value: string, byte: number): string {
	const bytes = utf8Bytes(value);
	if (bytes.length === 0) throw new Error(NO_BYTE);
	bytes[0] = byte;
	return new TextDecoder("utf-8", { fatal: true }).decode(bytes);
}

const NO_BYTE = "rydshift: a byte reached through the pointer of empty text, which points at none";
