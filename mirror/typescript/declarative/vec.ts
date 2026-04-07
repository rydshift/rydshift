/**
 * A growable array type, similar to Rust's `Vec<T>`.
 * Provides immutable operations that return new Vec instances.
 *
 * @template T The type of elements in the vector
 *
 * @example
 * ```ts
 * const vec = vecCreate([1, 2, 3]);
 * const pushed = vecPush(vec, 4, 5);
 * console.log(pushed.items); // [1, 2, 3, 4, 5]
 * ```
 */
export interface Vec<T> {
	readonly tag: "Vec";
	readonly items: T[];
}

/**
 * Creates a new Vec, optionally from an existing array.
 * @template T The element type
 * @param items Optional array to initialize from (will be copied)
 * @returns A new Vec
 *
 * @example
 * ```ts
 * const empty = vecCreate<number>();     // Vec with no items
 * const filled = vecCreate([1, 2, 3]);   // Vec with items
 * ```
 */
export function vecCreate<T>(items?: T[]): Vec<T> {
	return { tag: "Vec", items: items ? [...items] : [] };
}

/**
 * Creates a Vec from an array, copying the elements.
 * @template T The element type
 * @param items The array to copy from
 * @returns A new Vec containing the elements
 */
export function vecFrom<T>(items: T[]): Vec<T> {
	return { tag: "Vec", items: [...items] };
}

/**
 * Creates a Vec containing a range of numbers.
 * @param start The starting number (inclusive)
 * @param end The ending number (exclusive by default)
 * @param inclusive Whether to include the end number
 * @returns A Vec containing the range
 *
 * @example
 * ```ts
 * vecRange(0, 5);           // [0, 1, 2, 3, 4]
 * vecRange(0, 5, true);     // [0, 1, 2, 3, 4, 5]
 * vecRange(1, 4);           // [1, 2, 3]
 * ```
 */
export function vecRange(start: number, end: number, inclusive = false): Vec<number> {
	const len = inclusive ? end - start + 1 : end - start;
	return { tag: "Vec", items: Array.from({ length: len }, (_, i) => start + i) };
}

/**
 * Creates a Vec containing a range of BigInt values.
 * @param start The starting number (inclusive)
 * @param end The ending number (exclusive by default)
 * @param inclusive Whether to include the end number
 * @returns A Vec containing the range as BigInts
 */
export function vecRangeBigInt(start: number | bigint, end: number | bigint, inclusive = false): Vec<bigint> {
	const s = BigInt(start);
	const e = BigInt(end);
	const len = Number(inclusive ? e - s + 1n : e - s);
	return { tag: "Vec", items: Array.from({ length: len }, (_, i) => s + BigInt(i)) };
}

/**
 * Appends one or more elements to the end of a Vec.
 * @template T The element type
 * @param vec The Vec to append to
 * @param items The items to append
 * @returns A new Vec with the items appended
 *
 * @example
 * ```ts
 * const vec = vecCreate([1, 2]);
 * vecPush(vec, 3, 4); // Vec with [1, 2, 3, 4]
 * ```
 */
export function vecPush<T>(vec: Vec<T>, ...items: T[]): Vec<T> {
	return { tag: "Vec", items: [...vec.items, ...items] };
}

/**
 * Removes the last element from a Vec.
 * @template T The element type
 * @param vec The Vec to pop from
 * @returns A tuple of [new Vec without last element, the popped element or undefined]
 *
 * @example
 * ```ts
 * const [newVec, popped] = vecPop(vecCreate([1, 2, 3]));
 * // newVec.items = [1, 2], popped = 3
 * ```
 */
export function vecPop<T>(vec: Vec<T>): [Vec<T>, T | undefined] {
	if (vec.items.length === 0) return [vec, undefined];
	const items = [...vec.items];
	const popped = items.pop();
	return [{ tag: "Vec", items }, popped];
}

/**
 * Gets an element at the specified index.
 * @template T The element type
 * @param vec The Vec to index into
 * @param index The index to access
 * @returns The element at the index, or undefined if out of bounds
 */
export function vecGet<T>(vec: Vec<T>, index: number): T | undefined {
	return vec.items[index];
}

/**
 * Returns the number of elements in the Vec.
 * @template T The element type
 * @param vec The Vec to measure
 * @returns The length of the Vec
 */
export function vecLen<T>(vec: Vec<T>): number {
	return vec.items.length;
}

/**
 * Checks if the Vec contains no elements.
 * @template T The element type
 * @param vec The Vec to check
 * @returns `true` if the Vec is empty
 */
export function vecIsEmpty<T>(vec: Vec<T>): boolean {
	return vec.items.length === 0;
}

/**
 * Creates an empty Vec.
 * @template T The element type
 * @returns An empty Vec
 */
export function vecClear<T>(): Vec<T> {
	return { tag: "Vec", items: [] };
}

/**
 * Inserts an element at the specified index, shifting subsequent elements right.
 * @template T The element type
 * @param vec The Vec to insert into
 * @param index The index to insert at
 * @param element The element to insert
 * @returns A new Vec with the element inserted
 * @throws Error if index is out of bounds
 *
 * @example
 * ```ts
 * const vec = vecCreate([1, 3]);
 * vecInsert(vec, 1, 2); // Vec with [1, 2, 3]
 * ```
 */
export function vecInsert<T>(vec: Vec<T>, index: number, element: T): Vec<T> {
	if (index > vec.items.length) {
		throw new Error(`index out of bounds: the len is ${vec.items.length} but the index is ${index}`);
	}
	const items = [...vec.items];
	items.splice(index, 0, element);
	return { tag: "Vec", items };
}

/**
 * Removes and returns the element at the specified index, shifting subsequent elements left.
 * @template T The element type
 * @param vec The Vec to remove from
 * @param index The index to remove
 * @returns A tuple of [new Vec without the element, the removed element]
 * @throws Error if index is out of bounds
 */
export function vecRemove<T>(vec: Vec<T>, index: number): [Vec<T>, T] {
	if (index >= vec.items.length) {
		throw new Error(`index out of bounds: the len is ${vec.items.length} but the index is ${index}`);
	}
	const items = [...vec.items];
	const removed = items.splice(index, 1)[0];
	return [{ tag: "Vec", items }, removed];
}

/**
 * Returns the first element of the Vec.
 * @template T The element type
 * @param vec The Vec to access
 * @returns The first element, or undefined if empty
 */
export function vecFirst<T>(vec: Vec<T>): T | undefined {
	return vec.items[0];
}

/**
 * Returns the last element of the Vec.
 * @template T The element type
 * @param vec The Vec to access
 * @returns The last element, or undefined if empty
 */
export function vecLast<T>(vec: Vec<T>): T | undefined {
	return vec.items[vec.items.length - 1];
}

/**
 * Checks if the Vec contains a specific value.
 * @template T The element type
 * @param vec The Vec to search
 * @param value The value to look for
 * @returns `true` if the value is found
 */
export function vecContains<T>(vec: Vec<T>, value: T): boolean {
	return vec.items.includes(value);
}

/**
 * Converts a Vec to a Slice (immutable view).
 * @template T The element type
 * @param vec The Vec to convert
 * @returns A Slice viewing the same elements
 */
export function vecToSlice<T>(vec: Vec<T>): Slice<T> {
	return sliceFrom(vec.items);
}

/**
 * Transforms each element using the given function.
 * @template T The input element type
 * @template U The output element type
 * @param vec The Vec to transform
 * @param f The transformation function
 * @returns A new Vec with transformed elements
 *
 * @example
 * ```ts
 * vecMap(vecCreate([1, 2, 3]), n => n * 2); // Vec with [2, 4, 6]
 * ```
 */
export function vecMap<T, U>(vec: Vec<T>, f: (value: T, index: number) => U): Vec<U> {
	return { tag: "Vec", items: vec.items.map(f) };
}

/**
 * Filters elements based on a predicate.
 * @template T The element type
 * @param vec The Vec to filter
 * @param predicate Function that returns true for elements to keep
 * @returns A new Vec with only elements passing the predicate
 *
 * @example
 * ```ts
 * vecFilter(vecCreate([1, 2, 3, 4]), n => n % 2 === 0); // Vec with [2, 4]
 * ```
 */
export function vecFilter<T>(vec: Vec<T>, predicate: (value: T, index: number) => boolean): Vec<T> {
	return { tag: "Vec", items: vec.items.filter(predicate) };
}

/**
 * Finds the first element matching a predicate.
 * @template T The element type
 * @param vec The Vec to search
 * @param predicate Function that returns true for the desired element
 * @returns The first matching element, or undefined
 */
export function vecFind<T>(vec: Vec<T>, predicate: (value: T, index: number) => boolean): T | undefined {
	return vec.items.find(predicate);
}

/**
 * Executes a function for each element (side effects).
 * @template T The element type
 * @param vec The Vec to iterate
 * @param f The function to call for each element
 */
export function vecForEach<T>(vec: Vec<T>, f: (value: T, index: number) => void): void {
	vec.items.forEach(f);
}

/**
 * Tests whether any element passes the predicate.
 * @template T The element type
 * @param vec The Vec to test
 * @param predicate The test function
 * @returns `true` if at least one element passes
 */
export function vecSome<T>(vec: Vec<T>, predicate: (value: T, index: number) => boolean): boolean {
	return vec.items.some(predicate);
}

/**
 * Tests whether all elements pass the predicate.
 * @template T The element type
 * @param vec The Vec to test
 * @param predicate The test function
 * @returns `true` if all elements pass
 */
export function vecEvery<T>(vec: Vec<T>, predicate: (value: T, index: number) => boolean): boolean {
	return vec.items.every(predicate);
}

/**
 * Reduces the Vec to a single value.
 * @template T The element type
 * @template U The accumulator type
 * @param vec The Vec to reduce
 * @param f The reducer function
 * @param initial The initial accumulator value
 * @returns The final accumulated value
 *
 * @example
 * ```ts
 * vecReduce(vecCreate([1, 2, 3]), (sum, n) => sum + n, 0); // 6
 * ```
 */
export function vecReduce<T, U>(vec: Vec<T>, f: (acc: U, value: T, index: number) => U, initial: U): U {
	return vec.items.reduce(f, initial);
}

/**
 * Returns a portion of the Vec as a new Vec.
 * @template T The element type
 * @param vec The Vec to slice
 * @param start The start index (inclusive)
 * @param end The end index (exclusive)
 * @returns A new Vec containing the slice
 */
export function vecSlice<T>(vec: Vec<T>, start?: number, end?: number): Vec<T> {
	return { tag: "Vec", items: vec.items.slice(start, end) };
}

/**
 * Concatenates two Vecs.
 * @template T The element type
 * @param vec The first Vec
 * @param other The second Vec
 * @returns A new Vec containing elements from both
 */
export function vecConcat<T>(vec: Vec<T>, other: Vec<T>): Vec<T> {
	return { tag: "Vec", items: [...vec.items, ...other.items] };
}

/**
 * Returns a new Vec with elements in reverse order.
 * @template T The element type
 * @param vec The Vec to reverse
 * @returns A new reversed Vec
 */
export function vecReverse<T>(vec: Vec<T>): Vec<T> {
	return { tag: "Vec", items: [...vec.items].reverse() };
}

/**
 * Returns a new Vec with elements sorted.
 * @template T The element type
 * @param vec The Vec to sort
 * @param compareFn Optional comparison function
 * @returns A new sorted Vec
 */
export function vecSort<T>(vec: Vec<T>, compareFn?: (a: T, b: T) => number): Vec<T> {
	return { tag: "Vec", items: [...vec.items].sort(compareFn) };
}

/**
 * Returns an iterator over the Vec's elements.
 * @template T The element type
 * @param vec The Vec to iterate
 * @returns An iterator
 */
export function vecIter<T>(vec: Vec<T>): IterableIterator<T> {
	return vec.items[Symbol.iterator]();
}

/**
 * Grouped export of all Vec functions for convenient access.
 *
 * @example
 * ```ts
 * import { Vec } from "@rydshift/mirror/declarative";
 *
 * const vec = Vec.create([1, 2, 3]);
 * const doubled = Vec.map(vec, n => n * 2);
 * ```
 */
export const Vec = {
	create: vecCreate,
	from: vecFrom,
	range: vecRange,
	rangeBigInt: vecRangeBigInt,
	push: vecPush,
	pop: vecPop,
	get: vecGet,
	len: vecLen,
	isEmpty: vecIsEmpty,
	clear: vecClear,
	insert: vecInsert,
	remove: vecRemove,
	first: vecFirst,
	last: vecLast,
	contains: vecContains,
	toSlice: vecToSlice,
	map: vecMap,
	filter: vecFilter,
	find: vecFind,
	forEach: vecForEach,
	some: vecSome,
	every: vecEvery,
	reduce: vecReduce,
	slice: vecSlice,
	concat: vecConcat,
	reverse: vecReverse,
	sort: vecSort,
	iter: vecIter,
};

/**
 * An immutable view into a contiguous sequence, similar to Rust's `&[T]`.
 * Unlike Vec, Slice operations that return sequences return plain arrays.
 *
 * @template T The type of elements in the slice
 */
export interface Slice<T> {
	readonly tag: "Slice";
	readonly items: readonly T[];
}

/**
 * Creates a Slice from a readonly array.
 * @template T The element type
 * @param items The array to view
 * @returns A Slice viewing the array
 */
export function sliceFrom<T>(items: readonly T[]): Slice<T> {
	return { tag: "Slice", items };
}

/**
 * Gets an element at the specified index.
 * @template T The element type
 * @param slice The Slice to index into
 * @param index The index to access
 * @returns The element at the index, or undefined if out of bounds
 */
export function sliceGet<T>(slice: Slice<T>, index: number): T | undefined {
	return slice.items[index];
}

/**
 * Returns the number of elements in the Slice.
 * @template T The element type
 * @param slice The Slice to measure
 * @returns The length of the Slice
 */
export function sliceLen<T>(slice: Slice<T>): number {
	return slice.items.length;
}

/**
 * Checks if the Slice contains no elements.
 * @template T The element type
 * @param slice The Slice to check
 * @returns `true` if the Slice is empty
 */
export function sliceIsEmpty<T>(slice: Slice<T>): boolean {
	return slice.items.length === 0;
}

/**
 * Returns the first element of the Slice.
 * @template T The element type
 * @param slice The Slice to access
 * @returns The first element, or undefined if empty
 */
export function sliceFirst<T>(slice: Slice<T>): T | undefined {
	return slice.items[0];
}

/**
 * Returns the last element of the Slice.
 * @template T The element type
 * @param slice The Slice to access
 * @returns The last element, or undefined if empty
 */
export function sliceLast<T>(slice: Slice<T>): T | undefined {
	return slice.items[slice.items.length - 1];
}

/**
 * Checks if the Slice contains a specific value.
 * @template T The element type
 * @param slice The Slice to search
 * @param value The value to look for
 * @returns `true` if the value is found
 */
export function sliceContains<T>(slice: Slice<T>, value: T): boolean {
	return slice.items.includes(value);
}

/**
 * Finds the first element matching a predicate.
 * @template T The element type
 * @param slice The Slice to search
 * @param predicate Function that returns true for the desired element
 * @returns The first matching element, or undefined
 */
export function sliceFind<T>(slice: Slice<T>, predicate: (value: T, index: number) => boolean): T | undefined {
	return slice.items.find(predicate);
}

/**
 * Transforms each element using the given function.
 * @template T The input element type
 * @template U The output element type
 * @param slice The Slice to transform
 * @param f The transformation function
 * @returns An array with transformed elements
 */
export function sliceMap<T, U>(slice: Slice<T>, f: (value: T, index: number) => U): U[] {
	return slice.items.map(f);
}

/**
 * Filters elements based on a predicate.
 * @template T The element type
 * @param slice The Slice to filter
 * @param predicate Function that returns true for elements to keep
 * @returns An array with only elements passing the predicate
 */
export function sliceFilter<T>(slice: Slice<T>, predicate: (value: T, index: number) => boolean): T[] {
	return slice.items.filter(predicate);
}

/**
 * Executes a function for each element (side effects).
 * @template T The element type
 * @param slice The Slice to iterate
 * @param f The function to call for each element
 */
export function sliceForEach<T>(slice: Slice<T>, f: (value: T, index: number) => void): void {
	slice.items.forEach(f);
}

/**
 * Tests whether any element passes the predicate.
 * @template T The element type
 * @param slice The Slice to test
 * @param predicate The test function
 * @returns `true` if at least one element passes
 */
export function sliceSome<T>(slice: Slice<T>, predicate: (value: T, index: number) => boolean): boolean {
	return slice.items.some(predicate);
}

/**
 * Tests whether all elements pass the predicate.
 * @template T The element type
 * @param slice The Slice to test
 * @param predicate The test function
 * @returns `true` if all elements pass
 */
export function sliceEvery<T>(slice: Slice<T>, predicate: (value: T, index: number) => boolean): boolean {
	return slice.items.every(predicate);
}

/**
 * Reduces the Slice to a single value.
 * @template T The element type
 * @template U The accumulator type
 * @param slice The Slice to reduce
 * @param f The reducer function
 * @param initial The initial accumulator value
 * @returns The final accumulated value
 */
export function sliceReduce<T, U>(slice: Slice<T>, f: (acc: U, value: T, index: number) => U, initial: U): U {
	return slice.items.reduce(f, initial);
}

/**
 * Returns a portion of the Slice as a new Slice.
 * @template T The element type
 * @param slice The Slice to slice
 * @param start The start index (inclusive)
 * @param end The end index (exclusive)
 * @returns A new Slice containing the portion
 */
export function subslice<T>(slice: Slice<T>, start?: number, end?: number): Slice<T> {
	return { tag: "Slice", items: slice.items.slice(start, end) };
}

/**
 * Joins all elements into a string with the given separator.
 * @template T The element type
 * @param slice The Slice to join
 * @param separator The separator string
 * @returns A string with all elements joined
 */
export function sliceJoin<T>(slice: Slice<T>, separator?: string): string {
	return slice.items.join(separator);
}

/**
 * Converts a Slice to a Vec (mutable growable array).
 * @template T The element type
 * @param slice The Slice to convert
 * @returns A new Vec with copied elements
 */
export function sliceToVec<T>(slice: Slice<T>): Vec<T> {
	return vecFrom([...slice.items]);
}

/**
 * Returns an iterator over the Slice's elements.
 * @template T The element type
 * @param slice The Slice to iterate
 * @returns An iterator
 */
export function sliceIter<T>(slice: Slice<T>): IterableIterator<T> {
	return slice.items[Symbol.iterator]();
}

/**
 * Grouped export of all Slice functions for convenient access.
 *
 * @example
 * ```ts
 * import { Slice } from "@rydshift/mirror/declarative";
 *
 * const slice = Slice.from([1, 2, 3]);
 * const doubled = Slice.map(slice, n => n * 2);
 * ```
 */
export const Slice = {
	from: sliceFrom,
	get: sliceGet,
	len: sliceLen,
	isEmpty: sliceIsEmpty,
	first: sliceFirst,
	last: sliceLast,
	contains: sliceContains,
	find: sliceFind,
	map: sliceMap,
	filter: sliceFilter,
	forEach: sliceForEach,
	some: sliceSome,
	every: sliceEvery,
	reduce: sliceReduce,
	subslice,
	join: sliceJoin,
	toVec: sliceToVec,
	iter: sliceIter,
};
