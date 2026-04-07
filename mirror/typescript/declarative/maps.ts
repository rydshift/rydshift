import { some, none, type Option } from "./primitives.js";

/**
 * A hash map implemented with a JavaScript Map, similar to Rust's `HashMap<K, V>`.
 * Provides O(1) average lookup, insert, and remove operations.
 * All operations return new instances (immutable).
 *
 * @template K The key type
 * @template V The value type
 *
 * @example
 * ```ts
 * const map = hashMapCreate([["a", 1], ["b", 2]]);
 * const [newMap, oldValue] = hashMapInsert(map, "c", 3);
 * ```
 */
export interface HashMap<K, V> {
	readonly tag: "HashMap";
	readonly entries: ReadonlyMap<K, V>;
}

/**
 * Creates a new HashMap, optionally from an array of key-value pairs.
 * @template K The key type
 * @template V The value type
 * @param entries Optional array of [key, value] pairs
 * @returns A new HashMap
 */
export function hashMapCreate<K, V>(entries?: [K, V][]): HashMap<K, V> {
	return { tag: "HashMap", entries: new Map(entries) };
}

/**
 * Inserts a key-value pair into the map.
 * @template K The key type
 * @template V The value type
 * @param map The map to insert into
 * @param key The key to insert
 * @param value The value to associate with the key
 * @returns A tuple of [new map with the pair inserted, previous value or undefined]
 */
export function hashMapInsert<K, V>(map: HashMap<K, V>, key: K, value: V): [HashMap<K, V>, V | undefined] {
	const old = map.entries.get(key);
	const newEntries = new Map(map.entries);
	newEntries.set(key, value);
	return [{ tag: "HashMap", entries: newEntries }, old];
}

/**
 * Gets the value for a key, returning an Option.
 * @template K The key type
 * @template V The value type
 * @param map The map to search
 * @param key The key to look up
 * @returns Some(value) if found, None if not
 */
export function hashMapGet<K, V>(map: HashMap<K, V>, key: K): Option<V> {
	const value = map.entries.get(key);
	return value !== undefined ? some(value) : none();
}

/**
 * Gets the value for a key directly, without Option wrapping.
 * @template K The key type
 * @template V The value type
 * @param map The map to search
 * @param key The key to look up
 * @returns The value if found, undefined if not
 */
export function hashMapGetUnchecked<K, V>(map: HashMap<K, V>, key: K): V | undefined {
	return map.entries.get(key);
}

/**
 * Removes a key from the map.
 * @template K The key type
 * @template V The value type
 * @param map The map to remove from
 * @param key The key to remove
 * @returns A tuple of [new map without the key, removed value or undefined]
 */
export function hashMapRemove<K, V>(map: HashMap<K, V>, key: K): [HashMap<K, V>, V | undefined] {
	const old = map.entries.get(key);
	const newEntries = new Map(map.entries);
	newEntries.delete(key);
	return [{ tag: "HashMap", entries: newEntries }, old];
}

/**
 * Checks if the map contains a key.
 * @template K The key type
 * @template V The value type
 * @param map The map to search
 * @param key The key to look for
 * @returns `true` if the key exists
 */
export function hashMapContainsKey<K, V>(map: HashMap<K, V>, key: K): boolean {
	return map.entries.has(key);
}

/**
 * Returns the number of entries in the map.
 * @template K The key type
 * @template V The value type
 * @param map The map to measure
 * @returns The number of entries
 */
export function hashMapLen<K, V>(map: HashMap<K, V>): number {
	return map.entries.size;
}

/**
 * Checks if the map contains no entries.
 * @template K The key type
 * @template V The value type
 * @param map The map to check
 * @returns `true` if the map is empty
 */
export function hashMapIsEmpty<K, V>(map: HashMap<K, V>): boolean {
	return map.entries.size === 0;
}

/**
 * Creates an empty HashMap.
 * @template K The key type
 * @template V The value type
 * @returns An empty HashMap
 */
export function hashMapClear<K, V>(): HashMap<K, V> {
	return { tag: "HashMap", entries: new Map() };
}

/**
 * Returns an iterator over the map's keys.
 * @template K The key type
 * @template V The value type
 * @param map The map to iterate
 * @returns An iterator over keys
 */
export function hashMapKeys<K, V>(map: HashMap<K, V>): IterableIterator<K> {
	return map.entries.keys();
}

/**
 * Returns an iterator over the map's values.
 * @template K The key type
 * @template V The value type
 * @param map The map to iterate
 * @returns An iterator over values
 */
export function hashMapValues<K, V>(map: HashMap<K, V>): IterableIterator<V> {
	return map.entries.values();
}

/**
 * Returns an iterator over the map's entries as [key, value] pairs.
 * @template K The key type
 * @template V The value type
 * @param map The map to iterate
 * @returns An iterator over entries
 */
export function hashMapIter<K, V>(map: HashMap<K, V>): IterableIterator<[K, V]> {
	return map.entries[Symbol.iterator]();
}

/**
 * Executes a function for each entry (side effects).
 * @template K The key type
 * @template V The value type
 * @param map The map to iterate
 * @param f The function to call for each entry
 */
export function hashMapForEach<K, V>(map: HashMap<K, V>, f: (value: V, key: K) => void): void {
	map.entries.forEach(f);
}

/**
 * Transforms each value using the given function.
 * @template K The key type
 * @template V The input value type
 * @template U The output value type
 * @param map The map to transform
 * @param f The transformation function
 * @returns A new HashMap with transformed values
 */
export function hashMapMap<K, V, U>(map: HashMap<K, V>, f: (value: V, key: K) => U): HashMap<K, U> {
	const newEntries = new Map<K, U>();
	map.entries.forEach((v, k) => newEntries.set(k, f(v, k)));
	return { tag: "HashMap", entries: newEntries };
}

/**
 * Filters entries based on a predicate.
 * @template K The key type
 * @template V The value type
 * @param map The map to filter
 * @param predicate Function that returns true for entries to keep
 * @returns A new HashMap with only entries passing the predicate
 */
export function hashMapFilter<K, V>(map: HashMap<K, V>, predicate: (value: V, key: K) => boolean): HashMap<K, V> {
	const newEntries = new Map<K, V>();
	map.entries.forEach((v, k) => {
		if (predicate(v, k)) newEntries.set(k, v);
	});
	return { tag: "HashMap", entries: newEntries };
}

/**
 * Grouped export of all HashMap functions for convenient access.
 *
 * @example
 * ```ts
 * import { HashMap } from "@rydshift/mirror/declarative";
 *
 * const map = HashMap.create([["name", "Alice"]]);
 * const value = HashMap.get(map, "name");
 * ```
 */
export const HashMap = {
	create: hashMapCreate,
	insert: hashMapInsert,
	get: hashMapGet,
	getUnchecked: hashMapGetUnchecked,
	remove: hashMapRemove,
	containsKey: hashMapContainsKey,
	len: hashMapLen,
	isEmpty: hashMapIsEmpty,
	clear: hashMapClear,
	keys: hashMapKeys,
	values: hashMapValues,
	iter: hashMapIter,
	forEach: hashMapForEach,
	map: hashMapMap,
	filter: hashMapFilter,
};

/**
 * A hash set implemented with a JavaScript Set, similar to Rust's `HashSet<T>`.
 * Stores unique values with O(1) average lookup, insert, and remove operations.
 * All operations return new instances (immutable).
 *
 * @template T The value type
 *
 * @example
 * ```ts
 * const set = hashSetCreate([1, 2, 3]);
 * const [newSet, wasNew] = hashSetInsert(set, 4);
 * ```
 */
export interface HashSet<T> {
	readonly tag: "HashSet";
	readonly values: ReadonlySet<T>;
}

/**
 * Creates a new HashSet, optionally from an array of values.
 * @template T The value type
 * @param values Optional array of values (duplicates will be removed)
 * @returns A new HashSet
 */
export function hashSetCreate<T>(values?: T[]): HashSet<T> {
	return { tag: "HashSet", values: new Set(values) };
}

/**
 * Inserts a value into the set.
 * @template T The value type
 * @param set The set to insert into
 * @param value The value to insert
 * @returns A tuple of [new set with the value, true if value was newly inserted]
 */
export function hashSetInsert<T>(set: HashSet<T>, value: T): [HashSet<T>, boolean] {
	const wasPresent = set.values.has(value);
	const newValues = new Set(set.values);
	newValues.add(value);
	return [{ tag: "HashSet", values: newValues }, !wasPresent];
}

/**
 * Checks if the set contains a value.
 * @template T The value type
 * @param set The set to search
 * @param value The value to look for
 * @returns `true` if the value exists
 */
export function hashSetContains<T>(set: HashSet<T>, value: T): boolean {
	return set.values.has(value);
}

/**
 * Removes a value from the set.
 * @template T The value type
 * @param set The set to remove from
 * @param value The value to remove
 * @returns A tuple of [new set without the value, true if value was present]
 */
export function hashSetRemove<T>(set: HashSet<T>, value: T): [HashSet<T>, boolean] {
	const wasPresent = set.values.has(value);
	const newValues = new Set(set.values);
	newValues.delete(value);
	return [{ tag: "HashSet", values: newValues }, wasPresent];
}

/**
 * Returns the number of values in the set.
 * @template T The value type
 * @param set The set to measure
 * @returns The number of values
 */
export function hashSetLen<T>(set: HashSet<T>): number {
	return set.values.size;
}

/**
 * Checks if the set contains no values.
 * @template T The value type
 * @param set The set to check
 * @returns `true` if the set is empty
 */
export function hashSetIsEmpty<T>(set: HashSet<T>): boolean {
	return set.values.size === 0;
}

/**
 * Creates an empty HashSet.
 * @template T The value type
 * @returns An empty HashSet
 */
export function hashSetClear<T>(): HashSet<T> {
	return { tag: "HashSet", values: new Set() };
}

/**
 * Returns an iterator over the set's values.
 * @template T The value type
 * @param set The set to iterate
 * @returns An iterator over values
 */
export function hashSetIter<T>(set: HashSet<T>): IterableIterator<T> {
	return set.values[Symbol.iterator]();
}

/**
 * Executes a function for each value (side effects).
 * @template T The value type
 * @param set The set to iterate
 * @param f The function to call for each value
 */
export function hashSetForEach<T>(set: HashSet<T>, f: (value: T) => void): void {
	set.values.forEach(f);
}

/**
 * Filters values based on a predicate.
 * @template T The value type
 * @param set The set to filter
 * @param predicate Function that returns true for values to keep
 * @returns A new HashSet with only values passing the predicate
 */
export function hashSetFilter<T>(set: HashSet<T>, predicate: (value: T) => boolean): HashSet<T> {
	const newValues = new Set<T>();
	set.values.forEach(v => {
		if (predicate(v)) newValues.add(v);
	});
	return { tag: "HashSet", values: newValues };
}

/**
 * Returns the union of two sets (values in either set).
 * @template T The value type
 * @param a The first set
 * @param b The second set
 * @returns A new HashSet containing values from both sets
 */
export function hashSetUnion<T>(a: HashSet<T>, b: HashSet<T>): HashSet<T> {
	const newValues = new Set(a.values);
	b.values.forEach(v => newValues.add(v));
	return { tag: "HashSet", values: newValues };
}

/**
 * Returns the intersection of two sets (values in both sets).
 * @template T The value type
 * @param a The first set
 * @param b The second set
 * @returns A new HashSet containing only values present in both sets
 */
export function hashSetIntersection<T>(a: HashSet<T>, b: HashSet<T>): HashSet<T> {
	const newValues = new Set<T>();
	a.values.forEach(v => {
		if (b.values.has(v)) newValues.add(v);
	});
	return { tag: "HashSet", values: newValues };
}

/**
 * Returns the difference of two sets (values in a but not in b).
 * @template T The value type
 * @param a The first set
 * @param b The second set
 * @returns A new HashSet containing values in a that are not in b
 */
export function hashSetDifference<T>(a: HashSet<T>, b: HashSet<T>): HashSet<T> {
	const newValues = new Set<T>();
	a.values.forEach(v => {
		if (!b.values.has(v)) newValues.add(v);
	});
	return { tag: "HashSet", values: newValues };
}

/**
 * Grouped export of all HashSet functions for convenient access.
 *
 * @example
 * ```ts
 * import { HashSet } from "@rydshift/mirror/declarative";
 *
 * const set = HashSet.create([1, 2, 3]);
 * const hasTwo = HashSet.contains(set, 2);  // true
 * ```
 */
export const HashSet = {
	create: hashSetCreate,
	insert: hashSetInsert,
	contains: hashSetContains,
	remove: hashSetRemove,
	len: hashSetLen,
	isEmpty: hashSetIsEmpty,
	clear: hashSetClear,
	iter: hashSetIter,
	forEach: hashSetForEach,
	filter: hashSetFilter,
	union: hashSetUnion,
	intersection: hashSetIntersection,
	difference: hashSetDifference,
};

/**
 * An ordered map based on a B-Tree, similar to Rust's `BTreeMap<K, V>`.
 * Note: In this TypeScript implementation, ordering is provided by JS Map insertion order.
 * In Rust, BTreeMap provides sorted key ordering.
 * All operations return new instances (immutable).
 *
 * @template K The key type
 * @template V The value type
 *
 * @example
 * ```ts
 * const map = btreeMapCreate([["a", 1], ["b", 2]]);
 * const [newMap, oldValue] = btreeMapInsert(map, "c", 3);
 * ```
 */
export interface BTreeMap<K, V> {
	readonly tag: "BTreeMap";
	readonly entries: ReadonlyMap<K, V>;
}

/**
 * Creates a new BTreeMap, optionally from an array of key-value pairs.
 * @template K The key type
 * @template V The value type
 * @param entries Optional array of [key, value] pairs
 * @returns A new BTreeMap
 */
export function btreeMapCreate<K, V>(entries?: [K, V][]): BTreeMap<K, V> {
	return { tag: "BTreeMap", entries: new Map(entries) };
}

/**
 * Inserts a key-value pair into the map.
 * @template K The key type
 * @template V The value type
 * @param map The map to insert into
 * @param key The key to insert
 * @param value The value to associate with the key
 * @returns A tuple of [new map with the pair inserted, previous value or undefined]
 */
export function btreeMapInsert<K, V>(map: BTreeMap<K, V>, key: K, value: V): [BTreeMap<K, V>, V | undefined] {
	const old = map.entries.get(key);
	const newEntries = new Map(map.entries);
	newEntries.set(key, value);
	return [{ tag: "BTreeMap", entries: newEntries }, old];
}

/**
 * Gets the value for a key, returning an Option.
 * @template K The key type
 * @template V The value type
 * @param map The map to search
 * @param key The key to look up
 * @returns Some(value) if found, None if not
 */
export function btreeMapGet<K, V>(map: BTreeMap<K, V>, key: K): Option<V> {
	const value = map.entries.get(key);
	return value !== undefined ? some(value) : none();
}

/**
 * Gets the value for a key directly, without Option wrapping.
 * @template K The key type
 * @template V The value type
 * @param map The map to search
 * @param key The key to look up
 * @returns The value if found, undefined if not
 */
export function btreeMapGetUnchecked<K, V>(map: BTreeMap<K, V>, key: K): V | undefined {
	return map.entries.get(key);
}

/**
 * Removes a key from the map.
 * @template K The key type
 * @template V The value type
 * @param map The map to remove from
 * @param key The key to remove
 * @returns A tuple of [new map without the key, removed value or undefined]
 */
export function btreeMapRemove<K, V>(map: BTreeMap<K, V>, key: K): [BTreeMap<K, V>, V | undefined] {
	const old = map.entries.get(key);
	const newEntries = new Map(map.entries);
	newEntries.delete(key);
	return [{ tag: "BTreeMap", entries: newEntries }, old];
}

/**
 * Checks if the map contains a key.
 * @template K The key type
 * @template V The value type
 * @param map The map to search
 * @param key The key to look for
 * @returns `true` if the key exists
 */
export function btreeMapContainsKey<K, V>(map: BTreeMap<K, V>, key: K): boolean {
	return map.entries.has(key);
}

/**
 * Returns the number of entries in the map.
 * @template K The key type
 * @template V The value type
 * @param map The map to measure
 * @returns The number of entries
 */
export function btreeMapLen<K, V>(map: BTreeMap<K, V>): number {
	return map.entries.size;
}

/**
 * Checks if the map contains no entries.
 * @template K The key type
 * @template V The value type
 * @param map The map to check
 * @returns `true` if the map is empty
 */
export function btreeMapIsEmpty<K, V>(map: BTreeMap<K, V>): boolean {
	return map.entries.size === 0;
}

/**
 * Creates an empty BTreeMap.
 * @template K The key type
 * @template V The value type
 * @returns An empty BTreeMap
 */
export function btreeMapClear<K, V>(): BTreeMap<K, V> {
	return { tag: "BTreeMap", entries: new Map() };
}

/**
 * Returns an iterator over the map's keys.
 * @template K The key type
 * @template V The value type
 * @param map The map to iterate
 * @returns An iterator over keys
 */
export function btreeMapKeys<K, V>(map: BTreeMap<K, V>): IterableIterator<K> {
	return map.entries.keys();
}

/**
 * Returns an iterator over the map's values.
 * @template K The key type
 * @template V The value type
 * @param map The map to iterate
 * @returns An iterator over values
 */
export function btreeMapValues<K, V>(map: BTreeMap<K, V>): IterableIterator<V> {
	return map.entries.values();
}

/**
 * Returns an iterator over the map's entries as [key, value] pairs.
 * @template K The key type
 * @template V The value type
 * @param map The map to iterate
 * @returns An iterator over entries
 */
export function btreeMapIter<K, V>(map: BTreeMap<K, V>): IterableIterator<[K, V]> {
	return map.entries[Symbol.iterator]();
}

/**
 * Executes a function for each entry (side effects).
 * @template K The key type
 * @template V The value type
 * @param map The map to iterate
 * @param f The function to call for each entry
 */
export function btreeMapForEach<K, V>(map: BTreeMap<K, V>, f: (value: V, key: K) => void): void {
	map.entries.forEach(f);
}

/**
 * Transforms each value using the given function.
 * @template K The key type
 * @template V The input value type
 * @template U The output value type
 * @param map The map to transform
 * @param f The transformation function
 * @returns A new BTreeMap with transformed values
 */
export function btreeMapMap<K, V, U>(map: BTreeMap<K, V>, f: (value: V, key: K) => U): BTreeMap<K, U> {
	const newEntries = new Map<K, U>();
	map.entries.forEach((v, k) => newEntries.set(k, f(v, k)));
	return { tag: "BTreeMap", entries: newEntries };
}

/**
 * Filters entries based on a predicate.
 * @template K The key type
 * @template V The value type
 * @param map The map to filter
 * @param predicate Function that returns true for entries to keep
 * @returns A new BTreeMap with only entries passing the predicate
 */
export function btreeMapFilter<K, V>(map: BTreeMap<K, V>, predicate: (value: V, key: K) => boolean): BTreeMap<K, V> {
	const newEntries = new Map<K, V>();
	map.entries.forEach((v, k) => {
		if (predicate(v, k)) newEntries.set(k, v);
	});
	return { tag: "BTreeMap", entries: newEntries };
}

/**
 * Grouped export of all BTreeMap functions for convenient access.
 *
 * @example
 * ```ts
 * import { BTreeMap } from "@rydshift/mirror/declarative";
 *
 * const map = BTreeMap.create([["name", "Alice"]]);
 * const value = BTreeMap.get(map, "name");
 * ```
 */
export const BTreeMap = {
	create: btreeMapCreate,
	insert: btreeMapInsert,
	get: btreeMapGet,
	getUnchecked: btreeMapGetUnchecked,
	remove: btreeMapRemove,
	containsKey: btreeMapContainsKey,
	len: btreeMapLen,
	isEmpty: btreeMapIsEmpty,
	clear: btreeMapClear,
	keys: btreeMapKeys,
	values: btreeMapValues,
	iter: btreeMapIter,
	forEach: btreeMapForEach,
	map: btreeMapMap,
	filter: btreeMapFilter,
};

/**
 * An ordered set based on a B-Tree, similar to Rust's `BTreeSet<T>`.
 * Note: In this TypeScript implementation, ordering is provided by JS Set insertion order.
 * In Rust, BTreeSet provides sorted value ordering.
 * Stores unique values. All operations return new instances (immutable).
 *
 * @template T The value type
 *
 * @example
 * ```ts
 * const set = btreeSetCreate([1, 2, 3]);
 * const [newSet, wasNew] = btreeSetInsert(set, 4);
 * ```
 */
export interface BTreeSet<T> {
	readonly tag: "BTreeSet";
	readonly values: ReadonlySet<T>;
}

/**
 * Creates a new BTreeSet, optionally from an array of values.
 * @template T The value type
 * @param values Optional array of values (duplicates will be removed)
 * @returns A new BTreeSet
 */
export function btreeSetCreate<T>(values?: T[]): BTreeSet<T> {
	return { tag: "BTreeSet", values: new Set(values) };
}

/**
 * Inserts a value into the set.
 * @template T The value type
 * @param set The set to insert into
 * @param value The value to insert
 * @returns A tuple of [new set with the value, true if value was newly inserted]
 */
export function btreeSetInsert<T>(set: BTreeSet<T>, value: T): [BTreeSet<T>, boolean] {
	const wasPresent = set.values.has(value);
	const newValues = new Set(set.values);
	newValues.add(value);
	return [{ tag: "BTreeSet", values: newValues }, !wasPresent];
}

/**
 * Checks if the set contains a value.
 * @template T The value type
 * @param set The set to search
 * @param value The value to look for
 * @returns `true` if the value exists
 */
export function btreeSetContains<T>(set: BTreeSet<T>, value: T): boolean {
	return set.values.has(value);
}

/**
 * Removes a value from the set.
 * @template T The value type
 * @param set The set to remove from
 * @param value The value to remove
 * @returns A tuple of [new set without the value, true if value was present]
 */
export function btreeSetRemove<T>(set: BTreeSet<T>, value: T): [BTreeSet<T>, boolean] {
	const wasPresent = set.values.has(value);
	const newValues = new Set(set.values);
	newValues.delete(value);
	return [{ tag: "BTreeSet", values: newValues }, wasPresent];
}

/**
 * Returns the number of values in the set.
 * @template T The value type
 * @param set The set to measure
 * @returns The number of values
 */
export function btreeSetLen<T>(set: BTreeSet<T>): number {
	return set.values.size;
}

/**
 * Checks if the set contains no values.
 * @template T The value type
 * @param set The set to check
 * @returns `true` if the set is empty
 */
export function btreeSetIsEmpty<T>(set: BTreeSet<T>): boolean {
	return set.values.size === 0;
}

/**
 * Creates an empty BTreeSet.
 * @template T The value type
 * @returns An empty BTreeSet
 */
export function btreeSetClear<T>(): BTreeSet<T> {
	return { tag: "BTreeSet", values: new Set() };
}

/**
 * Returns an iterator over the set's values.
 * @template T The value type
 * @param set The set to iterate
 * @returns An iterator over values
 */
export function btreeSetIter<T>(set: BTreeSet<T>): IterableIterator<T> {
	return set.values[Symbol.iterator]();
}

/**
 * Executes a function for each value (side effects).
 * @template T The value type
 * @param set The set to iterate
 * @param f The function to call for each value
 */
export function btreeSetForEach<T>(set: BTreeSet<T>, f: (value: T) => void): void {
	set.values.forEach(f);
}

/**
 * Filters values based on a predicate.
 * @template T The value type
 * @param set The set to filter
 * @param predicate Function that returns true for values to keep
 * @returns A new BTreeSet with only values passing the predicate
 */
export function btreeSetFilter<T>(set: BTreeSet<T>, predicate: (value: T) => boolean): BTreeSet<T> {
	const newValues = new Set<T>();
	set.values.forEach(v => {
		if (predicate(v)) newValues.add(v);
	});
	return { tag: "BTreeSet", values: newValues };
}

/**
 * Returns the union of two sets (values in either set).
 * @template T The value type
 * @param a The first set
 * @param b The second set
 * @returns A new BTreeSet containing values from both sets
 */
export function btreeSetUnion<T>(a: BTreeSet<T>, b: BTreeSet<T>): BTreeSet<T> {
	const newValues = new Set(a.values);
	b.values.forEach(v => newValues.add(v));
	return { tag: "BTreeSet", values: newValues };
}

/**
 * Returns the intersection of two sets (values in both sets).
 * @template T The value type
 * @param a The first set
 * @param b The second set
 * @returns A new BTreeSet containing only values present in both sets
 */
export function btreeSetIntersection<T>(a: BTreeSet<T>, b: BTreeSet<T>): BTreeSet<T> {
	const newValues = new Set<T>();
	a.values.forEach(v => {
		if (b.values.has(v)) newValues.add(v);
	});
	return { tag: "BTreeSet", values: newValues };
}

/**
 * Returns the difference of two sets (values in a but not in b).
 * @template T The value type
 * @param a The first set
 * @param b The second set
 * @returns A new BTreeSet containing values in a that are not in b
 */
export function btreeSetDifference<T>(a: BTreeSet<T>, b: BTreeSet<T>): BTreeSet<T> {
	const newValues = new Set<T>();
	a.values.forEach(v => {
		if (!b.values.has(v)) newValues.add(v);
	});
	return { tag: "BTreeSet", values: newValues };
}

/**
 * Grouped export of all BTreeSet functions for convenient access.
 *
 * @example
 * ```ts
 * import { BTreeSet } from "@rydshift/mirror/declarative";
 *
 * const set = BTreeSet.create([1, 2, 3]);
 * const hasTwo = BTreeSet.contains(set, 2);  // true
 * ```
 */
export const BTreeSet = {
	create: btreeSetCreate,
	insert: btreeSetInsert,
	contains: btreeSetContains,
	remove: btreeSetRemove,
	len: btreeSetLen,
	isEmpty: btreeSetIsEmpty,
	clear: btreeSetClear,
	iter: btreeSetIter,
	forEach: btreeSetForEach,
	filter: btreeSetFilter,
	union: btreeSetUnion,
	intersection: btreeSetIntersection,
	difference: btreeSetDifference,
};
