// Mutex - synchronization primitive

export interface Mutex<T> {
	readonly tag: "Mutex";
	readonly value: T;
}

export namespace Mutex {
	export function create<T>(value: T): Mutex<T> {
		return { tag: "Mutex", value };
	}

	export function lock<T>(mutex: Mutex<T>): T {
		return mutex.value;
	}

	export function set<T>(mutex: Mutex<T>, value: T): Mutex<T> {
		return { tag: "Mutex", value };
	}

	export function update<T>(mutex: Mutex<T>, f: (value: T) => T): Mutex<T> {
		return { tag: "Mutex", value: f(mutex.value) };
	}
}

// AsyncMutex - async locking primitive

export interface AsyncMutex {
	readonly tag: "AsyncMutex";
	readonly queue: Array<(release: () => void) => void>;
	readonly locked: boolean;
}

export namespace AsyncMutex {
	export function create(): AsyncMutex {
		return { tag: "AsyncMutex", queue: [], locked: false };
	}

	// Note: For truly functional async mutex, you'd need a more complex state machine
	// This is a simplified version that returns a promise-based interface
	export function lock(mutex: AsyncMutex): Promise<[AsyncMutex, () => AsyncMutex]> {
		return new Promise((resolve) => {
			if (!mutex.locked) {
				const lockedMutex: AsyncMutex = { ...mutex, locked: true };
				const release = (): AsyncMutex => {
					if (mutex.queue.length > 0) {
						return { ...lockedMutex, queue: mutex.queue.slice(1) };
					}
					return { ...lockedMutex, locked: false };
				};
				resolve([lockedMutex, release]);
			} else {
				const newQueue = [...mutex.queue, () => {
					const release = (): AsyncMutex => {
						return { ...mutex, locked: false, queue: [] };
					};
					resolve([{ ...mutex, locked: true }, release]);
				}];
				// Return immediately with queued state
			}
		});
	}

	export function isLocked(mutex: AsyncMutex): boolean {
		return mutex.locked;
	}
}

// RwLock - reader-writer lock (functional approximation)

export interface RwLock<T> {
	readonly tag: "RwLock";
	readonly value: T;
	readonly readers: number;
	readonly writer: boolean;
}

export namespace RwLock {
	export function create<T>(value: T): RwLock<T> {
		return { tag: "RwLock", value, readers: 0, writer: false };
	}

	export function read<T>(lock: RwLock<T>): [RwLock<T>, T] {
		if (lock.writer) {
			throw new Error("Cannot acquire read lock while write lock is held");
		}
		return [{ ...lock, readers: lock.readers + 1 }, lock.value];
	}

	export function releaseRead<T>(lock: RwLock<T>): RwLock<T> {
		return { ...lock, readers: Math.max(0, lock.readers - 1) };
	}

	export function write<T>(lock: RwLock<T>): [RwLock<T>, T] {
		if (lock.writer || lock.readers > 0) {
			throw new Error("Cannot acquire write lock while other locks are held");
		}
		return [{ ...lock, writer: true }, lock.value];
	}

	export function releaseWrite<T>(lock: RwLock<T>, newValue: T): RwLock<T> {
		return { ...lock, value: newValue, writer: false };
	}

	export function get<T>(lock: RwLock<T>): T {
		return lock.value;
	}
}

// Cell - interior mutability (functional version just updates value)

export interface Cell<T> {
	readonly tag: "Cell";
	readonly value: T;
}

export namespace Cell {
	export function create<T>(value: T): Cell<T> {
		return { tag: "Cell", value };
	}

	export function get<T>(cell: Cell<T>): T {
		return cell.value;
	}

	export function set<T>(cell: Cell<T>, value: T): Cell<T> {
		return { tag: "Cell", value };
	}

	export function replace<T>(cell: Cell<T>, value: T): [Cell<T>, T] {
		return [{ tag: "Cell", value }, cell.value];
	}

	export function update<T>(cell: Cell<T>, f: (value: T) => T): Cell<T> {
		return { tag: "Cell", value: f(cell.value) };
	}
}

// RefCell - runtime borrow checking (functional approximation)

export interface RefCell<T> {
	readonly tag: "RefCell";
	readonly value: T;
	readonly borrowed: "none" | "shared" | "mutable";
	readonly borrowCount: number;
}

export namespace RefCell {
	export function create<T>(value: T): RefCell<T> {
		return { tag: "RefCell", value, borrowed: "none", borrowCount: 0 };
	}

	export function borrow<T>(cell: RefCell<T>): [RefCell<T>, T] {
		if (cell.borrowed === "mutable") {
			throw new Error("Cannot borrow while mutably borrowed");
		}
		return [
			{ ...cell, borrowed: "shared", borrowCount: cell.borrowCount + 1 },
			cell.value,
		];
	}

	export function borrowMut<T>(cell: RefCell<T>): [RefCell<T>, T] {
		if (cell.borrowed !== "none") {
			throw new Error("Cannot mutably borrow while already borrowed");
		}
		return [{ ...cell, borrowed: "mutable", borrowCount: 1 }, cell.value];
	}

	export function release<T>(cell: RefCell<T>): RefCell<T> {
		const newCount = cell.borrowCount - 1;
		return {
			...cell,
			borrowed: newCount === 0 ? "none" : cell.borrowed,
			borrowCount: newCount,
		};
	}

	export function releaseMut<T>(cell: RefCell<T>, newValue: T): RefCell<T> {
		return { ...cell, value: newValue, borrowed: "none", borrowCount: 0 };
	}

	export function get<T>(cell: RefCell<T>): T {
		return cell.value;
	}
}
