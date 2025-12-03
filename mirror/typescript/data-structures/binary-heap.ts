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
