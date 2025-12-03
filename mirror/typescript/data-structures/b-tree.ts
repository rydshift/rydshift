import { Entry } from ".";
import { OccupiedEntry } from ".";
import { VacantEntry } from ".";

export class BTreeMap<K, V> {
	private inner: Map<K, V>;

	constructor(entries?: [K, V][]) {
		this.inner = new Map(entries);
	}

	static new<K, V>(): BTreeMap<K, V> {
		return new BTreeMap();
	}

	insert(key: K, value: V): V | undefined {
		const old = this.inner.get(key);
		this.inner.set(key, value);
		return old;
	}

	get(key: K): V | undefined {
		return this.inner.get(key);
	}

	remove(key: K): V | undefined {
		const old = this.inner.get(key);
		this.inner.delete(key);
		return old;
	}

	containsKey(key: K): boolean {
		return this.inner.has(key);
	}

	len(): number {
		return this.inner.size;
	}

	isEmpty(): boolean {
		return this.inner.size === 0;
	}

	clear(): void {
		this.inner.clear();
	}

	entry(key: K): Entry<K, V> {
		if (this.inner.has(key)) {
			return new OccupiedEntry(this.inner, key, this.inner.get(key)!);
		} else {
			return new VacantEntry(this.inner, key);
		}
	}

	[Symbol.iterator](): Iterator<[K, V]> {
		return this.inner[Symbol.iterator]();
	}
}

export class BTreeSet<T> {
	private inner: Set<T>;

	constructor(values?: T[]) {
		this.inner = new Set(values);
	}

	static new<T>(): BTreeSet<T> {
		return new BTreeSet();
	}

	insert(value: T): boolean {
		const present = this.inner.has(value);
		this.inner.add(value);
		return !present;
	}

	contains(value: T): boolean {
		return this.inner.has(value);
	}

	len(): number {
		return this.inner.size;
	}

	isEmpty(): boolean {
		return this.inner.size === 0;
	}

	remove(value: T): boolean {
		return this.inner.delete(value);
	}

	clear(): void {
		this.inner.clear();
	}

	[Symbol.iterator](): Iterator<T> {
		return this.inner[Symbol.iterator]();
	}
}
