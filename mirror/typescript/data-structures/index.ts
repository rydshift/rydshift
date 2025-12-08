export * from "./mutex.js"
export * from "./slice.js"
export * from "./vec.js"
export * from "./vec-deque.js"
export * from "./binary-heap.js"
export * from "./b-tree.js"
export * from "./hash.js"
export * from "./linked-list.js"


export type Entry<K, V> = OccupiedEntry<K, V> | VacantEntry<K, V>;

export class Option<T> {
	private value: T | undefined;
	private hasValue: boolean;

	constructor(value?: T, hasValue: boolean = false) {
		this.value = value;
		this.hasValue = hasValue;
	}

	static some<T>(value: T): Option<T> {
		return new Option(value, true);
	}

	static none<T>(): Option<T> {
		return new Option<T>(undefined, false);
	}

	isSome(): boolean {
		return this.hasValue;
	}

	isNone(): boolean {
		return !this.hasValue;
	}

	unwrap(): T {
		if (!this.hasValue) {
			throw new Error("called `Option::unwrap()` on a `None` value");
		}
		return this.value as T;
	}

	unwrapOr(defaultValue: T): T {
		return this.hasValue ? (this.value as T) : defaultValue;
	}

	map<U>(f: (value: T) => U): Option<U> {
		if (this.hasValue) {
			return Option.some(f(this.value as T));
		}
		return Option.none();
	}

	unwrapOrDefault(): T {
		if (this.hasValue) {
			return this.value as T;
		}
		// Return type-appropriate default (best effort)
		return "" as unknown as T;
	}
}

export class Result<T, E> {
	private value: T | undefined;
	private error: E | undefined;
	private isSuccess: boolean;

	private constructor(
		value: T | undefined,
		error: E | undefined,
		isSuccess: boolean,
	) {
		this.value = value;
		this.error = error;
		this.isSuccess = isSuccess;
	}

	static ok<T, E>(value: T): Result<T, E> {
		return new Result<T, E>(value, undefined, true);
	}

	static err<T, E>(error: E): Result<T, E> {
		return new Result<T, E>(undefined, error, false);
	}

	isOk(): boolean {
		return this.isSuccess;
	}

	isErr(): boolean {
		return !this.isSuccess;
	}

	unwrap(): T {
		if (!this.isSuccess) {
			throw new Error(
				`called \`Result::unwrap()\` on an \`Err\` value: ${this.error}`,
			);
		}
		return this.value as T;
	}

	unwrapErr(): E {
		if (this.isSuccess) {
			throw new Error(
				`called \`Result::unwrap_err()\` on an \`Ok\` value: ${this.value}`,
			);
		}
		return this.error as E;
	}

	map<U>(f: (value: T) => U): Result<U, E> {
		if (this.isSuccess) {
			return Result.ok(f(this.value as T));
		}
		return Result.err(this.error as E);
	}

	mapErr<F>(f: (error: E) => F): Result<T, F> {
		if (this.isSuccess) {
			return Result.ok(this.value as T);
		}
		return Result.err(f(this.error as E));
	}
}

// Entry API for HashMap and BTreeMap
export interface IMapEntry<K, V> {
	orInsert(defaultValue: V): V;
	orInsertWith(setter: () => V): V;
	key(): K;
}

export class OccupiedEntry<K, V> implements IMapEntry<K, V> {
	private map: Map<K, V>;
	private readonly _key: K;
	private _value: V;

	constructor(map: Map<K, V>, key: K, value: V) {
		this.map = map;
		this._key = key;
		this._value = value;
	}

	orInsert(defaultValue: V): V {
		return this._value;
	}

	orInsertWith(setter: () => V): V {
		return this._value;
	}

	get(): V {
		return this._value;
	}

	getMut(): V {
		return this._value;
	}

	insert(value: V): V {
		const old = this.map.get(this._key);
		this.map.set(this._key, value);
		this._value = value;
		return old!;
	}

	key(): K {
		return this._key;
	}

	remove(): V {
		this.map.delete(this._key);
		return this._value;
	}

	// New methods to reflect Rust's API better
	removeEntry(): [K, V] {
		this.map.delete(this._key);
		return [this._key, this._value];
	}

	intoMut(): V {
		return this._value;
	}

	// Set the value and return a mutable reference to it (in TS, the value itself)
	// This allows `entry.and_modify(|v| *v += 1)` to be simulated.
	andModify(f: (value: V) => void): OccupiedEntry<K, V> {
		f(this._value);
		this.map.set(this._key, this._value); // Ensure map is updated if value is primitive
		return this;
	}
}

export class VacantEntry<K, V> implements IMapEntry<K, V> {
	private map: Map<K, V>;
	private readonly _key: K;

	constructor(map: Map<K, V>, key: K) {
		this.map = map;
		this._key = key;
	}

	orInsert(defaultValue: V): V {
		this.map.set(this._key, defaultValue);
		return defaultValue;
	}

	orInsertWith(setter: () => V): V {
		const value = setter();
		this.map.set(this._key, value);
		return value;
	}

	insert(value: V): V {
		this.map.set(this._key, value);
		return value;
	}

	key(): K {
		return this._key;
	}

	intoKey(): K {
		return this._key;
	}
}
