import {
	type Cell,
	type RefCell,
	borrowMut,
	borrowRefCell,
	get as getCell,
	newCell,
	newRefCell,
	replaceCell,
	replaceRefCell,
	set as setCellValue,
	takeCell,
	takeRefCell,
} from "../cell/cell.ts";
import {
	type BorrowRefMut,
	dropBorrowRef,
	dropBorrowRefMut,
} from "../cell/borrow-guards.ts";
import { err, ok } from "../result/result.ts";
import { FORMATTED, panic, unwinding } from "../lang/panic.ts";
import type { Glue } from "../lang/closure.ts";
import { atMainThreadEnd } from "../process/main-thread-end.ts";
import { stdAt } from "../lang/std-site.ts";
import { REF_CELL_THREAD_LOCAL, THREAD_LOCAL_ACCESS } from "../lang/std-locations.ts";
import type { Result } from "../result/result.ts";
import type { Debug, Default, Display } from "../lang/traits.ts";
import { pad as padFormatter, writeStrFormatter } from "../fmt/fmt.ts";
import { errorRecord } from "../lang/dyn.ts";

/** The thread's value of a key: alive, or destroyed once its destructor has begun. */
type Slot<T> = { readonly alive: true; value: T } | { readonly alive: false };

/**
 * `std::thread::LocalKey<T>`: a `thread_local!`. The runtime has one thread, so the key holds
 * that thread's value, made by `initializer` the first time it is read. A value with glue
 * (`dropValue`) is dropped as the main thread ends, the last made first, and the key gives no
 * value from then on; one without glue is never dropped, so its key is never destroyed.
 */
export class LocalKey<T> {
	slot: Slot<T> | undefined = undefined;

	/**
	 * `made` says when the thread has its value: as it first reads it, or, for a `const { .. }`
	 * one, from the start, so that a `set` replaces it rather than stands in for it.
	 */
	constructor(readonly initializer: () => T, readonly dropValue?: (value: T) => void, readonly made: "lazily" | "constantly" = "lazily") {}
}

export function newLocalKey<T>(initializer: () => T, dropValue?: (value: T) => void): LocalKey<T> {
	return new LocalKey(initializer, dropValue);
}

/** The key of a `const { .. }` value with glue. */
export function newConstantLocalKey<T>(initializer: () => T, dropValue: (value: T) => void): LocalKey<T> {
	return new LocalKey(initializer, dropValue, "constantly");
}

/** The thread's slot for a `set`: a `const { .. }` value is the thread's before it is first read, so it is made for the `set` to replace. */
function settingSlot<T>(key: LocalKey<T>): Slot<T> | undefined {
	if (key.made === "constantly" && key.slot === undefined) accessed(key);
	return key.slot;
}

/** Makes `value` the thread's, which has none yet: one with glue is dropped as the main thread
 * ends, as Rust registers its destructor where it first makes it. */
function store<T>(key: LocalKey<T>, value: T): undefined {
	const made: Slot<T> = { alive: true, value };
	key.slot = made;
	const dropValue = key.dropValue;
	if (dropValue === undefined) return;
	atMainThreadEnd(() => {
		if (!made.alive || key.slot !== made) return;
		// The key is destroyed before its value is dropped, so the value's destructor cannot reach it.
		key.slot = { alive: false };
		dropValue(made.value);
	});
}

/**
 * The thread's value, made the first time it is read, or `undefined` once it is destroyed. An
 * initializer that reads its own key makes a value the outer one then replaces and drops, as
 * Rust's lazy storage does; one that panics leaves the key to be made again by the next read.
 */
function accessed<T>(key: LocalKey<T>): { readonly value: T } | undefined {
	const slot = key.slot;
	if (slot !== undefined) return slot.alive ? slot : undefined;
	const made = key.initializer();
	const now = key.slot;
	if (now === undefined) {
		store(key, made);
		return { value: made };
	}
	if (!now.alive) throw new Error("rydshift: a `thread_local!` made again once its thread destroyed it");
	const replaced = now.value;
	now.value = made;
	key.dropValue?.(replaced);
	return { value: made };
}

/** Rust's `panic_access_error`: `with` of a key its thread has destroyed. */
function accessPanic(): never {
	return panic(
		"cannot access a Thread Local Storage value during or after destruction: AccessError",
		FORMATTED,
		"report",
		stdAt(THREAD_LOCAL_ACCESS),
	);
}

/** The panic of `set` on a destroyed key, which drops the value it made as the panic unwinds. */
function refusedSet<T>(key: LocalKey<T>, made: () => T): never {
	try {
		return accessPanic();
	} catch (error) {
		const dropValue = key.dropValue;
		if (dropValue !== undefined) unwinding(error, () => dropValue(made()));
		throw error;
	}
}

/** The thread's value, as `with` reaches it: a destroyed key panics. */
export function valueOf<T>(key: LocalKey<T>): T {
	const reached = accessed(key);
	return reached === undefined ? accessPanic() : reached.value;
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

export const ErrorAccessError = errorRecord((_value: AccessError): null => null);

/** `try_with`: `Err`, with `body` never called, once the key is destroyed. */
export function tryWith<T, R>(key: LocalKey<T>, body: (value: T) => R): Result<R, AccessError> {
	const reached = accessed(key);
	return reached === undefined ? err(new AccessError()) : ok(body(reached.value));
}

/** `set` of a key of a `Cell`: the value is made of `value` without the initializer where the thread has none yet. */
export function setCell<T>(key: LocalKey<Cell<T>>, value: T, dropValue?: Glue<T>): undefined {
	const slot = settingSlot(key);
	if (slot === undefined) return store(key, newCell(value));
	if (!slot.alive) return refusedSet(key, () => newCell(value));
	setCellValue(slot.value, value, dropValue);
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
export function setRefCell<T>(key: LocalKey<RefCell<T>>, value: T, dropValue?: Glue<T>): undefined {
	const slot = settingSlot(key);
	if (slot === undefined) return store(key, newRefCell(value));
	if (!slot.alive) return refusedSet(key, () => newRefCell(value));
	let previous: T;
	try {
		previous = replaceRefCell(slot.value, value, stdAt(REF_CELL_THREAD_LOCAL));
	} catch (error) {
		if (dropValue !== undefined) unwinding(error, () => dropValue(value));
		throw error;
	}
	dropValue?.(previous);
}

export function takeRefCellKey<T>(key: LocalKey<RefCell<T>>, defaultRecord: Default<T>): T {
	return takeRefCell(valueOf(key), defaultRecord);
}

export function replaceRefCellKey<T>(key: LocalKey<RefCell<T>>, value: T): T {
	return replaceRefCell(valueOf(key), value, stdAt(REF_CELL_THREAD_LOCAL));
}

/** `with_borrow`: `body` handed the value under a shared borrow, given back however it ends. */
export function withBorrow<T, R>(key: LocalKey<RefCell<T>>, body: (value: T) => R): R {
	const guard = borrowRefCell(valueOf(key), stdAt(REF_CELL_THREAD_LOCAL));
	try {
		return body(guard.v);
	} finally {
		dropBorrowRef(guard);
	}
}

/** `with_borrow_mut` of a value-like value: `body` handed the guard, which is the place of it. */
export function withBorrowMut<T, R>(key: LocalKey<RefCell<T>>, body: (place: BorrowRefMut<T>) => R): R {
	const guard = borrowMut(valueOf(key), stdAt(REF_CELL_THREAD_LOCAL));
	try {
		return body(guard);
	} finally {
		dropBorrowRefMut(guard);
	}
}

/** `with_borrow_mut` of an object, which is its own mutable borrow. */
export function withBorrowMutObject<T, R>(key: LocalKey<RefCell<T>>, body: (value: T) => R): R {
	const guard = borrowMut(valueOf(key), stdAt(REF_CELL_THREAD_LOCAL));
	try {
		return body(guard.v);
	} finally {
		dropBorrowRefMut(guard);
	}
}
