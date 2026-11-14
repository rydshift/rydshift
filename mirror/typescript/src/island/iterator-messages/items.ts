// What the codec of a stepped iterator knows of the items it yields: their codec, drop and clone,
// and the adapters whose sources yield items of other types, each with codecs of its own.
import type { Iter } from "../../iter/iter.ts";
import type { Location } from "../../lang/location.ts";
import { panic } from "../../lang/panic.ts";
import type { Clone } from "../../lang/traits.ts";
import { type Reader, readU64, type Wire, type Writer, writeU64 } from "../wire.ts";

/** An adapter whose sources yield items of other types than its own: zip, enumerate, cloned, copied. */
export interface Adapted<T> {
	/** Whether `value` is of this adapter's kind. */
	holds(value: Iter<T>): boolean;
	/** `value`, one of this adapter's kind: its own state, then its sources'. */
	write(writer: Writer, value: Iter<T>): undefined;
	read(reader: Reader): Iter<T>;
	/** A clone of `value` where it is of this adapter's kind, as Rust's `Clone` of it makes one. */
	clone(value: Iter<T>, at: Location | undefined): Iter<T> | undefined;
}

export interface Items<T> {
	readonly wire: Wire<T>;
	readonly drop: ((value: T) => void) | undefined;
	/** The record of `Clone` of the item, which a cycle, a repetition or a clone of them holds. */
	readonly clone: Clone<T> | undefined;
	readonly adapted: readonly Adapted<T>[];
}

export function items<T>(
	wire: Wire<T>,
	drop: ((value: T) => void) | undefined,
	clone: Clone<T> | undefined,
	adapted: readonly Adapted<T>[],
): Items<T> {
	return { wire, drop, clone, adapted };
}

/** The record of `Clone` of the items, which what holds one was proved to have. */
export function itemClone<T>(items: Items<T>): Clone<T> {
	return items.clone ?? panic("rydshift: a worker's message holds an iterator that clones items the compiler kept no clone of");
}

/** A count an adapter holds, which no iterator takes past `usize`. */
export function writeCount(writer: Writer, count: number): undefined {
	writeU64(writer, BigInt(count));
}

export function readCount(reader: Reader): number {
	return Number(readU64(reader));
}
