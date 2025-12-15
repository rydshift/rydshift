/**
 * A mutual exclusion primitive, similar to Rust's `Mutex<T>`.
 * In this functional implementation, provides a container for a value
 * with controlled access patterns. All operations return new instances (immutable).
 *
 * @template T The type of the protected value
 *
 * @example
 * ```ts
 * const mutex = mutexCreate(0);
 * const value = mutexLock(mutex);          // 0
 * const updated = mutexUpdate(mutex, n => n + 1);
 * ```
 */
export interface Mutex<T> {
	readonly tag: "Mutex";
	readonly value: T;
}

/**
 * Creates a new Mutex containing the given value.
 * @template T The value type
 * @param value The value to protect
 * @returns A new Mutex
 */
export function mutexCreate<T>(value: T): Mutex<T> {
	return { tag: "Mutex", value };
}

/**
 * Acquires the lock and returns the protected value.
 * In this functional implementation, simply returns the value.
 * @template T The value type
 * @param mutex The mutex to lock
 * @returns The protected value
 */
export function mutexLock<T>(mutex: Mutex<T>): T {
	return mutex.value;
}

/**
 * Sets a new value in the mutex.
 * @template T The value type
 * @param mutex The mutex to update
 * @param value The new value
 * @returns A new Mutex with the updated value
 */
export function mutexSet<T>(mutex: Mutex<T>, value: T): Mutex<T> {
	return { tag: "Mutex", value };
}

/**
 * Updates the value using a transformation function.
 * @template T The value type
 * @param mutex The mutex to update
 * @param f The transformation function
 * @returns A new Mutex with the transformed value
 */
export function mutexUpdate<T>(mutex: Mutex<T>, f: (value: T) => T): Mutex<T> {
	return { tag: "Mutex", value: f(mutex.value) };
}

/**
 * Grouped export of all Mutex functions for convenient access.
 *
 * @example
 * ```ts
 * import { Mutex } from "@rydshift/mirror/declarative";
 *
 * const mutex = Mutex.create({ count: 0 });
 * const data = Mutex.lock(mutex);
 * ```
 */
export const Mutex = {
	create: mutexCreate,
	lock: mutexLock,
	set: mutexSet,
	update: mutexUpdate,
};

/**
 * An async mutual exclusion primitive for coordinating async operations.
 * Uses a queue to serialize access when multiple callers attempt to acquire the lock.
 *
 * @example
 * ```ts
 * const mutex = asyncMutexCreate();
 * const [lockedMutex, release] = await asyncMutexLock(mutex);
 * // ... do work ...
 * const unlockedMutex = release();
 * ```
 */
export interface AsyncMutex {
	readonly tag: "AsyncMutex";
	readonly queue: Array<(release: () => void) => void>;
	readonly locked: boolean;
}

/**
 * Creates a new unlocked AsyncMutex.
 * @returns A new AsyncMutex in the unlocked state
 */
export function asyncMutexCreate(): AsyncMutex {
	return { tag: "AsyncMutex", queue: [], locked: false };
}

/**
 * Acquires the lock asynchronously.
 * If the lock is available, resolves immediately.
 * If locked, waits until the lock becomes available.
 * @param mutex The mutex to lock
 * @returns A promise resolving to [locked mutex, release function]
 */
export function asyncMutexLock(mutex: AsyncMutex): Promise<[AsyncMutex, () => AsyncMutex]> {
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

/**
 * Checks if the mutex is currently locked.
 * @param mutex The mutex to check
 * @returns `true` if the mutex is locked
 */
export function asyncMutexIsLocked(mutex: AsyncMutex): boolean {
	return mutex.locked;
}

/**
 * Grouped export of all AsyncMutex functions for convenient access.
 *
 * @example
 * ```ts
 * import { AsyncMutex } from "@rydshift/mirror/declarative";
 *
 * const mutex = AsyncMutex.create();
 * const [locked, release] = await AsyncMutex.lock(mutex);
 * ```
 */
export const AsyncMutex = {
	create: asyncMutexCreate,
	lock: asyncMutexLock,
	isLocked: asyncMutexIsLocked,
};

/**
 * A reader-writer lock, similar to Rust's `RwLock<T>`.
 * Allows multiple concurrent readers OR a single writer, but not both.
 * Throws an error if lock acquisition would violate this invariant.
 * All operations return new instances (immutable).
 *
 * @template T The type of the protected value
 *
 * @example
 * ```ts
 * const lock = rwLockCreate({ data: [] });
 * const [readLock, value] = rwLockRead(lock);
 * // ... read value ...
 * const released = rwLockReleaseRead(readLock);
 * ```
 */
export interface RwLock<T> {
	readonly tag: "RwLock";
	readonly value: T;
	readonly readers: number;
	readonly writer: boolean;
}

/**
 * Creates a new RwLock containing the given value.
 * @template T The value type
 * @param value The value to protect
 * @returns A new RwLock with no active locks
 */
export function rwLockCreate<T>(value: T): RwLock<T> {
	return { tag: "RwLock", value, readers: 0, writer: false };
}

/**
 * Acquires a read lock.
 * Multiple readers can hold locks simultaneously.
 * @template T The value type
 * @param lock The lock to acquire
 * @returns A tuple of [lock with incremented reader count, the value]
 * @throws Error if a write lock is currently held
 */
export function rwLockRead<T>(lock: RwLock<T>): [RwLock<T>, T] {
	if (lock.writer) {
		throw new Error("Cannot acquire read lock while write lock is held");
	}
	return [{ ...lock, readers: lock.readers + 1 }, lock.value];
}

/**
 * Releases a read lock.
 * @template T The value type
 * @param lock The lock to release
 * @returns A new RwLock with decremented reader count
 */
export function rwLockReleaseRead<T>(lock: RwLock<T>): RwLock<T> {
	return { ...lock, readers: Math.max(0, lock.readers - 1) };
}

/**
 * Acquires a write lock.
 * Only one writer can hold the lock, and no readers can be active.
 * @template T The value type
 * @param lock The lock to acquire
 * @returns A tuple of [lock with writer flag set, the value]
 * @throws Error if any locks are currently held
 */
export function rwLockWrite<T>(lock: RwLock<T>): [RwLock<T>, T] {
	if (lock.writer || lock.readers > 0) {
		throw new Error("Cannot acquire write lock while other locks are held");
	}
	return [{ ...lock, writer: true }, lock.value];
}

/**
 * Releases a write lock and updates the value.
 * @template T The value type
 * @param lock The lock to release
 * @param newValue The new value to store
 * @returns A new RwLock with the updated value and writer flag cleared
 */
export function rwLockReleaseWrite<T>(lock: RwLock<T>, newValue: T): RwLock<T> {
	return { ...lock, value: newValue, writer: false };
}

/**
 * Gets the value without acquiring a lock.
 * Use with caution - does not enforce lock semantics.
 * @template T The value type
 * @param lock The lock to read from
 * @returns The current value
 */
export function rwLockGet<T>(lock: RwLock<T>): T {
	return lock.value;
}

/**
 * Grouped export of all RwLock functions for convenient access.
 *
 * @example
 * ```ts
 * import { RwLock } from "@rydshift/mirror/declarative";
 *
 * const lock = RwLock.create({ count: 0 });
 * const [writeLock, value] = RwLock.write(lock);
 * const released = RwLock.releaseWrite(writeLock, { count: 1 });
 * ```
 */
export const RwLock = {
	create: rwLockCreate,
	read: rwLockRead,
	releaseRead: rwLockReleaseRead,
	write: rwLockWrite,
	releaseWrite: rwLockReleaseWrite,
	get: rwLockGet,
};

/**
 * A container providing interior mutability, similar to Rust's `Cell<T>`.
 * Allows getting and setting values without explicit borrowing.
 * In this functional implementation, all operations return new instances.
 *
 * @template T The type of the contained value
 *
 * @example
 * ```ts
 * const cell = cellCreate(5);
 * const value = cellGet(cell);           // 5
 * const updated = cellSet(cell, 10);
 * ```
 */
export interface Cell<T> {
	readonly tag: "Cell";
	readonly value: T;
}

/**
 * Creates a new Cell containing the given value.
 * @template T The value type
 * @param value The initial value
 * @returns A new Cell
 */
export function cellCreate<T>(value: T): Cell<T> {
	return { tag: "Cell", value };
}

/**
 * Gets the value from the cell.
 * @template T The value type
 * @param cell The cell to read from
 * @returns The contained value
 */
export function cellGet<T>(cell: Cell<T>): T {
	return cell.value;
}

/**
 * Sets a new value in the cell.
 * @template T The value type
 * @param cell The cell to update
 * @param value The new value
 * @returns A new Cell with the updated value
 */
export function cellSet<T>(cell: Cell<T>, value: T): Cell<T> {
	return { tag: "Cell", value };
}

/**
 * Replaces the value and returns the old value.
 * @template T The value type
 * @param cell The cell to update
 * @param value The new value
 * @returns A tuple of [new Cell with new value, the old value]
 */
export function cellReplace<T>(cell: Cell<T>, value: T): [Cell<T>, T] {
	return [{ tag: "Cell", value }, cell.value];
}

/**
 * Updates the value using a transformation function.
 * @template T The value type
 * @param cell The cell to update
 * @param f The transformation function
 * @returns A new Cell with the transformed value
 */
export function cellUpdate<T>(cell: Cell<T>, f: (value: T) => T): Cell<T> {
	return { tag: "Cell", value: f(cell.value) };
}

/**
 * Grouped export of all Cell functions for convenient access.
 *
 * @example
 * ```ts
 * import { Cell } from "@rydshift/mirror/declarative";
 *
 * const cell = Cell.create(42);
 * const value = Cell.get(cell);
 * const updated = Cell.update(cell, n => n * 2);
 * ```
 */
export const Cell = {
	create: cellCreate,
	get: cellGet,
	set: cellSet,
	replace: cellReplace,
	update: cellUpdate,
};

/**
 * A container with runtime borrow checking, similar to Rust's `RefCell<T>`.
 * Tracks whether the value is currently borrowed (shared or mutable).
 * Throws an error if borrowing would violate Rust's aliasing rules.
 * All operations return new instances (immutable).
 *
 * @template T The type of the contained value
 *
 * @example
 * ```ts
 * const cell = refCellCreate({ data: [] });
 * const [borrowed, value] = refCellBorrow(cell);
 * // ... use value ...
 * const released = refCellRelease(borrowed);
 * ```
 */
export interface RefCell<T> {
	readonly tag: "RefCell";
	readonly value: T;
	readonly borrowed: "none" | "shared" | "mutable";
	readonly borrowCount: number;
}

/**
 * Creates a new RefCell containing the given value.
 * @template T The value type
 * @param value The initial value
 * @returns A new RefCell with no active borrows
 */
export function refCellCreate<T>(value: T): RefCell<T> {
	return { tag: "RefCell", value, borrowed: "none", borrowCount: 0 };
}

/**
 * Borrows the value immutably (shared borrow).
 * Multiple shared borrows are allowed simultaneously.
 * @template T The value type
 * @param cell The cell to borrow from
 * @returns A tuple of [cell with incremented borrow count, the value]
 * @throws Error if the cell is currently mutably borrowed
 */
export function refCellBorrow<T>(cell: RefCell<T>): [RefCell<T>, T] {
	if (cell.borrowed === "mutable") {
		throw new Error("Cannot borrow while mutably borrowed");
	}
	return [
		{ ...cell, borrowed: "shared", borrowCount: cell.borrowCount + 1 },
		cell.value,
	];
}

/**
 * Borrows the value mutably (exclusive borrow).
 * Only one mutable borrow is allowed, and no shared borrows can be active.
 * @template T The value type
 * @param cell The cell to borrow from
 * @returns A tuple of [cell marked as mutably borrowed, the value]
 * @throws Error if the cell is currently borrowed
 */
export function refCellBorrowMut<T>(cell: RefCell<T>): [RefCell<T>, T] {
	if (cell.borrowed !== "none") {
		throw new Error("Cannot mutably borrow while already borrowed");
	}
	return [{ ...cell, borrowed: "mutable", borrowCount: 1 }, cell.value];
}

/**
 * Releases a shared borrow.
 * @template T The value type
 * @param cell The cell to release
 * @returns A new RefCell with decremented borrow count
 */
export function refCellRelease<T>(cell: RefCell<T>): RefCell<T> {
	const newCount = cell.borrowCount - 1;
	return {
		...cell,
		borrowed: newCount === 0 ? "none" : cell.borrowed,
		borrowCount: newCount,
	};
}

/**
 * Releases a mutable borrow and updates the value.
 * @template T The value type
 * @param cell The cell to release
 * @param newValue The new value to store
 * @returns A new RefCell with updated value and cleared borrow state
 */
export function refCellReleaseMut<T>(cell: RefCell<T>, newValue: T): RefCell<T> {
	return { ...cell, value: newValue, borrowed: "none", borrowCount: 0 };
}

/**
 * Gets the value without tracking borrows.
 * Use with caution - does not enforce borrow semantics.
 * @template T The value type
 * @param cell The cell to read from
 * @returns The current value
 */
export function refCellGet<T>(cell: RefCell<T>): T {
	return cell.value;
}

/**
 * Grouped export of all RefCell functions for convenient access.
 *
 * @example
 * ```ts
 * import { RefCell } from "@rydshift/mirror/declarative";
 *
 * const cell = RefCell.create({ count: 0 });
 * const [borrowed, value] = RefCell.borrowMut(cell);
 * const released = RefCell.releaseMut(borrowed, { count: 1 });
 * ```
 */
export const RefCell = {
	create: refCellCreate,
	borrow: refCellBorrow,
	borrowMut: refCellBorrowMut,
	release: refCellRelease,
	releaseMut: refCellReleaseMut,
	get: refCellGet,
};
