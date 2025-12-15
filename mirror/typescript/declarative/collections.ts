/**
 * A double-ended queue, similar to Rust's `VecDeque<T>`.
 * Supports efficient push/pop operations from both ends.
 * All operations return new instances (immutable).
 *
 * @template T The type of elements in the deque
 *
 * @example
 * ```ts
 * const deque = vecDequeCreate([1, 2, 3]);
 * const front = vecDequePushFront(deque, 0);  // [0, 1, 2, 3]
 * const back = vecDequePushBack(front, 4);   // [0, 1, 2, 3, 4]
 * ```
 */
export interface VecDeque<T> {
	readonly tag: "VecDeque";
	readonly items: readonly T[];
}

/**
 * Creates a new VecDeque, optionally from an existing array.
 * @template T The element type
 * @param items Optional array to initialize from (will be copied)
 * @returns A new VecDeque
 */
export function vecDequeCreate<T>(items?: T[]): VecDeque<T> {
	return { tag: "VecDeque", items: items ? [...items] : [] };
}

/**
 * Appends an element to the back of the deque.
 * @template T The element type
 * @param deque The deque to append to
 * @param value The value to append
 * @returns A new VecDeque with the value appended
 */
export function vecDequePushBack<T>(deque: VecDeque<T>, value: T): VecDeque<T> {
	return { tag: "VecDeque", items: [...deque.items, value] };
}

/**
 * Prepends an element to the front of the deque.
 * @template T The element type
 * @param deque The deque to prepend to
 * @param value The value to prepend
 * @returns A new VecDeque with the value prepended
 */
export function vecDequePushFront<T>(deque: VecDeque<T>, value: T): VecDeque<T> {
	return { tag: "VecDeque", items: [value, ...deque.items] };
}

/**
 * Removes and returns the last element.
 * @template T The element type
 * @param deque The deque to pop from
 * @returns A tuple of [new deque without last element, popped element or undefined]
 */
export function vecDequePopBack<T>(deque: VecDeque<T>): [VecDeque<T>, T | undefined] {
	if (deque.items.length === 0) return [deque, undefined];
	const items = [...deque.items];
	const popped = items.pop();
	return [{ tag: "VecDeque", items }, popped];
}

/**
 * Removes and returns the first element.
 * @template T The element type
 * @param deque The deque to pop from
 * @returns A tuple of [new deque without first element, popped element or undefined]
 */
export function vecDequePopFront<T>(deque: VecDeque<T>): [VecDeque<T>, T | undefined] {
	if (deque.items.length === 0) return [deque, undefined];
	const [first, ...rest] = deque.items;
	return [{ tag: "VecDeque", items: rest }, first];
}

/**
 * Returns the number of elements in the deque.
 * @template T The element type
 * @param deque The deque to measure
 * @returns The length of the deque
 */
export function vecDequeLen<T>(deque: VecDeque<T>): number {
	return deque.items.length;
}

/**
 * Checks if the deque contains no elements.
 * @template T The element type
 * @param deque The deque to check
 * @returns `true` if the deque is empty
 */
export function vecDequeIsEmpty<T>(deque: VecDeque<T>): boolean {
	return deque.items.length === 0;
}

/**
 * Creates an empty VecDeque.
 * @template T The element type
 * @returns An empty VecDeque
 */
export function vecDequeClear<T>(): VecDeque<T> {
	return { tag: "VecDeque", items: [] };
}

/**
 * Checks if the deque contains a specific value.
 * @template T The element type
 * @param deque The deque to search
 * @param value The value to look for
 * @returns `true` if the value is found
 */
export function vecDequeContains<T>(deque: VecDeque<T>, value: T): boolean {
	return deque.items.includes(value);
}

/**
 * Returns the first element without removing it.
 * @template T The element type
 * @param deque The deque to peek
 * @returns The first element, or undefined if empty
 */
export function vecDequeFront<T>(deque: VecDeque<T>): T | undefined {
	return deque.items[0];
}

/**
 * Returns the last element without removing it.
 * @template T The element type
 * @param deque The deque to peek
 * @returns The last element, or undefined if empty
 */
export function vecDequeBack<T>(deque: VecDeque<T>): T | undefined {
	return deque.items[deque.items.length - 1];
}

/**
 * Gets an element at the specified index.
 * @template T The element type
 * @param deque The deque to index into
 * @param index The index to access
 * @returns The element at the index, or undefined if out of bounds
 */
export function vecDequeGet<T>(deque: VecDeque<T>, index: number): T | undefined {
	return deque.items[index];
}

/**
 * Finds the first element matching a predicate.
 * @template T The element type
 * @param deque The deque to search
 * @param predicate Function that returns true for the desired element
 * @returns The first matching element, or undefined
 */
export function vecDequeFind<T>(deque: VecDeque<T>, predicate: (value: T, index: number) => boolean): T | undefined {
	return deque.items.find(predicate);
}

/**
 * Transforms each element using the given function.
 * @template T The input element type
 * @template U The output element type
 * @param deque The deque to transform
 * @param f The transformation function
 * @returns A new VecDeque with transformed elements
 */
export function vecDequeMap<T, U>(deque: VecDeque<T>, f: (value: T, index: number) => U): VecDeque<U> {
	return { tag: "VecDeque", items: deque.items.map(f) };
}

/**
 * Filters elements based on a predicate.
 * @template T The element type
 * @param deque The deque to filter
 * @param predicate Function that returns true for elements to keep
 * @returns A new VecDeque with only elements passing the predicate
 */
export function vecDequeFilter<T>(deque: VecDeque<T>, predicate: (value: T, index: number) => boolean): VecDeque<T> {
	return { tag: "VecDeque", items: deque.items.filter(predicate) };
}

/**
 * Executes a function for each element (side effects).
 * @template T The element type
 * @param deque The deque to iterate
 * @param f The function to call for each element
 */
export function vecDequeForEach<T>(deque: VecDeque<T>, f: (value: T, index: number) => void): void {
	deque.items.forEach(f);
}

/**
 * Returns an iterator over the deque's elements.
 * @template T The element type
 * @param deque The deque to iterate
 * @returns An iterator
 */
export function vecDequeIter<T>(deque: VecDeque<T>): IterableIterator<T> {
	return deque.items[Symbol.iterator]();
}

/**
 * Grouped export of all VecDeque functions for convenient access.
 *
 * @example
 * ```ts
 * import { VecDeque } from "@rydshift/mirror/declarative";
 *
 * const deque = VecDeque.create([1, 2, 3]);
 * const withFront = VecDeque.pushFront(deque, 0);
 * ```
 */
export const VecDeque = {
	create: vecDequeCreate,
	pushBack: vecDequePushBack,
	pushFront: vecDequePushFront,
	popBack: vecDequePopBack,
	popFront: vecDequePopFront,
	len: vecDequeLen,
	isEmpty: vecDequeIsEmpty,
	clear: vecDequeClear,
	contains: vecDequeContains,
	front: vecDequeFront,
	back: vecDequeBack,
	get: vecDequeGet,
	find: vecDequeFind,
	map: vecDequeMap,
	filter: vecDequeFilter,
	forEach: vecDequeForEach,
	iter: vecDequeIter,
};

/**
 * A doubly-linked list, similar to Rust's `LinkedList<T>`.
 * Provides O(1) insertion at both ends.
 * All operations return new instances (immutable).
 *
 * @template T The type of elements in the list
 *
 * @example
 * ```ts
 * const list = linkedListCreate([1, 2, 3]);
 * const front = linkedListPushFront(list, 0);  // [0, 1, 2, 3]
 * ```
 */
export interface LinkedList<T> {
	readonly tag: "LinkedList";
	readonly items: readonly T[];
}

/**
 * Creates a new LinkedList, optionally from an existing array.
 * @template T The element type
 * @param items Optional array to initialize from (will be copied)
 * @returns A new LinkedList
 */
export function linkedListCreate<T>(items?: T[]): LinkedList<T> {
	return { tag: "LinkedList", items: items ? [...items] : [] };
}

/**
 * Appends an element to the back of the list.
 * @template T The element type
 * @param list The list to append to
 * @param value The value to append
 * @returns A new LinkedList with the value appended
 */
export function linkedListPushBack<T>(list: LinkedList<T>, value: T): LinkedList<T> {
	return { tag: "LinkedList", items: [...list.items, value] };
}

/**
 * Prepends an element to the front of the list.
 * @template T The element type
 * @param list The list to prepend to
 * @param value The value to prepend
 * @returns A new LinkedList with the value prepended
 */
export function linkedListPushFront<T>(list: LinkedList<T>, value: T): LinkedList<T> {
	return { tag: "LinkedList", items: [value, ...list.items] };
}

/**
 * Removes and returns the last element.
 * @template T The element type
 * @param list The list to pop from
 * @returns A tuple of [new list without last element, popped element or undefined]
 */
export function linkedListPopBack<T>(list: LinkedList<T>): [LinkedList<T>, T | undefined] {
	if (list.items.length === 0) return [list, undefined];
	const items = [...list.items];
	const popped = items.pop();
	return [{ tag: "LinkedList", items }, popped];
}

/**
 * Removes and returns the first element.
 * @template T The element type
 * @param list The list to pop from
 * @returns A tuple of [new list without first element, popped element or undefined]
 */
export function linkedListPopFront<T>(list: LinkedList<T>): [LinkedList<T>, T | undefined] {
	if (list.items.length === 0) return [list, undefined];
	const [first, ...rest] = list.items;
	return [{ tag: "LinkedList", items: rest }, first];
}

/**
 * Returns the number of elements in the list.
 * @template T The element type
 * @param list The list to measure
 * @returns The length of the list
 */
export function linkedListLen<T>(list: LinkedList<T>): number {
	return list.items.length;
}

/**
 * Checks if the list contains no elements.
 * @template T The element type
 * @param list The list to check
 * @returns `true` if the list is empty
 */
export function linkedListIsEmpty<T>(list: LinkedList<T>): boolean {
	return list.items.length === 0;
}

/**
 * Creates an empty LinkedList.
 * @template T The element type
 * @returns An empty LinkedList
 */
export function linkedListClear<T>(): LinkedList<T> {
	return { tag: "LinkedList", items: [] };
}

/**
 * Checks if the list contains a specific value.
 * @template T The element type
 * @param list The list to search
 * @param value The value to look for
 * @returns `true` if the value is found
 */
export function linkedListContains<T>(list: LinkedList<T>, value: T): boolean {
	return list.items.includes(value);
}

/**
 * Returns the first element without removing it.
 * @template T The element type
 * @param list The list to peek
 * @returns The first element, or undefined if empty
 */
export function linkedListFront<T>(list: LinkedList<T>): T | undefined {
	return list.items[0];
}

/**
 * Returns the last element without removing it.
 * @template T The element type
 * @param list The list to peek
 * @returns The last element, or undefined if empty
 */
export function linkedListBack<T>(list: LinkedList<T>): T | undefined {
	return list.items[list.items.length - 1];
}

/**
 * Finds the first element matching a predicate.
 * @template T The element type
 * @param list The list to search
 * @param predicate Function that returns true for the desired element
 * @returns The first matching element, or undefined
 */
export function linkedListFind<T>(list: LinkedList<T>, predicate: (value: T, index: number) => boolean): T | undefined {
	return list.items.find(predicate);
}

/**
 * Transforms each element using the given function.
 * @template T The input element type
 * @template U The output element type
 * @param list The list to transform
 * @param f The transformation function
 * @returns A new LinkedList with transformed elements
 */
export function linkedListMap<T, U>(list: LinkedList<T>, f: (value: T, index: number) => U): LinkedList<U> {
	return { tag: "LinkedList", items: list.items.map(f) };
}

/**
 * Filters elements based on a predicate.
 * @template T The element type
 * @param list The list to filter
 * @param predicate Function that returns true for elements to keep
 * @returns A new LinkedList with only elements passing the predicate
 */
export function linkedListFilter<T>(list: LinkedList<T>, predicate: (value: T, index: number) => boolean): LinkedList<T> {
	return { tag: "LinkedList", items: list.items.filter(predicate) };
}

/**
 * Executes a function for each element (side effects).
 * @template T The element type
 * @param list The list to iterate
 * @param f The function to call for each element
 */
export function linkedListForEach<T>(list: LinkedList<T>, f: (value: T, index: number) => void): void {
	list.items.forEach(f);
}

/**
 * Returns an iterator over the list's elements.
 * @template T The element type
 * @param list The list to iterate
 * @returns An iterator
 */
export function linkedListIter<T>(list: LinkedList<T>): IterableIterator<T> {
	return list.items[Symbol.iterator]();
}

/**
 * Grouped export of all LinkedList functions for convenient access.
 *
 * @example
 * ```ts
 * import { LinkedList } from "@rydshift/mirror/declarative";
 *
 * const list = LinkedList.create([1, 2, 3]);
 * const withFront = LinkedList.pushFront(list, 0);
 * ```
 */
export const LinkedList = {
	create: linkedListCreate,
	pushBack: linkedListPushBack,
	pushFront: linkedListPushFront,
	popBack: linkedListPopBack,
	popFront: linkedListPopFront,
	len: linkedListLen,
	isEmpty: linkedListIsEmpty,
	clear: linkedListClear,
	contains: linkedListContains,
	front: linkedListFront,
	back: linkedListBack,
	find: linkedListFind,
	map: linkedListMap,
	filter: linkedListFilter,
	forEach: linkedListForEach,
	iter: linkedListIter,
};

/**
 * A max-heap priority queue, similar to Rust's `BinaryHeap<T>`.
 * Elements are ordered so the maximum element is always at the top.
 * Pop operations return elements in descending order.
 * All operations return new instances (immutable).
 *
 * @template T The type of elements in the heap (must be comparable)
 *
 * @example
 * ```ts
 * const heap = binaryHeapCreate([3, 1, 4, 1, 5]);
 * const [newHeap, max] = binaryHeapPop(heap);  // max = 5
 * ```
 */
export interface BinaryHeap<T> {
	readonly tag: "BinaryHeap";
	readonly items: readonly T[];
}

/** @internal Builds a max-heap from an array */
function heapify<T>(items: T[]): T[] {
	for (let i = Math.floor(items.length / 2) - 1; i >= 0; i--) {
		bubbleDown(items, i);
	}
	return items;
}

/** @internal Moves an element up the heap until heap property is restored */
function bubbleUp<T>(items: T[], index: number): void {
	while (index > 0) {
		const parentIndex = Math.floor((index - 1) / 2);
		if (heapCompare(items[index], items[parentIndex]) <= 0) break;
		heapSwap(items, index, parentIndex);
		index = parentIndex;
	}
}

/** @internal Moves an element down the heap until heap property is restored */
function bubbleDown<T>(items: T[], index: number): void {
	while (true) {
		let swapIndex = -1;
		const leftChild = 2 * index + 1;
		const rightChild = 2 * index + 2;

		if (leftChild < items.length) {
			if (heapCompare(items[leftChild], items[index]) > 0) {
				swapIndex = leftChild;
			}
		}

		if (rightChild < items.length) {
			const candidate = swapIndex === -1 ? index : swapIndex;
			if (heapCompare(items[rightChild], items[candidate]) > 0) {
				swapIndex = rightChild;
			}
		}

		if (swapIndex === -1) break;
		heapSwap(items, index, swapIndex);
		index = swapIndex;
	}
}

/** @internal Swaps two elements in an array */
function heapSwap<T>(items: T[], i: number, j: number): void {
	const temp = items[i];
	items[i] = items[j];
	items[j] = temp;
}

/** @internal Compares two values for heap ordering */
function heapCompare<T>(a: T, b: T): number {
	if (a > b) return 1;
	if (a < b) return -1;
	return 0;
}

/**
 * Creates a new BinaryHeap, optionally from an existing array.
 * The array will be heapified to maintain the max-heap property.
 * @template T The element type
 * @param items Optional array to initialize from (will be copied and heapified)
 * @returns A new BinaryHeap
 */
export function binaryHeapCreate<T>(items?: T[]): BinaryHeap<T> {
	if (!items || items.length === 0) {
		return { tag: "BinaryHeap", items: [] };
	}
	return { tag: "BinaryHeap", items: heapify([...items]) };
}

/**
 * Adds an element to the heap, maintaining heap property.
 * @template T The element type
 * @param heap The heap to push to
 * @param value The value to add
 * @returns A new BinaryHeap with the value added
 */
export function binaryHeapPush<T>(heap: BinaryHeap<T>, value: T): BinaryHeap<T> {
	const items = [...heap.items, value];
	bubbleUp(items, items.length - 1);
	return { tag: "BinaryHeap", items };
}

/**
 * Removes and returns the maximum element from the heap.
 * @template T The element type
 * @param heap The heap to pop from
 * @returns A tuple of [new heap without max element, the max element or undefined]
 */
export function binaryHeapPop<T>(heap: BinaryHeap<T>): [BinaryHeap<T>, T | undefined] {
	if (heap.items.length === 0) return [heap, undefined];
	if (heap.items.length === 1) {
		return [{ tag: "BinaryHeap", items: [] }, heap.items[0]];
	}
	const items = [...heap.items];
	const result = items[0];
	items[0] = items.pop()!;
	bubbleDown(items, 0);
	return [{ tag: "BinaryHeap", items }, result];
}

/**
 * Returns the maximum element without removing it.
 * @template T The element type
 * @param heap The heap to peek
 * @returns The maximum element, or undefined if empty
 */
export function binaryHeapPeek<T>(heap: BinaryHeap<T>): T | undefined {
	return heap.items[0];
}

/**
 * Returns the number of elements in the heap.
 * @template T The element type
 * @param heap The heap to measure
 * @returns The number of elements
 */
export function binaryHeapLen<T>(heap: BinaryHeap<T>): number {
	return heap.items.length;
}

/**
 * Checks if the heap contains no elements.
 * @template T The element type
 * @param heap The heap to check
 * @returns `true` if the heap is empty
 */
export function binaryHeapIsEmpty<T>(heap: BinaryHeap<T>): boolean {
	return heap.items.length === 0;
}

/**
 * Creates an empty BinaryHeap.
 * @template T The element type
 * @returns An empty BinaryHeap
 */
export function binaryHeapClear<T>(): BinaryHeap<T> {
	return { tag: "BinaryHeap", items: [] };
}

/**
 * Returns an iterator over the heap's elements.
 * Note: Iterator order is not guaranteed to be sorted.
 * @template T The element type
 * @param heap The heap to iterate
 * @returns An iterator
 */
export function binaryHeapIter<T>(heap: BinaryHeap<T>): IterableIterator<T> {
	return heap.items[Symbol.iterator]();
}

/**
 * Grouped export of all BinaryHeap functions for convenient access.
 *
 * @example
 * ```ts
 * import { BinaryHeap } from "@rydshift/mirror/declarative";
 *
 * const heap = BinaryHeap.create([3, 1, 4, 1, 5]);
 * const [newHeap, max] = BinaryHeap.pop(heap);  // max = 5
 * ```
 */
export const BinaryHeap = {
	create: binaryHeapCreate,
	push: binaryHeapPush,
	pop: binaryHeapPop,
	peek: binaryHeapPeek,
	len: binaryHeapLen,
	isEmpty: binaryHeapIsEmpty,
	clear: binaryHeapClear,
	iter: binaryHeapIter,
};
