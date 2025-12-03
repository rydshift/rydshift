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
	find(
		predicate: (value: T, index: number, array: T[]) => boolean,
	): T | undefined {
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
