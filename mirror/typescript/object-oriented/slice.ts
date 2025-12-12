import { Vec } from "./vec.js";

/**
 * Immutable slice - borrowed view into contiguous memory.
 * Maps to Rust's `&[T]` type.
 */
export class Slice<T> {
	/** Associated type for Container trait */
	declare readonly Item: T;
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
	find(
		predicate: (value: T, index: number, array: readonly T[]) => boolean,
	): T | undefined {
		return this.inner.find(predicate);
	}

	map<U>(callbackfn: (value: T, index: number, array: readonly T[]) => U): U[] {
		return this.inner.map(callbackfn);
	}

	filter(
		predicate: (value: T, index: number, array: readonly T[]) => boolean,
	): T[] {
		return this.inner.filter(predicate);
	}

	forEach(
		callbackfn: (value: T, index: number, array: readonly T[]) => void,
	): void {
		this.inner.forEach(callbackfn);
	}

	some(
		predicate: (value: T, index: number, array: readonly T[]) => boolean,
	): boolean {
		return this.inner.some(predicate);
	}

	every(
		predicate: (value: T, index: number, array: readonly T[]) => boolean,
	): boolean {
		return this.inner.every(predicate);
	}

	reduce<U>(
		callbackfn: (
			previousValue: U,
			currentValue: T,
			currentIndex: number,
			array: readonly T[],
		) => U,
		initialValue: U,
	): U {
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
