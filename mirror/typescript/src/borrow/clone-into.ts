import { isRef, type Ref } from "../lang/ref.ts";
import type { Clone } from "../lang/traits.ts";
import { stdAt } from "../lang/std-site.ts";
import { CLONE_FROM_CLONE, SLICE_CLONE_INTO_ELEMENT, TO_OWNED_CLONE_INTO_VALUE } from "../lang/std-locations.ts";
import { replaceThrough } from "../mem/mem.ts";
import { clear as clearString, pushStr } from "../string/basics.ts";
import type { RustString } from "../string/rust-string.ts";
import { cloneInto as cloneIntoOsBytes, type OsBytes } from "../path/os-str.ts";
import { extendFromSlice, truncate } from "../vec/basics.ts";
import { arrayOf, cloneFromSlice, type Slice } from "../vec/indexing.ts";
import type { ToOwned } from "./cow.ts";

/**
 * `ToOwned::clone_into` of `value` over the place `target`: the impl's own, or the provided one,
 * which writes what `to_owned` makes over the place and drops what was there.
 */
export function cloneInto<B, O>(owned: ToOwned<B, O>, value: B, target: O | Ref<O>): undefined {
	const own = owned.cloneInto;
	if (own !== undefined) return own(value, target);
	const replaced = replaceThrough(target, owned.toOwned(value));
	owned.Owned_drop?.(replaced);
	return undefined;
}

/** The standard impl's of a type `Clone` makes: `target.clone_from(self)`, on the library's line. */
export function cloneIntoValue<T>(
	clone: Clone<T>,
	value: T,
	target: T | Ref<T>,
	dropValue?: (value: T) => void,
): undefined {
	const cloneFrom = clone.cloneFrom;
	if (cloneFrom !== undefined) return cloneFrom(target, value, stdAt(TO_OWNED_CLONE_INTO_VALUE));
	const replaced = replaceThrough(target, clone.clone(value, stdAt(CLONE_FROM_CLONE)));
	dropValue?.(replaced);
	return undefined;
}

/**
 * The standard impl's of a slice: the vector cut to the slice's length, what is left cloned from
 * the slice's first elements, and the rest cloned onto it.
 */
export function cloneIntoSlice<T>(
	clone: Clone<T>,
	value: Slice<T>,
	target: T[] | Ref<T[]>,
	dropValue?: (value: T) => void,
): undefined {
	const values = isRef(target) ? target.v : target;
	const source = arrayOf(value);
	truncate(values, source.length, dropValue);
	const kept = values.length;
	cloneFromSlice(values, source.slice(0, kept), clone, dropValue, stdAt(SLICE_CLONE_INTO_ELEMENT));
	return extendFromSlice(values, source.slice(kept), clone);
}

/**
 * The library's specialization of it for elements that are `Copy`: the vector cleared and the
 * elements copied onto it, by `copy` where a copy is not the value itself.
 */
export function copyIntoSlice<T>(value: Slice<T>, target: T[] | Ref<T[]>, copy?: (value: T) => T): undefined {
	const values = isRef(target) ? target.v : target;
	truncate(values, 0);
	const source = arrayOf(value);
	return extendFromSlice(values, copy === undefined ? source : source.map(copy));
}

/** The standard impl's of `str`, a `String` held as an object: cleared and pushed onto. */
export function cloneIntoString(value: string, target: Ref<RustString>): undefined {
	target.v = pushStr(clearString(target.v), value);
	return undefined;
}

/** The standard impl's of `str`, a `String` held as text, which has no room to keep. */
export function cloneIntoText(value: string, target: Ref<string>): undefined {
	target.v = value;
	return undefined;
}

/** The standard impl's of `OsStr` and of `Path`: the buffer cleared and extended. */
export function cloneIntoBytes(value: OsBytes, target: OsBytes | Ref<OsBytes>): undefined {
	return cloneIntoOsBytes(value, isRef(target) ? target.v : target);
}
