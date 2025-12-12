import { Option } from "./primitives.js";

// HashMap

export interface HashMap<K, V> {
	readonly tag: "HashMap";
	readonly entries: ReadonlyMap<K, V>;
}

export namespace HashMap {
	export function create<K, V>(entries?: [K, V][]): HashMap<K, V> {
		return { tag: "HashMap", entries: new Map(entries) };
	}

	export function insert<K, V>(map: HashMap<K, V>, key: K, value: V): [HashMap<K, V>, V | undefined] {
		const old = map.entries.get(key);
		const newEntries = new Map(map.entries);
		newEntries.set(key, value);
		return [{ tag: "HashMap", entries: newEntries }, old];
	}

	export function get<K, V>(map: HashMap<K, V>, key: K): Option<V> {
		const value = map.entries.get(key);
		return value !== undefined ? Option.some(value) : Option.none();
	}

	export function getUnchecked<K, V>(map: HashMap<K, V>, key: K): V | undefined {
		return map.entries.get(key);
	}

	export function remove<K, V>(map: HashMap<K, V>, key: K): [HashMap<K, V>, V | undefined] {
		const old = map.entries.get(key);
		const newEntries = new Map(map.entries);
		newEntries.delete(key);
		return [{ tag: "HashMap", entries: newEntries }, old];
	}

	export function containsKey<K, V>(map: HashMap<K, V>, key: K): boolean {
		return map.entries.has(key);
	}

	export function len<K, V>(map: HashMap<K, V>): number {
		return map.entries.size;
	}

	export function isEmpty<K, V>(map: HashMap<K, V>): boolean {
		return map.entries.size === 0;
	}

	export function clear<K, V>(): HashMap<K, V> {
		return { tag: "HashMap", entries: new Map() };
	}

	export function keys<K, V>(map: HashMap<K, V>): IterableIterator<K> {
		return map.entries.keys();
	}

	export function values<K, V>(map: HashMap<K, V>): IterableIterator<V> {
		return map.entries.values();
	}

	export function iter<K, V>(map: HashMap<K, V>): IterableIterator<[K, V]> {
		return map.entries[Symbol.iterator]();
	}

	export function forEach<K, V>(map: HashMap<K, V>, f: (value: V, key: K) => void): void {
		map.entries.forEach(f);
	}

	export function map<K, V, U>(map: HashMap<K, V>, f: (value: V, key: K) => U): HashMap<K, U> {
		const newEntries = new Map<K, U>();
		map.entries.forEach((v, k) => newEntries.set(k, f(v, k)));
		return { tag: "HashMap", entries: newEntries };
	}

	export function filter<K, V>(map: HashMap<K, V>, predicate: (value: V, key: K) => boolean): HashMap<K, V> {
		const newEntries = new Map<K, V>();
		map.entries.forEach((v, k) => {
			if (predicate(v, k)) newEntries.set(k, v);
		});
		return { tag: "HashMap", entries: newEntries };
	}
}

// HashSet

export interface HashSet<T> {
	readonly tag: "HashSet";
	readonly values: ReadonlySet<T>;
}

export namespace HashSet {
	export function create<T>(values?: T[]): HashSet<T> {
		return { tag: "HashSet", values: new Set(values) };
	}

	export function insert<T>(set: HashSet<T>, value: T): [HashSet<T>, boolean] {
		const wasPresent = set.values.has(value);
		const newValues = new Set(set.values);
		newValues.add(value);
		return [{ tag: "HashSet", values: newValues }, !wasPresent];
	}

	export function contains<T>(set: HashSet<T>, value: T): boolean {
		return set.values.has(value);
	}

	export function remove<T>(set: HashSet<T>, value: T): [HashSet<T>, boolean] {
		const wasPresent = set.values.has(value);
		const newValues = new Set(set.values);
		newValues.delete(value);
		return [{ tag: "HashSet", values: newValues }, wasPresent];
	}

	export function len<T>(set: HashSet<T>): number {
		return set.values.size;
	}

	export function isEmpty<T>(set: HashSet<T>): boolean {
		return set.values.size === 0;
	}

	export function clear<T>(): HashSet<T> {
		return { tag: "HashSet", values: new Set() };
	}

	export function iter<T>(set: HashSet<T>): IterableIterator<T> {
		return set.values[Symbol.iterator]();
	}

	export function forEach<T>(set: HashSet<T>, f: (value: T) => void): void {
		set.values.forEach(f);
	}

	export function filter<T>(set: HashSet<T>, predicate: (value: T) => boolean): HashSet<T> {
		const newValues = new Set<T>();
		set.values.forEach(v => {
			if (predicate(v)) newValues.add(v);
		});
		return { tag: "HashSet", values: newValues };
	}

	export function union<T>(a: HashSet<T>, b: HashSet<T>): HashSet<T> {
		const newValues = new Set(a.values);
		b.values.forEach(v => newValues.add(v));
		return { tag: "HashSet", values: newValues };
	}

	export function intersection<T>(a: HashSet<T>, b: HashSet<T>): HashSet<T> {
		const newValues = new Set<T>();
		a.values.forEach(v => {
			if (b.values.has(v)) newValues.add(v);
		});
		return { tag: "HashSet", values: newValues };
	}

	export function difference<T>(a: HashSet<T>, b: HashSet<T>): HashSet<T> {
		const newValues = new Set<T>();
		a.values.forEach(v => {
			if (!b.values.has(v)) newValues.add(v);
		});
		return { tag: "HashSet", values: newValues };
	}
}

// BTreeMap (same API as HashMap, different semantics in Rust)

export interface BTreeMap<K, V> {
	readonly tag: "BTreeMap";
	readonly entries: ReadonlyMap<K, V>;
}

export namespace BTreeMap {
	export function create<K, V>(entries?: [K, V][]): BTreeMap<K, V> {
		return { tag: "BTreeMap", entries: new Map(entries) };
	}

	export function insert<K, V>(map: BTreeMap<K, V>, key: K, value: V): [BTreeMap<K, V>, V | undefined] {
		const old = map.entries.get(key);
		const newEntries = new Map(map.entries);
		newEntries.set(key, value);
		return [{ tag: "BTreeMap", entries: newEntries }, old];
	}

	export function get<K, V>(map: BTreeMap<K, V>, key: K): Option<V> {
		const value = map.entries.get(key);
		return value !== undefined ? Option.some(value) : Option.none();
	}

	export function getUnchecked<K, V>(map: BTreeMap<K, V>, key: K): V | undefined {
		return map.entries.get(key);
	}

	export function remove<K, V>(map: BTreeMap<K, V>, key: K): [BTreeMap<K, V>, V | undefined] {
		const old = map.entries.get(key);
		const newEntries = new Map(map.entries);
		newEntries.delete(key);
		return [{ tag: "BTreeMap", entries: newEntries }, old];
	}

	export function containsKey<K, V>(map: BTreeMap<K, V>, key: K): boolean {
		return map.entries.has(key);
	}

	export function len<K, V>(map: BTreeMap<K, V>): number {
		return map.entries.size;
	}

	export function isEmpty<K, V>(map: BTreeMap<K, V>): boolean {
		return map.entries.size === 0;
	}

	export function clear<K, V>(): BTreeMap<K, V> {
		return { tag: "BTreeMap", entries: new Map() };
	}

	export function keys<K, V>(map: BTreeMap<K, V>): IterableIterator<K> {
		return map.entries.keys();
	}

	export function values<K, V>(map: BTreeMap<K, V>): IterableIterator<V> {
		return map.entries.values();
	}

	export function iter<K, V>(map: BTreeMap<K, V>): IterableIterator<[K, V]> {
		return map.entries[Symbol.iterator]();
	}

	export function forEach<K, V>(map: BTreeMap<K, V>, f: (value: V, key: K) => void): void {
		map.entries.forEach(f);
	}

	export function map<K, V, U>(map: BTreeMap<K, V>, f: (value: V, key: K) => U): BTreeMap<K, U> {
		const newEntries = new Map<K, U>();
		map.entries.forEach((v, k) => newEntries.set(k, f(v, k)));
		return { tag: "BTreeMap", entries: newEntries };
	}

	export function filter<K, V>(map: BTreeMap<K, V>, predicate: (value: V, key: K) => boolean): BTreeMap<K, V> {
		const newEntries = new Map<K, V>();
		map.entries.forEach((v, k) => {
			if (predicate(v, k)) newEntries.set(k, v);
		});
		return { tag: "BTreeMap", entries: newEntries };
	}
}

// BTreeSet

export interface BTreeSet<T> {
	readonly tag: "BTreeSet";
	readonly values: ReadonlySet<T>;
}

export namespace BTreeSet {
	export function create<T>(values?: T[]): BTreeSet<T> {
		return { tag: "BTreeSet", values: new Set(values) };
	}

	export function insert<T>(set: BTreeSet<T>, value: T): [BTreeSet<T>, boolean] {
		const wasPresent = set.values.has(value);
		const newValues = new Set(set.values);
		newValues.add(value);
		return [{ tag: "BTreeSet", values: newValues }, !wasPresent];
	}

	export function contains<T>(set: BTreeSet<T>, value: T): boolean {
		return set.values.has(value);
	}

	export function remove<T>(set: BTreeSet<T>, value: T): [BTreeSet<T>, boolean] {
		const wasPresent = set.values.has(value);
		const newValues = new Set(set.values);
		newValues.delete(value);
		return [{ tag: "BTreeSet", values: newValues }, wasPresent];
	}

	export function len<T>(set: BTreeSet<T>): number {
		return set.values.size;
	}

	export function isEmpty<T>(set: BTreeSet<T>): boolean {
		return set.values.size === 0;
	}

	export function clear<T>(): BTreeSet<T> {
		return { tag: "BTreeSet", values: new Set() };
	}

	export function iter<T>(set: BTreeSet<T>): IterableIterator<T> {
		return set.values[Symbol.iterator]();
	}

	export function forEach<T>(set: BTreeSet<T>, f: (value: T) => void): void {
		set.values.forEach(f);
	}

	export function filter<T>(set: BTreeSet<T>, predicate: (value: T) => boolean): BTreeSet<T> {
		const newValues = new Set<T>();
		set.values.forEach(v => {
			if (predicate(v)) newValues.add(v);
		});
		return { tag: "BTreeSet", values: newValues };
	}

	export function union<T>(a: BTreeSet<T>, b: BTreeSet<T>): BTreeSet<T> {
		const newValues = new Set(a.values);
		b.values.forEach(v => newValues.add(v));
		return { tag: "BTreeSet", values: newValues };
	}

	export function intersection<T>(a: BTreeSet<T>, b: BTreeSet<T>): BTreeSet<T> {
		const newValues = new Set<T>();
		a.values.forEach(v => {
			if (b.values.has(v)) newValues.add(v);
		});
		return { tag: "BTreeSet", values: newValues };
	}

	export function difference<T>(a: BTreeSet<T>, b: BTreeSet<T>): BTreeSet<T> {
		const newValues = new Set<T>();
		a.values.forEach(v => {
			if (!b.values.has(v)) newValues.add(v);
		});
		return { tag: "BTreeSet", values: newValues };
	}
}
