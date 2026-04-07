export * from "./mutex.js"
export * from "./slice.js"
export * from "./vec.js"
export * from "./vec-deque.js"
export * from "./binary-heap.js"
export * from "./b-tree.js"
export * from "./hash.js"
export * from "./linked-list.js"
export * from "./primitives.js"


export type Entry<K, V> = OccupiedEntry<K, V> | VacantEntry<K, V>;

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
