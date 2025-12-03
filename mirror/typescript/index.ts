export enum Ordering {
	Less = -1,
	Equal = 0,
	Greater = 1,
}

export interface Add<T> {
	add(self: T, other: T): T;
}

export interface Sub<T> {
	sub(self: T, other: T): T;
}

export interface Mul<T> {
	mul(self: T, other: T): T;
}

export interface Div<T> {
	div(self: T, other: T): T;
}

export interface Rem<T> {
	rem(self: T, other: T): T;
}

export interface Neg<T> {
	neg(self: T): T;
}

export interface Not<T> {
	not(self: T): T;
}

export interface BitAnd<T> {
	bitAnd(self: T, other: T): T;
}

export interface BitOr<T> {
	bitOr(self: T, other: T): T;
}

export interface BitXor<T> {
	bitXor(self: T, other: T): T;
}

export interface Shl<T> {
	shl(self: T, other: T): T;
}

export interface Shr<T> {
	shr(self: T, other: T): T;
}

export interface Clone<T> {
	clone(self: T): T;
}

export interface Debug<T> {
	debug(self: T): string;
}

export interface Display<T> {
	display(self: T): string;
}

export interface PartialEq<T> {
	eq(self: T, other: T): boolean;
	ne(self: T, other: T): boolean;
}

export interface Eq<T> extends PartialEq<T> {}

export interface PartialOrd<T> extends PartialEq<T> {
	partialCmp(self: T, other: T): Option<Ordering>;
	lt(self: T, other: T): boolean;
	le(self: T, other: T): boolean;
	gt(self: T, other: T): boolean;
	ge(self: T, other: T): boolean;
}

export interface Ord<T> extends Eq<T>, PartialOrd<T> {
	cmp(self: T, other: T): Ordering;
	max(self: T, other: T): T;
	min(self: T, other: T): T;
	clamp(self: T, min: T, max: T): T;
}

export interface Hasher {
	finish(): bigint;
	write(bytes: Uint8Array): void;
}

export interface Hash<T> {
	hash(self: T, state: Hasher): void;
}

export class Vec<T> {
	[index: number]: T;
	private inner: T[];

	constructor(elements?: T[]) {
		this.inner = elements ? [...elements] : [];
		// Return a Proxy to enable bracket notation (vec[0], vec[0] = value)
		return new Proxy(this, {
			get(target, prop) {
				if (typeof prop === "string" && /^\d+$/.test(prop)) {
					return target.inner[Number(prop)];
				}
				return (target as any)[prop];
			},
			set(target, prop, value) {
				if (typeof prop === "string" && /^\d+$/.test(prop)) {
					target.inner[Number(prop)] = value;
					return true;
				}
				(target as any)[prop] = value;
				return true;
			},
		});
	}

	static new<T>(): Vec<T> {
		return new Vec<T>();
	}

	static from<T>(elements: T[]): Vec<T> {
		return new Vec<T>(elements);
	}

	static range(start: number, end: number, inclusive = false): Vec<number> {
		const len = inclusive ? end - start + 1 : end - start;
		return new Vec(Array.from({ length: len }, (_, i) => start + i));
	}

	static rangeBigInt(start: number | bigint, end: number | bigint, inclusive = false): Vec<bigint> {
		const s = BigInt(start);
		const e = BigInt(end);
		const len = Number(inclusive ? e - s + 1n : e - s);
		return new Vec(Array.from({ length: len }, (_, i) => s + BigInt(i)));
	}

	push(value: T): void {
		this.inner.push(value);
	}

	pop(): T | undefined {
		return this.inner.pop();
	}

	get(index: number): T | undefined {
		return this.inner[index];
	}

	len(): number {
		return this.inner.length;
	}

	isEmpty(): boolean {
		return this.inner.length === 0;
	}

	clear(): void {
		this.inner = [];
	}

	insert(index: number, element: T): void {
		if (index > this.inner.length) {
			throw new Error(
				`index out of bounds: the len is ${this.inner.length} but the index is ${index}`,
			);
		}
		this.inner.splice(index, 0, element);
	}

	remove(index: number): T {
		if (index >= this.inner.length) {
			throw new Error(
				`index out of bounds: the len is ${this.inner.length} but the index is ${index}`,
			);
		}
		return this.inner.splice(index, 1)[0];
	}

	asSlice(): Slice<T> {
		return new Slice(this.inner);
	}

	first(): T | undefined {
		return this.inner[0];
	}

	last(): T | undefined {
		return this.inner[this.inner.length - 1];
	}

	contains(value: T): boolean {
		return this.inner.includes(value);
	}

	toVec(): Vec<T> {
		return this;
	}

	// Iterator methods - delegate to inner array
	find(predicate: (value: T, index: number, array: T[]) => boolean): T | undefined {
		return this.inner.find(predicate);
	}

	map<U>(callbackfn: (value: T, index: number, array: T[]) => U): U[] {
		return this.inner.map(callbackfn);
	}

	filter(predicate: (value: T, index: number, array: T[]) => boolean): T[] {
		return this.inner.filter(predicate);
	}

	forEach(callbackfn: (value: T, index: number, array: T[]) => void): void {
		this.inner.forEach(callbackfn);
	}

	some(predicate: (value: T, index: number, array: T[]) => boolean): boolean {
		return this.inner.some(predicate);
	}

	every(predicate: (value: T, index: number, array: T[]) => boolean): boolean {
		return this.inner.every(predicate);
	}

	reduce<U>(callbackfn: (previousValue: U, currentValue: T, currentIndex: number, array: T[]) => U, initialValue: U): U {
		return this.inner.reduce(callbackfn, initialValue);
	}

	slice(start?: number, end?: number): T[] {
		return this.inner.slice(start, end);
	}

	concat(...items: (T | T[])[]): T[] {
		return this.inner.concat(...items);
	}

	flat<D extends number = 1>(depth?: D): T extends Vec<infer U> ? Vec<U> : T extends readonly (infer U)[] ? Vec<U> : Vec<T> {
		return Vec.from(this.inner.flat(depth)) as any;
	}

	join(separator?: string): string {
		return this.inner.join(separator);
	}

	reverse(): T[] {
		return this.inner.reverse();
	}

	sort(compareFn?: (a: T, b: T) => number): T[] {
		return this.inner.sort(compareFn);
	}

	// Make Vec iterable
	[Symbol.iterator](): Iterator<T> {
		return this.inner[Symbol.iterator]();
	}
}

/**
 * Immutable slice - borrowed view into contiguous memory.
 * Maps to Rust's `&[T]` type.
 */
export class Slice<T> {
	private readonly inner: readonly T[];

	constructor(elements: readonly T[]) {
		this.inner = elements;
	}

	static from<T>(elements: readonly T[]): Slice<T> {
		return new Slice<T>(elements);
	}

	get(index: number): T | undefined {
		return this.inner[index];
	}

	len(): number {
		return this.inner.length;
	}

	isEmpty(): boolean {
		return this.inner.length === 0;
	}

	first(): T | undefined {
		return this.inner[0];
	}

	last(): T | undefined {
		return this.inner[this.inner.length - 1];
	}

	contains(value: T): boolean {
		return this.inner.includes(value);
	}

	// Iterator methods
	find(predicate: (value: T, index: number, array: readonly T[]) => boolean): T | undefined {
		return this.inner.find(predicate);
	}

	map<U>(callbackfn: (value: T, index: number, array: readonly T[]) => U): U[] {
		return this.inner.map(callbackfn);
	}

	filter(predicate: (value: T, index: number, array: readonly T[]) => boolean): T[] {
		return this.inner.filter(predicate);
	}

	forEach(callbackfn: (value: T, index: number, array: readonly T[]) => void): void {
		this.inner.forEach(callbackfn);
	}

	some(predicate: (value: T, index: number, array: readonly T[]) => boolean): boolean {
		return this.inner.some(predicate);
	}

	every(predicate: (value: T, index: number, array: readonly T[]) => boolean): boolean {
		return this.inner.every(predicate);
	}

	reduce<U>(callbackfn: (previousValue: U, currentValue: T, currentIndex: number, array: readonly T[]) => U, initialValue: U): U {
		return this.inner.reduce(callbackfn, initialValue);
	}

	slice(start?: number, end?: number): T[] {
		return this.inner.slice(start, end);
	}

	join(separator?: string): string {
		return this.inner.join(separator);
	}

	// Convert to owned Vec
	toVec(): Vec<T> {
		return Vec.from([...this.inner]);
	}

	// Make Slice iterable
	[Symbol.iterator](): Iterator<T> {
		return this.inner[Symbol.iterator]();
	}
}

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
}

export class Result<T, E> {
	private value: T | undefined;
	private error: E | undefined;
	private isSuccess: boolean;

	private constructor(value: T | undefined, error: E | undefined, isSuccess: boolean) {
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
			throw new Error(`called \`Result::unwrap()\` on an \`Err\` value: ${this.error}`);
		}
		return this.value as T;
	}

	unwrapErr(): E {
		if (this.isSuccess) {
			throw new Error(`called \`Result::unwrap_err()\` on an \`Ok\` value: ${this.value}`);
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

export type Entry<K, V> = OccupiedEntry<K, V> | VacantEntry<K, V>;

export class HashMap<K, V> {
	private inner: Map<K, V>;

	constructor(entries?: [K, V][]) {
		this.inner = new Map(entries);
	}

	static new<K, V>(): HashMap<K, V> {
		return new HashMap();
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

export class HashSet<T> {
	private inner: Set<T>;

	constructor(values?: T[]) {
		this.inner = new Set(values);
	}

	static new<T>(): HashSet<T> {
		return new HashSet();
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

export class VecDeque<T> {
	private inner: T[];

	constructor(elements?: T[]) {
		this.inner = elements ? [...elements] : [];
	}

	static new<T>(): VecDeque<T> {
		return new VecDeque();
	}

	pushBack(value: T): void {
		this.inner.push(value);
	}

	pushFront(value: T): void {
		this.inner.unshift(value);
	}

	popBack(): T | undefined {
		return this.inner.pop();
	}

	popFront(): T | undefined {
		return this.inner.shift();
	}

	len(): number {
		return this.inner.length;
	}

	isEmpty(): boolean {
		return this.inner.length === 0;
	}

	clear(): void {
		this.inner = [];
	}

	contains(x: T): boolean {
		return this.inner.includes(x);
	}

	front(): T | undefined {
		return this.inner[0];
	}

	back(): T | undefined {
		return this.inner[this.inner.length - 1];
	}

	asSlice(): T[] {
		return this.inner;
	}

	// Iterator methods
	find(predicate: (value: T, index: number, array: T[]) => boolean): T | undefined {
		return this.inner.find(predicate);
	}

	map<U>(callbackfn: (value: T, index: number, array: T[]) => U): U[] {
		return this.inner.map(callbackfn);
	}

	filter(predicate: (value: T, index: number, array: T[]) => boolean): T[] {
		return this.inner.filter(predicate);
	}

	forEach(callbackfn: (value: T, index: number, array: T[]) => void): void {
		this.inner.forEach(callbackfn);
	}

	[Symbol.iterator](): Iterator<T> {
		return this.inner[Symbol.iterator]();
	}
}

export class LinkedList<T> {
	private inner: T[];

	constructor(elements?: T[]) {
		this.inner = elements ? [...elements] : [];
	}

	static new<T>(): LinkedList<T> {
		return new LinkedList();
	}

	pushBack(value: T): void {
		this.inner.push(value);
	}

	pushFront(value: T): void {
		this.inner.unshift(value);
	}

	popBack(): T | undefined {
		return this.inner.pop();
	}

	popFront(): T | undefined {
		return this.inner.shift();
	}

	len(): number {
		return this.inner.length;
	}

	isEmpty(): boolean {
		return this.inner.length === 0;
	}

	clear(): void {
		this.inner = [];
	}

	contains(x: T): boolean {
		return this.inner.includes(x);
	}

	asSlice(): T[] {
		return this.inner;
	}

	// Iterator methods
	find(predicate: (value: T, index: number, array: T[]) => boolean): T | undefined {
		return this.inner.find(predicate);
	}

	map<U>(callbackfn: (value: T, index: number, array: T[]) => U): U[] {
		return this.inner.map(callbackfn);
	}

	filter(predicate: (value: T, index: number, array: T[]) => boolean): T[] {
		return this.inner.filter(predicate);
	}

	forEach(callbackfn: (value: T, index: number, array: T[]) => void): void {
		this.inner.forEach(callbackfn);
	}

	[Symbol.iterator](): Iterator<T> {
		return this.inner[Symbol.iterator]();
	}
}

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

export class BinaryHeap<T> {
	private inner: T[];

	constructor(elements?: T[]) {
		this.inner = elements ? [...elements] : [];
		this.heapify();
	}

	static new<T>(): BinaryHeap<T> {
		return new BinaryHeap();
	}

	push(value: T): void {
		this.inner.push(value);
		this.bubbleUp(this.inner.length - 1);
	}

	pop(): T | undefined {
		if (this.inner.length === 0) return undefined;
		this.swap(0, this.inner.length - 1);
		const result = this.inner.pop();
		this.bubbleDown(0);
		return result;
	}

	peek(): T | undefined {
		return this.inner[0];
	}

	len(): number {
		return this.inner.length;
	}

	isEmpty(): boolean {
		return this.inner.length === 0;
	}

	clear(): void {
		this.inner = [];
	}

	private heapify(): void {
		for (let i = Math.floor(this.inner.length / 2) - 1; i >= 0; i--) {
			this.bubbleDown(i);
		}
	}

	private bubbleUp(index: number): void {
		while (index > 0) {
			const parentIndex = Math.floor((index - 1) / 2);
			if (this.compare(this.inner[index], this.inner[parentIndex]) <= 0) break;
			this.swap(index, parentIndex);
			index = parentIndex;
		}
	}

	private bubbleDown(index: number): void {
		while (true) {
			let swapIndex = -1;
			const leftChild = 2 * index + 1;
			const rightChild = 2 * index + 2;

			if (leftChild < this.inner.length) {
				if (this.compare(this.inner[leftChild], this.inner[index]) > 0) {
					swapIndex = leftChild;
				}
			}

			if (rightChild < this.inner.length) {
				const candidate = swapIndex === -1 ? index : swapIndex;
				if (this.compare(this.inner[rightChild], this.inner[candidate]) > 0) {
					swapIndex = rightChild;
				}
			}

			if (swapIndex === -1) break;
			this.swap(index, swapIndex);
			index = swapIndex;
		}
	}

	private swap(i: number, j: number): void {
		const temp = this.inner[i];
		this.inner[i] = this.inner[j];
		this.inner[j] = temp;
	}

	private compare(a: any, b: any): number {
		if (a > b) return 1;
		if (a < b) return -1;
		return 0;
	}
}
