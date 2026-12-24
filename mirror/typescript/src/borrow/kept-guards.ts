import type { BorrowRef } from "../cell/borrow-guards.ts";
import type { PeekMut } from "../collections/binary-heap/binary-heap.ts";
import type { BTreeEntry } from "../collections/btree-map/entry.ts";
import type { Entry } from "../collections/hash-map/entry.ts";
import { RangeInclusiveImpl } from "../ops/range.ts";
import type { Range, RangeFrom, RangeInclusive, RangeTo, RangeToInclusive } from "../ops/range-types.ts";
import type { RwLockReadGuard } from "../sync/sync.ts";
import type { LocalKey } from "../thread/local.ts";
import { madeNode, madeStore, nodeMade, storeMade } from "./kept-collections.ts";
import { Making, narrowed } from "./kept-holders.ts";

/**
 * What a call gives back inside a guard that reads what it lends where it lies, a range, a
 * thread's local key or an entry of a map, each value of a type parameter an impl for every `Cow`
 * keeps the place of what it borrows in made the caller's where it lies: in the cell, the lock or
 * the heap a guard lends it from, in the range's own ends, in the thread's value, and in every
 * pair of the map an entry is of, which the entry's key is made with.
 */

/** A shared guard of a `RefCell`: what it lends, in the cell or the part of its value it lends. */
export function givenBorrowRef<T, U>(guard: BorrowRef<T>, make: (value: T) => U): BorrowRef<U>;
export function givenBorrowRef<T, U extends T>(guard: BorrowRef<T>, make: (value: T) => U): BorrowRef<U> {
	const making = new Making(make);
	guard.borrow.turn((value) => making.of(value));
	return narrowed(guard, (held: BorrowRef<T>): held is BorrowRef<U> => making.is(held.v));
}

/** A shared guard of an `RwLock`: the lock's value. */
export function givenReadGuard<T, U>(guard: RwLockReadGuard<T>, make: (value: T) => U): RwLockReadGuard<U>;
export function givenReadGuard<T, U extends T>(guard: RwLockReadGuard<T>, make: (value: T) => U): RwLockReadGuard<U> {
	const making = new Making(make);
	guard.owner.value = making.of(guard.owner.value);
	return narrowed(guard, (held: RwLockReadGuard<T>): held is RwLockReadGuard<U> => making.is(held.v));
}

/** A heap's `PeekMut`: each value of the heap, and of what it set aside while it lends the greatest. */
export function givenPeekMut<T, U>(guard: PeekMut<T>, make: (value: T) => U): PeekMut<U>;
export function givenPeekMut<T, U extends T>(guard: PeekMut<T>, make: (value: T) => U): PeekMut<U> {
	const making = new Making(make);
	const values = guard.heap.values;
	values.forEach((value, index) => {
		values[index] = making.of(value);
	});
	const aside = guard.setAside;
	aside?.forEach((value, index) => {
		aside[index] = making.of(value);
	});
	return narrowed<unknown, PeekMut<U>>(
		guard,
		(held): held is PeekMut<U> =>
			held === guard &&
			guard.heap.values.every((value) => making.is(value)) &&
			(guard.setAside ?? []).every((value) => making.is(value)),
	);
}

export function givenRange<T, U>(range: Range<T>, make: (value: T) => U): Range<U>;
export function givenRange<T, U extends T>(range: Range<T>, make: (value: T) => U): Range<U> {
	const making = new Making(make);
	range.start = making.of(range.start);
	range.end = making.of(range.end);
	return narrowed(range, (held: Range<T>): held is Range<U> => making.is(held.start) && making.is(held.end));
}

/** `start..=end`, whose ends only the range itself turns. */
export function givenRangeInclusive<T, U>(range: RangeInclusive<T>, make: (value: T) => U): RangeInclusive<U>;
export function givenRangeInclusive<T, U extends T>(range: RangeInclusive<T>, make: (value: T) => U): RangeInclusive<U> {
	const making = new Making(make);
	if (range instanceof RangeInclusiveImpl) range.turnEnds((value: T) => making.of(value));
	return narrowed(
		range,
		(held: RangeInclusive<T>): held is RangeInclusive<U> => making.is(held.start) && making.is(held.end),
	);
}

export function givenRangeFrom<T, U>(range: RangeFrom<T>, make: (value: T) => U): RangeFrom<U>;
export function givenRangeFrom<T, U extends T>(range: RangeFrom<T>, make: (value: T) => U): RangeFrom<U> {
	const making = new Making(make);
	range.start = making.of(range.start);
	return narrowed(range, (held: RangeFrom<T>): held is RangeFrom<U> => making.is(held.start));
}

export function givenRangeTo<T, U>(range: RangeTo<T>, make: (value: T) => U): RangeTo<U>;
export function givenRangeTo<T, U extends T>(range: RangeTo<T>, make: (value: T) => U): RangeTo<U> {
	const making = new Making(make);
	range.end = making.of(range.end);
	return narrowed(range, (held: RangeTo<T>): held is RangeTo<U> => making.is(held.end));
}

export function givenRangeToInclusive<T, U>(
	range: RangeToInclusive<T>,
	make: (value: T) => U,
): RangeToInclusive<U>;
export function givenRangeToInclusive<T, U extends T>(
	range: RangeToInclusive<T>,
	make: (value: T) => U,
): RangeToInclusive<U> {
	const making = new Making(make);
	range.end = making.of(range.end);
	return narrowed(range, (held: RangeToInclusive<T>): held is RangeToInclusive<U> => making.is(held.end));
}

/**
 * A thread's local key: the thread's value, where it has one alive. Its initializer and its glue
 * are the program's own, of the caller's type, as a static is generic over nothing.
 */
export function givenLocalKey<T, U>(key: LocalKey<T>, make: (value: T) => U): LocalKey<U>;
export function givenLocalKey<T, U extends T>(key: LocalKey<T>, make: (value: T) => U): LocalKey<U> {
	const making = new Making(make);
	const slot = key.slot;
	if (slot?.alive === true) slot.value = making.of(slot.value);
	return narrowed<unknown, LocalKey<U>>(
		key,
		(held): held is LocalKey<U> => held === key && (key.slot?.alive !== true || making.is(key.slot.value)),
	);
}

/** An entry of a hash map: each pair of the map it is of, and the key it was made with. */
export function givenEntry<K, V, L, W>(
	entry: Entry<K, V>,
	makeKey: (key: K) => L,
	makeValue: (value: V) => W,
): Entry<L, W>;
export function givenEntry<K, V, L extends K, W extends V>(
	entry: Entry<K, V>,
	makeKey: (key: K) => L,
	makeValue: (value: V) => W,
): Entry<L, W> {
	const keys = new Making(makeKey);
	const values = new Making(makeValue);
	madeStore(entry.store, keys, values);
	Object.assign(entry, { entryKey: keys.of(entry.entryKey) });
	return narrowed<unknown, Entry<L, W>>(
		entry,
		(held): held is Entry<L, W> => held === entry && keys.is(entry.entryKey) && storeMade(entry.store, keys, values),
	);
}

/** An entry of a tree map: each pair of the map it is of, and the key it was made with. */
export function givenBTreeEntry<K, V, L, W>(
	entry: BTreeEntry<K, V>,
	makeKey: (key: K) => L,
	makeValue: (value: V) => W,
): BTreeEntry<L, W>;
export function givenBTreeEntry<K, V, L extends K, W extends V>(
	entry: BTreeEntry<K, V>,
	makeKey: (key: K) => L,
	makeValue: (value: V) => W,
): BTreeEntry<L, W> {
	const keys = new Making(makeKey);
	const values = new Making(makeValue);
	const root = entry.map.root;
	if (root !== null) madeNode(root, keys, values);
	Object.assign(entry, { entryKey: keys.of(entry.entryKey) });
	return narrowed<unknown, BTreeEntry<L, W>>(
		entry,
		(held): held is BTreeEntry<L, W> =>
			held === entry &&
			keys.is(entry.entryKey) &&
			(entry.map.root === null || nodeMade(entry.map.root, keys, values)),
	);
}
