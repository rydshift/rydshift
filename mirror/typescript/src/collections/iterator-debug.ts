// The `Debug` of the iterators of the collections and of a `Result`, as Rust's writes each: the
// items a map's or a set's still holds as a list, a B-tree set's range as the pairs of the map it
// stands on, and a result's the item it still holds.
import {
	debugStruct,
	debugTuple,
	fieldDebugStruct,
	fieldDebugTuple,
	finishDebugStruct,
	finishDebugTuple,
} from "../fmt/builders.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { listOf, remaining } from "../iter/debug.ts";
import { ArrayIter, ChainIter, FilterIter, type Iter, TextIter } from "../iter/iter.ts";
import { deref, type Ref } from "../lang/ref.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import { DebugStr } from "../str/records.ts";
import { DequeDrain } from "./vec-deque/drain.ts";
import type { Debug } from "../lang/traits.ts";
import type { Option } from "../option/option.ts";
import { Debug as DebugOption, some } from "../option/option.ts";
import { hasElement } from "../vec/element.ts";
import type { HashDrain } from "./hash-map/drain.ts";
import type { MapHalf } from "./map-half.ts";

/** `(key, value)`, as a tuple writes itself. */
export function pairOf<K, V>(key: Debug<K>, value: Debug<V>): Debug<readonly [K, V]> {
	return {
		fmt: ([held, paired], formatter) =>
			finishDebugTuple(fieldDebugTuple(fieldDebugTuple(debugTuple(formatter, ""), held, key), paired, value)),
	};
}

/** What a collection's iterator still holds, which it has as a list. */
function held<T>(iterator: Iter<T>): T[] {
	if (iterator instanceof ArrayIter) return remaining(iterator);
	throw new Error("rydshift: the `Debug` of a collection's iterator that holds no list");
}

/** A record of `item` that writes what a `&mut` of one refers to. */
function lent<T>(item: Debug<T>): Debug<T | Ref<T>> {
	return { fmt: (value, formatter) => item.fmt(deref(value), formatter) };
}

/** The items it still holds, as a list: a map's keys or values, a set's items. */
export function listed<T>(item: Debug<T>): Debug<Iter<T>> {
	return { fmt: (iterator, formatter) => listOf(item).fmt(held(iterator), formatter) };
}

/** A map's values, lent mutably, as a list. */
export function listedMut<T>(item: Debug<T>): Debug<Iter<T | Ref<T>>> {
	return listed(lent(item));
}

/** The keys or the values a map's `into_keys` or `into_values` still holds, as a list. */
export function halfListed<K, V, T>(item: Debug<T>): Debug<MapHalf<K, V, T>> {
	return { fmt: (half, formatter) => listOf(item).fmt(remaining(half.entries).map(half.half), formatter) };
}

/** The pairs a map's iterator still holds, as a list of tuples. */
export function entries<K, V>(key: Debug<K>, value: Debug<V>): Debug<Iter<[K, V]>> {
	return { fmt: (iterator, formatter) => listOf(pairOf(key, value)).fmt(held(iterator), formatter) };
}

/** A map's pairs with their values lent mutably, as a list of tuples. */
export function entriesMut<K, V>(key: Debug<K>, value: Debug<V>): Debug<Iter<[K, V | Ref<V>]>> {
	return entries(key, lent(value));
}

/** What a hash table's drain still holds. */
function drained<T>(drain: HashDrain<T>): T[] {
	return drain.items.slice(drain.front).map((held) => held.item);
}

export function hashDrainListed<T>(item: Debug<T>): Debug<HashDrain<T>> {
	return { fmt: (drain, formatter) => listOf(item).fmt(drained(drain), formatter) };
}

export function hashDrainEntries<K, V>(key: Debug<K>, value: Debug<V>): Debug<HashDrain<[K, V]>> {
	return { fmt: (drain, formatter) => listOf(pairOf(key, value)).fmt(drained(drain), formatter) };
}

/** `SetValZST`, the value a B-tree set's map holds beside each of its items. */
const setValue: Debug<undefined> = { fmt: (_value, formatter) => writeStrFormatter(formatter, "SetValZST") };

/** `name { iter: [(item, SetValZST), ..] }`: a set's range and what it gives up by value write
 * those of its map. */
function setPairs<T>(name: string, item: Debug<T>): Debug<Iter<T>> {
	const pairs: Debug<readonly T[]> = {
		fmt: (items, formatter) => listOf(pairOf(item, setValue)).fmt(items.map((value): [T, undefined] => [value, undefined]), formatter),
	};
	return {
		fmt: (iterator, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, name), "iter", held(iterator), pairs)),
	};
}

export const setRange = <T>(item: Debug<T>): Debug<Iter<T>> => setPairs("Range", item);

export const setIntoIter = <T>(item: Debug<T>): Debug<Iter<T>> => setPairs("IntoIter", item);

/** `name { inner: Some(item) }`: a result's iterator, of the item it still holds. */
function resultIterator<T>(name: string, item: Debug<T>): Debug<Iter<T>> {
	return {
		fmt: (iterator, formatter) => {
			const left = held(iterator);
			const first = left[0];
			const inner: Option<T> = hasElement(left, 0, first) ? some(first) : null;
			return finishDebugStruct(fieldDebugStruct(debugStruct(formatter, name), "inner", inner, DebugOption(item)));
		},
	};
}

export const resultIter = <T>(item: Debug<T>): Debug<Iter<T>> => resultIterator("Iter", item);

export const resultIntoIter = <T>(item: Debug<T>): Debug<Iter<T>> => resultIterator("IntoIter", item);

export const resultIterMut = <T>(item: Debug<T>): Debug<Iter<T | Ref<T>>> => resultIterator("IterMut", lent(item));

/** `Drain(list)`: what a vector's drain still holds. */
export function vecDrain<T>(item: Debug<T>): Debug<Iter<T>> {
	return {
		fmt: (iterator, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Drain"), held(iterator), listOf(item))),
	};
}

/** `Drain { iter: Drain(list) }`: a heap's drain writes the vector's drain it is. */
export function heapDrain<T>(item: Debug<T>): Debug<Iter<T>> {
	return { fmt: (iterator, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "Drain"), "iter", iterator, vecDrain(item))) };
}

/** `Drain("..")`: what a string's drain has left of its text. */
export const stringDrain: Debug<Iter<string>> = {
	fmt: (iterator, formatter) => {
		if (!(iterator instanceof TextIter)) throw new Error("rydshift: the `Debug` of a string's drain that holds no text");
		const left = iterator.items.slice(iterator.front, iterator.back).join("");
		return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Drain"), left, DebugStr));
	},
};

/** `Drain(drain_len, idx, tail_len, remaining)`: what a deque's drain keeps of where it is. */
export const dequeDrain: Debug<Iter<unknown>> = {
	fmt: (iterator, formatter) => {
		if (!(iterator instanceof DequeDrain)) throw new Error("rydshift: the `Debug` of a deque's drain that no deque made");
		const counts = [iterator.drainLength, iterator.index, iterator.tailLength, iterator.remaining];
		const tuple = counts.reduce((built, count) => fieldDebugTuple(built, count, DebugUsize), debugTuple(formatter, "Drain"));
		return finishDebugTuple(tuple);
	},
};

/** What a hash set's lazy operation would still give, as a clone of it would: the elements it has
 * left of each set, those a test keeps of them. */
function operationLeft<T>(operation: Iter<T> | null): T[] {
	if (operation === null) return [];
	if (operation instanceof ArrayIter) return remaining(operation);
	if (operation instanceof FilterIter) return operationLeft(operation.source).filter(operation.predicate);
	if (operation instanceof ChainIter) return [...operationLeft(operation.first), ...operationLeft(operation.second)];
	throw new Error("rydshift: the `Debug` of a hash set's operation that no hash set made");
}

/** A hash set's `Difference`, `Intersection`, `Union` and `SymmetricDifference`: what it would
 * still give, as a list. */
export function hashSetOperation<T>(item: Debug<T>): Debug<Iter<T>> {
	return { fmt: (operation, formatter) => listOf(item).fmt(operationLeft(operation), formatter) };
}
