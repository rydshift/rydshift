import {
	type Cell,
	type RefCell,
	type BorrowRefMut,
	borrowMut,
	borrowRefCell,
	dropBorrowRef,
	dropBorrowRefMut,
	get as getCell,
	newCell,
	newRefCell,
	replaceCell,
	replaceRefCell,
	set as setCellValue,
	takeCell,
	takeRefCell,
} from "../cell/cell.ts";
import { ok } from "../result/result.ts";
import { stdLocations } from "../lang/std-locations.ts";
import type { Result } from "../result/index.ts";
import type { Debug, Default, Display } from "../lang/traits.ts";
import { pad as padFormatter, writeStrFormatter } from "../fmt/fmt.ts";

/**
 * `std::thread::LocalKey<T>`: a `thread_local!`. The runtime has one thread, so the key holds
 * that thread's value, made by `initializer` the first time it is read.
 */
export class LocalKey<T> {
	slot: { value: T } | undefined = undefined;

	constructor(readonly initializer: () => T) {}
}

export function newLocalKey<T>(initializer: () => T): LocalKey<T> {
	return new LocalKey(initializer);
}

/**
 * The thread's value, made the first time it is read. An initializer that reads its own key
 * makes a value the outer one then replaces, as Rust's lazy storage does; one that panics
 * leaves the key to be made again by the next read.
 */
export function valueOf<T>(key: LocalKey<T>): T {
	if (key.slot !== undefined) return key.slot.value;
	const made = key.initializer();
	key.slot = { value: made };
	return made;
}

export function withKey<T, R>(key: LocalKey<T>, body: (value: T) => R): R {
	return body(valueOf(key));
}

/** `thread::AccessError`: a key read as its thread destroys its values. */
export class AccessError {}

/** `AccessError`, as a struct's builder with no fields writes it. */
export const DebugAccessError: Debug<AccessError> = {
	fmt: (_value, formatter) => writeStrFormatter(formatter, "AccessError"),
};

export const DisplayAccessError: Display<AccessError> = {
	fmt: (_value, formatter) => padFormatter(formatter, "already destroyed"),
};

/** `try_with`: `Err` only for a key read as its thread destroys its values, which a key of a
 * value with no destructor, the only one translated, never is. */
export function tryWith<T, R>(key: LocalKey<T>, body: (value: T) => R): Result<R, AccessError> {
	return ok(body(valueOf(key)));
}

/** `set` of a key of a `Cell`: the value is made of `value` without the initializer where the thread has none yet. */
export function setCell<T>(key: LocalKey<Cell<T>>, value: T): undefined {
	if (key.slot === undefined) {
		key.slot = { value: newCell(value) };
		return;
	}
	setCellValue(key.slot.value, value);
}

export function get<T>(key: LocalKey<Cell<T>>): T {
	return getCell(valueOf(key));
}

export function takeCellKey<T>(key: LocalKey<Cell<T>>, defaultRecord: Default<T>): T {
	return takeCell(valueOf(key), defaultRecord);
}

export function replaceCellKey<T>(key: LocalKey<Cell<T>>, value: T): T {
	return replaceCell(valueOf(key), value);
}

/** `update`: `Cell::update`, which reads the value, then sets what `change` makes of it. */
export function update<T>(key: LocalKey<Cell<T>>, change: (value: T) => T): undefined {
	const cell = valueOf(key);
	setCellValue(cell, change(getCell(cell)));
}

/** `set` of a key of a `RefCell`: written through a mutable borrow where the thread has a value. */
export function setRefCell<T>(key: LocalKey<RefCell<T>>, value: T): undefined {
	if (key.slot === undefined) {
		key.slot = { value: newRefCell(value) };
		return;
	}
	replaceRefCell(key.slot.value, value, stdLocations().library.refCellThreadLocal);
}

export function takeRefCellKey<T>(key: LocalKey<RefCell<T>>, defaultRecord: Default<T>): T {
	return takeRefCell(valueOf(key), defaultRecord);
}

export function replaceRefCellKey<T>(key: LocalKey<RefCell<T>>, value: T): T {
	return replaceRefCell(valueOf(key), value, stdLocations().library.refCellThreadLocal);
}

/** `with_borrow`: `body` handed the value under a shared borrow, given back however it ends. */
export function withBorrow<T, R>(key: LocalKey<RefCell<T>>, body: (value: T) => R): R {
	const guard = borrowRefCell(valueOf(key), stdLocations().library.refCellThreadLocal);
	try {
		return body(guard.v);
	} finally {
		dropBorrowRef(guard);
	}
}

/** `with_borrow_mut` of a value-like value: `body` handed the guard, which is the place of it. */
export function withBorrowMut<T, R>(key: LocalKey<RefCell<T>>, body: (place: BorrowRefMut<T>) => R): R {
	const guard = borrowMut(valueOf(key), stdLocations().library.refCellThreadLocal);
	try {
		return body(guard);
	} finally {
		dropBorrowRefMut(guard);
	}
}

/** `with_borrow_mut` of an object, which is its own mutable borrow. */
export function withBorrowMutObject<T, R>(key: LocalKey<RefCell<T>>, body: (value: T) => R): R {
	const guard = borrowMut(valueOf(key), stdLocations().library.refCellThreadLocal);
	try {
		return body(guard.v);
	} finally {
		dropBorrowRefMut(guard);
	}
}
