// VecDeque - double-ended queue

export interface VecDeque<T> {
	readonly tag: "VecDeque";
	readonly items: readonly T[];
}

export namespace VecDeque {
	export function create<T>(items?: T[]): VecDeque<T> {
		return { tag: "VecDeque", items: items ? [...items] : [] };
	}

	export function pushBack<T>(deque: VecDeque<T>, value: T): VecDeque<T> {
		return { tag: "VecDeque", items: [...deque.items, value] };
	}

	export function pushFront<T>(deque: VecDeque<T>, value: T): VecDeque<T> {
		return { tag: "VecDeque", items: [value, ...deque.items] };
	}

	export function popBack<T>(deque: VecDeque<T>): [VecDeque<T>, T | undefined] {
		if (deque.items.length === 0) return [deque, undefined];
		const items = [...deque.items];
		const popped = items.pop();
		return [{ tag: "VecDeque", items }, popped];
	}

	export function popFront<T>(deque: VecDeque<T>): [VecDeque<T>, T | undefined] {
		if (deque.items.length === 0) return [deque, undefined];
		const [first, ...rest] = deque.items;
		return [{ tag: "VecDeque", items: rest }, first];
	}

	export function len<T>(deque: VecDeque<T>): number {
		return deque.items.length;
	}

	export function isEmpty<T>(deque: VecDeque<T>): boolean {
		return deque.items.length === 0;
	}

	export function clear<T>(): VecDeque<T> {
		return { tag: "VecDeque", items: [] };
	}

	export function contains<T>(deque: VecDeque<T>, value: T): boolean {
		return deque.items.includes(value);
	}

	export function front<T>(deque: VecDeque<T>): T | undefined {
		return deque.items[0];
	}

	export function back<T>(deque: VecDeque<T>): T | undefined {
		return deque.items[deque.items.length - 1];
	}

	export function get<T>(deque: VecDeque<T>, index: number): T | undefined {
		return deque.items[index];
	}

	export function find<T>(deque: VecDeque<T>, predicate: (value: T, index: number) => boolean): T | undefined {
		return deque.items.find(predicate);
	}

	export function map<T, U>(deque: VecDeque<T>, f: (value: T, index: number) => U): VecDeque<U> {
		return { tag: "VecDeque", items: deque.items.map(f) };
	}

	export function filter<T>(deque: VecDeque<T>, predicate: (value: T, index: number) => boolean): VecDeque<T> {
		return { tag: "VecDeque", items: deque.items.filter(predicate) };
	}

	export function forEach<T>(deque: VecDeque<T>, f: (value: T, index: number) => void): void {
		deque.items.forEach(f);
	}

	export function iter<T>(deque: VecDeque<T>): IterableIterator<T> {
		return deque.items[Symbol.iterator]();
	}
}

// LinkedList - doubly-linked list

export interface LinkedList<T> {
	readonly tag: "LinkedList";
	readonly items: readonly T[];
}

export namespace LinkedList {
	export function create<T>(items?: T[]): LinkedList<T> {
		return { tag: "LinkedList", items: items ? [...items] : [] };
	}

	export function pushBack<T>(list: LinkedList<T>, value: T): LinkedList<T> {
		return { tag: "LinkedList", items: [...list.items, value] };
	}

	export function pushFront<T>(list: LinkedList<T>, value: T): LinkedList<T> {
		return { tag: "LinkedList", items: [value, ...list.items] };
	}

	export function popBack<T>(list: LinkedList<T>): [LinkedList<T>, T | undefined] {
		if (list.items.length === 0) return [list, undefined];
		const items = [...list.items];
		const popped = items.pop();
		return [{ tag: "LinkedList", items }, popped];
	}

	export function popFront<T>(list: LinkedList<T>): [LinkedList<T>, T | undefined] {
		if (list.items.length === 0) return [list, undefined];
		const [first, ...rest] = list.items;
		return [{ tag: "LinkedList", items: rest }, first];
	}

	export function len<T>(list: LinkedList<T>): number {
		return list.items.length;
	}

	export function isEmpty<T>(list: LinkedList<T>): boolean {
		return list.items.length === 0;
	}

	export function clear<T>(): LinkedList<T> {
		return { tag: "LinkedList", items: [] };
	}

	export function contains<T>(list: LinkedList<T>, value: T): boolean {
		return list.items.includes(value);
	}

	export function front<T>(list: LinkedList<T>): T | undefined {
		return list.items[0];
	}

	export function back<T>(list: LinkedList<T>): T | undefined {
		return list.items[list.items.length - 1];
	}

	export function find<T>(list: LinkedList<T>, predicate: (value: T, index: number) => boolean): T | undefined {
		return list.items.find(predicate);
	}

	export function map<T, U>(list: LinkedList<T>, f: (value: T, index: number) => U): LinkedList<U> {
		return { tag: "LinkedList", items: list.items.map(f) };
	}

	export function filter<T>(list: LinkedList<T>, predicate: (value: T, index: number) => boolean): LinkedList<T> {
		return { tag: "LinkedList", items: list.items.filter(predicate) };
	}

	export function forEach<T>(list: LinkedList<T>, f: (value: T, index: number) => void): void {
		list.items.forEach(f);
	}

	export function iter<T>(list: LinkedList<T>): IterableIterator<T> {
		return list.items[Symbol.iterator]();
	}
}

// BinaryHeap - max-heap priority queue

export interface BinaryHeap<T> {
	readonly tag: "BinaryHeap";
	readonly items: readonly T[];
}

export namespace BinaryHeap {
	export function create<T>(items?: T[]): BinaryHeap<T> {
		if (!items || items.length === 0) {
			return { tag: "BinaryHeap", items: [] };
		}
		return { tag: "BinaryHeap", items: heapify([...items]) };
	}

	export function push<T>(heap: BinaryHeap<T>, value: T): BinaryHeap<T> {
		const items = [...heap.items, value];
		bubbleUp(items, items.length - 1);
		return { tag: "BinaryHeap", items };
	}

	export function pop<T>(heap: BinaryHeap<T>): [BinaryHeap<T>, T | undefined] {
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

	export function peek<T>(heap: BinaryHeap<T>): T | undefined {
		return heap.items[0];
	}

	export function len<T>(heap: BinaryHeap<T>): number {
		return heap.items.length;
	}

	export function isEmpty<T>(heap: BinaryHeap<T>): boolean {
		return heap.items.length === 0;
	}

	export function clear<T>(): BinaryHeap<T> {
		return { tag: "BinaryHeap", items: [] };
	}

	export function iter<T>(heap: BinaryHeap<T>): IterableIterator<T> {
		return heap.items[Symbol.iterator]();
	}

	// Internal helpers
	function heapify<T>(items: T[]): T[] {
		for (let i = Math.floor(items.length / 2) - 1; i >= 0; i--) {
			bubbleDown(items, i);
		}
		return items;
	}

	function bubbleUp<T>(items: T[], index: number): void {
		while (index > 0) {
			const parentIndex = Math.floor((index - 1) / 2);
			if (compare(items[index], items[parentIndex]) <= 0) break;
			swap(items, index, parentIndex);
			index = parentIndex;
		}
	}

	function bubbleDown<T>(items: T[], index: number): void {
		while (true) {
			let swapIndex = -1;
			const leftChild = 2 * index + 1;
			const rightChild = 2 * index + 2;

			if (leftChild < items.length) {
				if (compare(items[leftChild], items[index]) > 0) {
					swapIndex = leftChild;
				}
			}

			if (rightChild < items.length) {
				const candidate = swapIndex === -1 ? index : swapIndex;
				if (compare(items[rightChild], items[candidate]) > 0) {
					swapIndex = rightChild;
				}
			}

			if (swapIndex === -1) break;
			swap(items, index, swapIndex);
			index = swapIndex;
		}
	}

	function swap<T>(items: T[], i: number, j: number): void {
		const temp = items[i];
		items[i] = items[j];
		items[j] = temp;
	}

	function compare<T>(a: T, b: T): number {
		if (a > b) return 1;
		if (a < b) return -1;
		return 0;
	}
}
