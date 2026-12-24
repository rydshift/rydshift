import type { BorrowRefMut } from "../cell/borrow-guards.ts";
import type { Cell, RefCell } from "../cell/cell.ts";
import type { LazyCell, OnceCell } from "../cell/once.ts";
import type { Reverse } from "../cmp/cmp.ts";
import type { Poll } from "../future/future.ts";
import type { Ref } from "../lang/ref.ts";
import type { AssertUnwindSafe } from "../lang/unwind.ts";
import type { Bound } from "../ops/bound.ts";
import type { Rc, Weak } from "../rc/rc.ts";
import type { Mutex, MutexGuard, PoisonError, RwLock, RwLockWriteGuard, TryLockError } from "../sync/sync.ts";

/**
 * What a call gives back inside a pointer, a cell, a lock, a guard or a wrapper of the standard
 * library's, each value of a type parameter an impl for every `Cow` keeps the place of what it
 * borrows in made the caller's where it lies, so the allocation, the cell or the lock stays the one
 * generic code made and every other holder of it reads the value as the caller holds it, which
 * generic code reads too. A poll and an end of a range are made anew, as they are values.
 */

/** What makes each value the caller's, which keeps each it made for a check to read back. */
export class Making<T, U extends T> {
	private readonly made = new Set<T>();
	constructor(private readonly make: (value: T) => U) {}

	of(value: T): U {
		const made = this.make(value);
		this.made.add(made);
		return made;
	}

	is(value: T): value is U {
		return this.made.has(value);
	}
}

/** `holder`, each of whose values was made the caller's in place, as the holder of those it is. */
export function narrowed<H, G extends H>(holder: H, holds: (holder: H) => holder is G): G {
	if (holds(holder)) return holder;
	throw new Error("rydshift: a value given back that was not made the caller's");
}

/** A `Ref` of a place, as a box the crate reads the address of or a shared reference is. */
export function givenRef<T, U>(place: Ref<T>, make: (value: T) => U): Ref<U>;
export function givenRef<T, U extends T>(place: Ref<T>, make: (value: T) => U): Ref<U> {
	const making = new Making(make);
	place.v = making.of(place.v);
	return narrowed(place, (held: Ref<T>): held is Ref<U> => making.is(held.v));
}

/** `Rc` or `Arc`: the value of the allocation, which every pointer to it shares. */
export function givenRc<T, U>(pointer: Rc<T>, make: (value: T) => U): Rc<U>;
export function givenRc<T, U extends T>(pointer: Rc<T>, make: (value: T) => U): Rc<U> {
	const making = new Making(make);
	pointer.allocation.value = making.of(pointer.allocation.value);
	return narrowed(pointer, (held: Rc<T>): held is Rc<U> => making.is(held.allocation.value));
}

/** `Weak`: the value of the allocation, where one is left. */
export function givenWeak<T, U>(pointer: Weak<T>, make: (value: T) => U): Weak<U>;
export function givenWeak<T, U extends T>(pointer: Weak<T>, make: (value: T) => U): Weak<U> {
	const making = new Making(make);
	const allocation = pointer.allocation;
	if (allocation !== null && allocation.strong > 0) allocation.value = making.of(allocation.value);
	return narrowed(
		pointer,
		(held: Weak<T>): held is Weak<U> =>
			held.allocation === null || held.allocation.strong === 0 || making.is(held.allocation.value),
	);
}

export function givenCell<T, U>(cell: Cell<T>, make: (value: T) => U): Cell<U>;
export function givenCell<T, U extends T>(cell: Cell<T>, make: (value: T) => U): Cell<U> {
	const making = new Making(make);
	cell.value = making.of(cell.value);
	return narrowed(cell, (held: Cell<T>): held is Cell<U> => making.is(held.value));
}

export function givenRefCell<T, U>(cell: RefCell<T>, make: (value: T) => U): RefCell<U>;
export function givenRefCell<T, U extends T>(cell: RefCell<T>, make: (value: T) => U): RefCell<U> {
	const making = new Making(make);
	cell.value = making.of(cell.value);
	return narrowed(cell, (held: RefCell<T>): held is RefCell<U> => making.is(held.value));
}

export function givenMutex<T, U>(lock: Mutex<T>, make: (value: T) => U): Mutex<U>;
export function givenMutex<T, U extends T>(lock: Mutex<T>, make: (value: T) => U): Mutex<U> {
	const making = new Making(make);
	lock.value = making.of(lock.value);
	return narrowed(lock, (held: Mutex<T>): held is Mutex<U> => making.is(held.value));
}

export function givenRwLock<T, U>(lock: RwLock<T>, make: (value: T) => U): RwLock<U>;
export function givenRwLock<T, U extends T>(lock: RwLock<T>, make: (value: T) => U): RwLock<U> {
	const making = new Making(make);
	lock.value = making.of(lock.value);
	return narrowed(lock, (held: RwLock<T>): held is RwLock<U> => making.is(held.value));
}

/** `OnceCell` or `OnceLock`: its value, where it holds one. */
export function givenOnceCell<T, U>(cell: OnceCell<T>, make: (value: T) => U): OnceCell<U>;
export function givenOnceCell<T, U extends T>(cell: OnceCell<T>, make: (value: T) => U): OnceCell<U> {
	const making = new Making(make);
	const slot = cell.slot;
	if (slot.full) slot.value = making.of(slot.value);
	return narrowed(cell, (held: OnceCell<T>): held is OnceCell<U> => !held.slot.full || making.is(held.slot.value));
}

/** `LazyCell` or `LazyLock`: its value, or the value its closure will make, as it makes it. */
export function givenLazyCell<T, U>(cell: LazyCell<T>, make: (value: T) => U): LazyCell<U>;
export function givenLazyCell<T, U extends T>(cell: LazyCell<T>, make: (value: T) => U): LazyCell<U> {
	const making = new Making(make);
	const state = cell.state;
	let forcing: (() => U) | undefined;
	if (state.tag === "init") {
		state.value = making.of(state.value);
	} else if (state.tag === "uninit") {
		const force = state.make;
		forcing = () => making.of(force());
		cell.state = { tag: "uninit", make: forcing };
	}
	return narrowed(cell, (held: LazyCell<T>): held is LazyCell<U> => {
		const now = held.state;
		if (now.tag === "init") return making.is(now.value);
		return now.tag === "poisoned" || now.make === forcing;
	});
}

export function givenReverse<T, U>(wrapped: Reverse<T>, make: (value: T) => U): Reverse<U>;
export function givenReverse<T, U extends T>(wrapped: Reverse<T>, make: (value: T) => U): Reverse<U> {
	const making = new Making(make);
	wrapped[0] = making.of(wrapped[0]);
	return narrowed(wrapped, (held: Reverse<T>): held is Reverse<U> => making.is(held[0]));
}

export function givenAssertUnwindSafe<T, U>(
	wrapped: AssertUnwindSafe<T>,
	make: (value: T) => U,
): AssertUnwindSafe<U>;
export function givenAssertUnwindSafe<T, U extends T>(
	wrapped: AssertUnwindSafe<T>,
	make: (value: T) => U,
): AssertUnwindSafe<U> {
	const making = new Making(make);
	wrapped[0] = making.of(wrapped[0]);
	return narrowed(wrapped, (held: AssertUnwindSafe<T>): held is AssertUnwindSafe<U> => making.is(held[0]));
}

/** `PoisonError`: the guard or the value it gives back. */
export function givenPoisonError<T, U>(error: PoisonError<T>, make: (value: T) => U): PoisonError<U>;
export function givenPoisonError<T, U extends T>(error: PoisonError<T>, make: (value: T) => U): PoisonError<U> {
	const making = new Making(make);
	Object.assign(error, { value: making.of(error.value) });
	return narrowed(error, (held: PoisonError<T>): held is PoisonError<U> => making.is(held.value));
}

export function givenTryLockError<T, U>(error: TryLockError<T>, make: (value: T) => U): TryLockError<U>;
export function givenTryLockError<T, U extends T>(error: TryLockError<T>, make: (value: T) => U): TryLockError<U> {
	if (error.tag === "WouldBlock") return error;
	return { tag: "Poisoned", 0: givenPoisonError(error[0], make) };
}

/** A guard of a `RefCell`, which writes what it guards in the cell's place. */
export function givenRefMut<T, U>(guard: BorrowRefMut<T>, make: (value: T) => U): BorrowRefMut<U>;
export function givenRefMut<T, U extends T>(guard: BorrowRefMut<T>, make: (value: T) => U): BorrowRefMut<U> {
	const making = new Making(make);
	guard.v = making.of(guard.v);
	return narrowed(guard, (held: BorrowRefMut<T>): held is BorrowRefMut<U> => making.is(held.v));
}

export function givenMutexGuard<T, U>(guard: MutexGuard<T>, make: (value: T) => U): MutexGuard<U>;
export function givenMutexGuard<T, U extends T>(guard: MutexGuard<T>, make: (value: T) => U): MutexGuard<U> {
	const making = new Making(make);
	guard.v = making.of(guard.v);
	return narrowed(guard, (held: MutexGuard<T>): held is MutexGuard<U> => making.is(held.v));
}

export function givenRwLockWriteGuard<T, U>(
	guard: RwLockWriteGuard<T>,
	make: (value: T) => U,
): RwLockWriteGuard<U>;
export function givenRwLockWriteGuard<T, U extends T>(
	guard: RwLockWriteGuard<T>,
	make: (value: T) => U,
): RwLockWriteGuard<U> {
	const making = new Making(make);
	guard.v = making.of(guard.v);
	return narrowed(guard, (held: RwLockWriteGuard<T>): held is RwLockWriteGuard<U> => making.is(held.v));
}

export function givenPoll<T, U>(poll: Poll<T>, make: (value: T) => U): Poll<U> {
	return poll.tag === "Ready" ? { tag: "Ready", 0: make(poll[0]) } : poll;
}

export function givenBound<T, U>(bound: Bound<T>, make: (value: T) => U): Bound<U> {
	if (bound.tag === "Included") return { tag: "Included", 0: make(bound[0]) };
	if (bound.tag === "Excluded") return { tag: "Excluded", 0: make(bound[0]) };
	return bound;
}
