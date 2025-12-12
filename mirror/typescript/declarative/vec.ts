// Vec - growable array type

export interface Vec<T> {
	readonly tag: "Vec";
	readonly items: T[];
}

export namespace Vec {
	export function create<T>(items?: T[]): Vec<T> {
		return { tag: "Vec", items: items ? [...items] : [] };
	}

	export function from<T>(items: T[]): Vec<T> {
		return { tag: "Vec", items: [...items] };
	}

	export function range(start: number, end: number, inclusive = false): Vec<number> {
		const len = inclusive ? end - start + 1 : end - start;
		return { tag: "Vec", items: Array.from({ length: len }, (_, i) => start + i) };
	}

	export function rangeBigInt(start: number | bigint, end: number | bigint, inclusive = false): Vec<bigint> {
		const s = BigInt(start);
		const e = BigInt(end);
		const len = Number(inclusive ? e - s + 1n : e - s);
		return { tag: "Vec", items: Array.from({ length: len }, (_, i) => s + BigInt(i)) };
	}

	export function push<T>(vec: Vec<T>, ...items: T[]): Vec<T> {
		return { tag: "Vec", items: [...vec.items, ...items] };
	}

	export function pop<T>(vec: Vec<T>): [Vec<T>, T | undefined] {
		if (vec.items.length === 0) return [vec, undefined];
		const items = [...vec.items];
		const popped = items.pop();
		return [{ tag: "Vec", items }, popped];
	}

	export function get<T>(vec: Vec<T>, index: number): T | undefined {
		return vec.items[index];
	}

	export function len<T>(vec: Vec<T>): number {
		return vec.items.length;
	}

	export function isEmpty<T>(vec: Vec<T>): boolean {
		return vec.items.length === 0;
	}

	export function clear<T>(): Vec<T> {
		return { tag: "Vec", items: [] };
	}

	export function insert<T>(vec: Vec<T>, index: number, element: T): Vec<T> {
		if (index > vec.items.length) {
			throw new Error(`index out of bounds: the len is ${vec.items.length} but the index is ${index}`);
		}
		const items = [...vec.items];
		items.splice(index, 0, element);
		return { tag: "Vec", items };
	}

	export function remove<T>(vec: Vec<T>, index: number): [Vec<T>, T] {
		if (index >= vec.items.length) {
			throw new Error(`index out of bounds: the len is ${vec.items.length} but the index is ${index}`);
		}
		const items = [...vec.items];
		const removed = items.splice(index, 1)[0];
		return [{ tag: "Vec", items }, removed];
	}

	export function first<T>(vec: Vec<T>): T | undefined {
		return vec.items[0];
	}

	export function last<T>(vec: Vec<T>): T | undefined {
		return vec.items[vec.items.length - 1];
	}

	export function contains<T>(vec: Vec<T>, value: T): boolean {
		return vec.items.includes(value);
	}

	export function toSlice<T>(vec: Vec<T>): Slice<T> {
		return Slice.from(vec.items);
	}

	export function map<T, U>(vec: Vec<T>, f: (value: T, index: number) => U): Vec<U> {
		return { tag: "Vec", items: vec.items.map(f) };
	}

	export function filter<T>(vec: Vec<T>, predicate: (value: T, index: number) => boolean): Vec<T> {
		return { tag: "Vec", items: vec.items.filter(predicate) };
	}

	export function find<T>(vec: Vec<T>, predicate: (value: T, index: number) => boolean): T | undefined {
		return vec.items.find(predicate);
	}

	export function forEach<T>(vec: Vec<T>, f: (value: T, index: number) => void): void {
		vec.items.forEach(f);
	}

	export function some<T>(vec: Vec<T>, predicate: (value: T, index: number) => boolean): boolean {
		return vec.items.some(predicate);
	}

	export function every<T>(vec: Vec<T>, predicate: (value: T, index: number) => boolean): boolean {
		return vec.items.every(predicate);
	}

	export function reduce<T, U>(vec: Vec<T>, f: (acc: U, value: T, index: number) => U, initial: U): U {
		return vec.items.reduce(f, initial);
	}

	export function slice<T>(vec: Vec<T>, start?: number, end?: number): Vec<T> {
		return { tag: "Vec", items: vec.items.slice(start, end) };
	}

	export function concat<T>(vec: Vec<T>, other: Vec<T>): Vec<T> {
		return { tag: "Vec", items: [...vec.items, ...other.items] };
	}

	export function reverse<T>(vec: Vec<T>): Vec<T> {
		return { tag: "Vec", items: [...vec.items].reverse() };
	}

	export function sort<T>(vec: Vec<T>, compareFn?: (a: T, b: T) => number): Vec<T> {
		return { tag: "Vec", items: [...vec.items].sort(compareFn) };
	}

	export function iter<T>(vec: Vec<T>): IterableIterator<T> {
		return vec.items[Symbol.iterator]();
	}
}

// Slice - immutable view into contiguous memory

export interface Slice<T> {
	readonly tag: "Slice";
	readonly items: readonly T[];
}

export namespace Slice {
	export function from<T>(items: readonly T[]): Slice<T> {
		return { tag: "Slice", items };
	}

	export function get<T>(slice: Slice<T>, index: number): T | undefined {
		return slice.items[index];
	}

	export function len<T>(slice: Slice<T>): number {
		return slice.items.length;
	}

	export function isEmpty<T>(slice: Slice<T>): boolean {
		return slice.items.length === 0;
	}

	export function first<T>(slice: Slice<T>): T | undefined {
		return slice.items[0];
	}

	export function last<T>(slice: Slice<T>): T | undefined {
		return slice.items[slice.items.length - 1];
	}

	export function contains<T>(slice: Slice<T>, value: T): boolean {
		return slice.items.includes(value);
	}

	export function find<T>(slice: Slice<T>, predicate: (value: T, index: number) => boolean): T | undefined {
		return slice.items.find(predicate);
	}

	export function map<T, U>(slice: Slice<T>, f: (value: T, index: number) => U): U[] {
		return slice.items.map(f);
	}

	export function filter<T>(slice: Slice<T>, predicate: (value: T, index: number) => boolean): T[] {
		return slice.items.filter(predicate);
	}

	export function forEach<T>(slice: Slice<T>, f: (value: T, index: number) => void): void {
		slice.items.forEach(f);
	}

	export function some<T>(slice: Slice<T>, predicate: (value: T, index: number) => boolean): boolean {
		return slice.items.some(predicate);
	}

	export function every<T>(slice: Slice<T>, predicate: (value: T, index: number) => boolean): boolean {
		return slice.items.every(predicate);
	}

	export function reduce<T, U>(slice: Slice<T>, f: (acc: U, value: T, index: number) => U, initial: U): U {
		return slice.items.reduce(f, initial);
	}

	export function subslice<T>(slice: Slice<T>, start?: number, end?: number): Slice<T> {
		return { tag: "Slice", items: slice.items.slice(start, end) };
	}

	export function join<T>(slice: Slice<T>, separator?: string): string {
		return slice.items.join(separator);
	}

	export function toVec<T>(slice: Slice<T>): Vec<T> {
		return Vec.from([...slice.items]);
	}

	export function iter<T>(slice: Slice<T>): IterableIterator<T> {
		return slice.items[Symbol.iterator]();
	}
}
