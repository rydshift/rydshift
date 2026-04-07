import { Slice } from "./slice.js";

export class Vec<T> extends Array<T> {
	/** Associated type for Container trait */
	declare readonly Item: T;

	constructor(elements?: T[]) {
		if (elements) {
			super(...elements);
		} else {
			super();
		}
	}

	// Ensure map/filter etc return Array, not Vec, to avoid constructor issues
	static get [Symbol.species](): ArrayConstructor {
		return Array;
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

	static rangeBigInt(
		start: number | bigint,
		end: number | bigint,
		inclusive = false,
	): Vec<bigint> {
		const s = BigInt(start);
		const e = BigInt(end);
		const len = Number(inclusive ? e - s + 1n : e - s);
		return new Vec(Array.from({ length: len }, (_, i) => s + BigInt(i)));
	}

	push(...items: T[]): number {
		return super.push(...items);
	}

	pop(): T | undefined {
		return super.pop();
	}

	get(index: number): T | undefined {
		return this[index];
	}

	len(): number {
		return this.length;
	}

	isEmpty(): boolean {
		return this.length === 0;
	}

	clear(): void {
		this.length = 0;
	}

	insert(index: number, element: T): void {
		if (index > this.length) {
			throw new Error(
				`index out of bounds: the len is ${this.length} but the index is ${index}`,
			);
		}
		this.splice(index, 0, element);
	}

	remove(index: number): T {
		if (index >= this.length) {
			throw new Error(
				`index out of bounds: the len is ${this.length} but the index is ${index}`,
			);
		}
		return this.splice(index, 1)[0];
	}

	asSlice(): Slice<T> {
		return new Slice(this);
	}

	first(): T | undefined {
		return this[0];
	}

	last(): T | undefined {
		return this[this.length - 1];
	}

	contains(value: T): boolean {
		return this.includes(value);
	}

	toVec(): Vec<T> {
		return this;
	}
}
