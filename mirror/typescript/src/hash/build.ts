// `BuildHasher`: what a hash map hashes its keys with. Its record makes a hasher from the state it
// is of, as the runtime's: a hasher of the program's comes wrapped (`forwarding.ts`).

import type { Hash } from "../lang/traits.ts";
import type { Formatter } from "../fmt/fmt.ts";
import { debugStruct, finishDebugStruct } from "../fmt/builders.ts";
import type { Hasher } from "./hash.ts";
import { unwinding } from "../lang/panic.ts";

export interface BuildHasher<S> {
	buildHasher(state: S): Hasher;
	hashOne?<T>(state: S, value: T, hash: Hash<T>): bigint;
	/**
	 * Whether no program can rely on the order its hashes give a map: `RandomState`'s, whose map
	 * keeps its entries in the order they were inserted, one order that hasher gives.
	 */
	readonly random?: boolean;
	/** The drop glue of the hasher it makes, which a hasher of the program's may have. */
	readonly Hasher_drop?: ((value: Hasher) => void) | undefined;
}

/** `BuildHasher::hash_one`: the hash of `value` by a hasher `state` makes, which is dropped after. */
export function hashOne<S, T>(build: BuildHasher<S>, state: S, value: T, hash: Hash<T>): bigint {
	if (build.hashOne !== undefined) return build.hashOne(state, value, hash);
	const hasher = build.buildHasher(state);
	let finished: bigint;
	try {
		hash.hash(value, hasher);
		finished = hasher.finish();
	} catch (error) {
		unwinding(error, () => build.Hasher_drop?.(hasher));
		throw error;
	}
	build.Hasher_drop?.(hasher);
	return finished;
}

/** `BuildHasherDefault<H>`, which makes each hasher with `H::default()` and holds nothing. */
export class BuildHasherDefault {}

/** The record of a `BuildHasherDefault` whose hasher `make` makes. */
export function BuildHasherBuildHasherDefault(make: () => Hasher): BuildHasher<BuildHasherDefault> {
	return { buildHasher: make };
}

export function newBuildHasherDefault(): BuildHasherDefault {
	return new BuildHasherDefault();
}

export const DefaultBuildHasherDefault = { default: newBuildHasherDefault };

export const CloneBuildHasherDefault = { clone: newBuildHasherDefault };

export const PartialEqBuildHasherDefault = { eq: (_left: BuildHasherDefault, _right: BuildHasherDefault): boolean => true };

export const DebugBuildHasherDefault = {
	fmt: (_value: BuildHasherDefault, formatter: Formatter): unknown => finishDebugStruct(debugStruct(formatter, "BuildHasherDefault")),
};

/** The record of `BuildHasher` of a trait object of it: the object's own, through the record `held` reaches in its vtable. */
export function objectBuildHasher<Object extends { data: unknown }>(
	held: (object: Object) => BuildHasher<unknown>,
	hasherDrop?: (value: Hasher) => void,
): BuildHasher<Object> {
	return { buildHasher: (object) => held(object).buildHasher(object.data), Hasher_drop: hasherDrop };
}
