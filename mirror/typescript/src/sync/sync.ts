import {
	type FmtResult,
	type Formatter,
	placeholder,
} from "../fmt/fmt.ts";
import {
	type DebugStruct,
	debugStruct as debugStructFormatter,
	fieldDebugStruct,
	finishNonExhaustiveDebugStruct,
} from "../fmt/builders.ts";
import { panic, panicking, withCleanup } from "../lang/panic.ts";
import { type Ref, REF_BRAND } from "../lang/ref.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/result.ts";
import type { Debug, Display } from "../lang/traits.ts";
import { DebugBool } from "../bool/bool.ts";
import { DebugStr, DisplayStr } from "../str/records.ts";
import { type Dyn, type ErrorVtable, errorRecord } from "../lang/dyn.ts";
import type { Option } from "../option/option.ts";
import type { SortLayout } from "../slice/sort/layout.ts";

/** `std::sync::TryLockError<T>`, shaped like any other Rust enum with a payload. */
export type TryLockError<T> = { readonly tag: "Poisoned"; readonly 0: PoisonError<T> } | { readonly tag: "WouldBlock" };

/** `sync::PoisonError<T>`: what a lock a panic poisoned gives, holding what it would have. */
export class PoisonError<T> {
	constructor(readonly value: T) {}
}

/** `PoisonError::new`. */
export function newPoisonError<T>(value: T): PoisonError<T> {
	return new PoisonError(value);
}

/** `PoisonError::into_inner`: the guard the poisoned lock was taken with. */
export function intoInnerPoisonError<T>(error: PoisonError<T>): T {
	return error.value;
}

/** `PoisonError::get_ref`: a shared borrow of that guard, which is the guard. */
export function getRefPoisonError<T>(error: PoisonError<T>): T {
	return error.value;
}

const POISONED = "poisoned lock: another task failed inside";

export const DebugPoisonError: Debug<PoisonError<unknown>> = {
	fmt: (_value, formatter: Formatter) => finishNonExhaustiveDebugStruct(debugStructFormatter(formatter, "PoisonError")),
};

export const DisplayPoisonError: Display<PoisonError<unknown>> = {
	fmt: (_value, formatter: Formatter) => DisplayStr.fmt(POISONED, formatter),
};

/** Rust's writes the variant's name as a `str`'s `Debug` does. */
export const DebugTryLockError = {
	fmt: (value: TryLockError<unknown>, formatter: Formatter): FmtResult =>
		DebugStr.fmt(value.tag === "WouldBlock" ? "WouldBlock" : "Poisoned(..)", formatter),
} satisfies Debug<TryLockError<unknown>>;

export const DisplayTryLockError = {
	fmt: (value: TryLockError<unknown>, formatter: Formatter): FmtResult =>
		DisplayStr.fmt(value.tag === "WouldBlock" ? "try_lock failed because the operation would block" : POISONED, formatter),
} satisfies Display<TryLockError<unknown>>;

/** The vtable of a `PoisonError` as `dyn Error`, which writes the same whatever it holds and has no source. */
const POISON_ERROR: ErrorVtable = {
	...errorRecord((_value: unknown): null => null),
	Error: errorRecord((_value: unknown): null => null),
	Debug: { fmt: (value, formatter) => (value instanceof PoisonError ? DebugPoisonError.fmt(value, formatter) : undefined) },
	Display: { fmt: (value, formatter) => (value instanceof PoisonError ? DisplayPoisonError.fmt(value, formatter) : undefined) },
};

/**
 * The deprecated `cause` of a `TryLockError`, which has no source: the `PoisonError` it holds,
 * whose layout is `layout`.
 */
export function causeTryLockError(value: TryLockError<unknown>, layout: SortLayout): Option<Dyn<ErrorVtable>> {
	return value.tag === "Poisoned" ? { data: value[0], layout, vtable: POISON_ERROR } : null;
}

/**
 * Rust's `Flag::done`: a lock is poisoned where a guard given while no panic unwound
 * (`givenPanicking`) drops as one does.
 */
function poisons(givenPanicking: boolean): boolean {
	return !givenPanicking && panicking();
}

/**
 * The `data` field of a lock's `Debug`, written through `guard`, which `drop` then gives back,
 * also as a panic of the field's unwinds.
 */
function lockedField<T, Guard extends { readonly v: T }>(
	builder: DebugStruct,
	guard: Guard,
	inner: Debug<T>,
	drop: (guard: Guard) => undefined,
): undefined {
	withCleanup(
		() => fieldDebugStruct(builder, "data", guard.v, inner),
		() => drop(guard),
	);
}

/** `sync::MutexGuard<T>`: the lock of a `Mutex`, which its drop gives back. */
export class MutexGuard<T> implements Ref<T> {
	readonly [REF_BRAND] = true;
	active = true;

	/** `panicking`: whether a panic was unwinding when it was given, Rust's poison guard. */
	constructor(
		public readonly owner: Mutex<T>,
		readonly panicking: boolean,
	) {}

	get v(): T {
		return this.owner.value;
	}

	set v(value: T) {
		this.owner.value = value;
	}
}

export function DebugMutexGuard<T>(inner: Debug<T>): Debug<MutexGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function DisplayMutexGuard<T>(inner: Display<T>): Display<MutexGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

/** The drop: the mutex poisoned where a panic began to unwind since it was given, then unlocked. */
export function dropMutexGuard<T>(self: MutexGuard<T>): undefined {
	if (!self.active) return;
	self.active = false;
	const poisoned = poisons(self.panicking);
	self.owner.locked = false;
	if (self.owner.link !== undefined) return self.owner.link.put(poisoned);
	if (poisoned) self.owner.poisoned = true;
}

/**
 * A lock whose value is in an island, whose threads may hold it meanwhile: the program takes it
 * there, with the value and whether it is poisoned, and puts the value back as it lets go.
 */
export interface LockLink {
	/** Takes the lock exclusively, waiting for it or not: false where another holds it. */
	take(wait: boolean): boolean;
	/** Reads it, waiting for a write to end or not: false where one prevents it. */
	read(wait: boolean): boolean;
	released(): undefined;
	put(poisons: boolean): undefined;
	poisoned(): boolean;
	clearPoison(): undefined;
}

/** `sync::Mutex<T>`, in a program of one thread: a lock its guard holds until it drops. */
export class Mutex<T> {
	locked = false;
	/** Rust's poison flag. */
	poisoned = false;
	declare link?: LockLink | undefined;

	constructor(public value: T) {}
}

export function newMutex<T>(value: T): Mutex<T> {
	return new Mutex(value);
}

export function intoInner<T>(source: Mutex<T>): Result<T, PoisonError<T>> {
	if (source.locked) panic("rydshift: cannot consume a locked Mutex");
	return source.poisoned ? err(new PoisonError(source.value)) : ok(source.value);
}

/** `Mutex::get_mut` of a value that is an object, which its `&mut` is. */
export function getMut<T>(source: Mutex<T>): Result<T, PoisonError<T>> {
	return source.poisoned ? err(new PoisonError(source.value)) : ok(source.value);
}

export function getMutRef<T>(source: Mutex<T>): Result<Ref<T>, PoisonError<Ref<T>>> {
	const place: Ref<T> = {
		get v(): T {
			return source.value;
		},
		set v(value: T) {
			source.value = value;
		},
	};
	return source.poisoned ? err(new PoisonError(place)) : ok(place);
}

/**
 * `Debug`: a struct of what it holds, taken with `try_lock`, or of `"<locked>"` while it is
 * held, and whether it is poisoned.
 */
export function DebugMutex<T>(inner: Debug<T>): Debug<Mutex<T>> {
	return {
		fmt: (source, formatter: Formatter) => {
			const builder = debugStructFormatter(formatter, "Mutex");
			const taken = tryLock(source);
			if (taken.ok) lockedField(builder, taken.value, inner, dropMutexGuard);
			else if (taken.error.tag === "Poisoned") lockedField(builder, taken.error[0].value, inner, dropMutexGuard);
			else fieldDebugStruct(builder, "data", "<locked>", DebugStr);
			return finishNonExhaustiveDebugStruct(fieldDebugStruct(builder, "poisoned", source.poisoned, DebugBool));
		},
	};
}

/** The guard of the lock just taken, in the error a poisoned lock gives. */
function acquired<T>(self: Mutex<T>): Result<MutexGuard<T>, PoisonError<MutexGuard<T>>> {
	self.locked = true;
	const guard = new MutexGuard(self, panicking());
	return self.poisoned ? err(new PoisonError(guard)) : ok(guard);
}

/**
 * `Mutex::lock`. Rust's never returns where the thread holds the lock: a program of one thread
 * that waits for it never ends, so this panics.
 */
export function lock<T>(self: Mutex<T>): Result<MutexGuard<T>, PoisonError<MutexGuard<T>>> {
	if (self.locked) {
		return panic("rydshift: re-entrant Mutex::lock would deadlock");
	}
	self.link?.take(true);
	return acquired(self);
}

/** `Mutex::clear_poison`. */
export function clearPoison<T>(self: Mutex<T>): undefined {
	if (self.link !== undefined) return self.link.clearPoison();
	self.poisoned = false;
}

/** `Mutex::is_poisoned`: whether a panic poisoned the lock. */
export function isPoisoned<T>(self: Mutex<T>): boolean {
	return self.link === undefined ? self.poisoned : self.link.poisoned();
}

export function tryLock<T>(self: Mutex<T>): Result<MutexGuard<T>, TryLockError<MutexGuard<T>>> {
	if (self.locked || self.link?.take(false) === false) return err({ tag: "WouldBlock" });
	const taken = acquired(self);
	return taken.ok ? ok(taken.value) : err({ tag: "Poisoned", 0: taken.error });
}

/** What the mutex holds, which its drop drops. */
export function readValueMutex<T>(self: Mutex<T>): T {
	return self.value;
}

/** `sync::RwLockReadGuard<T>`: a shared read of an `RwLock`, which its drop gives back. */
export class RwLockReadGuard<T> {
	active = true;

	constructor(public readonly owner: RwLock<T>) {}

	get v(): T {
		return this.owner.value;
	}
}

export function DebugRwLockReadGuard<T>(inner: Debug<T>): Debug<RwLockReadGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function DisplayRwLockReadGuard<T>(inner: Display<T>): Display<RwLockReadGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

/** The drop: one reader fewer. A read never poisons the lock. */
export function dropRwLockReadGuard<T>(self: RwLockReadGuard<T>): undefined {
	if (!self.active) return;
	self.active = false;
	if (self.owner.readers > 0) self.owner.readers -= 1;
	self.owner.link?.released();
}

/** `sync::RwLockWriteGuard<T>`: the write of an `RwLock`, which its drop gives back. */
export class RwLockWriteGuard<T> implements Ref<T> {
	readonly [REF_BRAND] = true;
	active = true;

	/** `panicking`: whether a panic was unwinding when it was given, Rust's poison guard. */
	constructor(
		public readonly owner: RwLock<T>,
		readonly panicking: boolean,
	) {}

	get v(): T {
		return this.owner.value;
	}

	set v(value: T) {
		this.owner.value = value;
	}
}

export function DebugRwLockWriteGuard<T>(inner: Debug<T>): Debug<RwLockWriteGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function DisplayRwLockWriteGuard<T>(inner: Display<T>): Display<RwLockWriteGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

/** The drop: the lock poisoned where a panic began to unwind since it was given, then no longer written. */
export function dropRwLockWriteGuard<T>(self: RwLockWriteGuard<T>): undefined {
	if (!self.active) return;
	self.active = false;
	const poisoned = poisons(self.panicking);
	self.owner.writing = false;
	if (self.owner.link !== undefined) return self.owner.link.put(poisoned);
	if (poisoned) self.owner.poisoned = true;
}

/**
 * `sync::RwLock<T>`, in a program of one thread: shared reads or one write, each held by its
 * guard until it drops, and Rust's poison flag, which only a write guard sets.
 */
export class RwLock<T> {
	readers = 0;
	writing = false;
	poisoned = false;
	declare link?: LockLink | undefined;

	constructor(public value: T) {}
}

export function newRwLock<T>(value: T): RwLock<T> {
	return new RwLock(value);
}

/**
 * `Debug`: a struct of what it holds, read with `try_read`, or of `<locked>` while it is
 * written, and whether it is poisoned.
 */
export function DebugRwLock<T>(inner: Debug<T>): Debug<RwLock<T>> {
	return {
		fmt: (source, formatter: Formatter) => {
			const builder = debugStructFormatter(formatter, "RwLock");
			const taken = tryRead(source);
			if (taken.ok) lockedField(builder, taken.value, inner, dropRwLockReadGuard);
			else if (taken.error.tag === "Poisoned") lockedField(builder, taken.error[0].value, inner, dropRwLockReadGuard);
			else fieldDebugStruct(builder, "data", undefined, placeholder("<locked>"));
			return finishNonExhaustiveDebugStruct(fieldDebugStruct(builder, "poisoned", source.poisoned, DebugBool));
		},
	};
}

/** A shared read just taken, in the error a poisoned lock gives. */
function reading<T>(self: RwLock<T>): Result<RwLockReadGuard<T>, PoisonError<RwLockReadGuard<T>>> {
	self.readers += 1;
	const guard = new RwLockReadGuard(self);
	return self.poisoned ? err(new PoisonError(guard)) : ok(guard);
}

/** `RwLock::try_read`. */
export function tryRead<T>(self: RwLock<T>): Result<RwLockReadGuard<T>, TryLockError<RwLockReadGuard<T>>> {
	if (self.writing || self.link?.read(false) === false) return err({ tag: "WouldBlock" });
	const taken = reading(self);
	return taken.ok ? ok(taken.value) : err({ tag: "Poisoned", 0: taken.error });
}

/**
 * `RwLock::read`. Rust's never returns while the thread writes: a program of one thread that
 * waits for the write to end never ends, so this panics.
 */
export function read<T>(self: RwLock<T>): Result<RwLockReadGuard<T>, PoisonError<RwLockReadGuard<T>>> {
	if (self.writing) return panic("rydshift: RwLock::read would deadlock");
	self.link?.read(true);
	return reading(self);
}

/** `RwLock::write`, which, as `read`, panics where Rust's never returns. */
export function write<T>(self: RwLock<T>): Result<RwLockWriteGuard<T>, PoisonError<RwLockWriteGuard<T>>> {
	if (self.writing || self.readers !== 0) {
		return panic("rydshift: RwLock::write would deadlock");
	}
	self.link?.take(true);
	self.writing = true;
	const guard = new RwLockWriteGuard(self, panicking());
	return self.poisoned ? err(new PoisonError(guard)) : ok(guard);
}

/** What the lock holds, which its drop drops. */
export function readValueRwLock<T>(self: RwLock<T>): T {
	return self.value;
}

/** `RwLock::try_write`. */
export function tryWrite<T>(self: RwLock<T>): Result<RwLockWriteGuard<T>, TryLockError<RwLockWriteGuard<T>>> {
	if (self.writing || self.readers !== 0 || self.link?.take(false) === false) return err({ tag: "WouldBlock" });
	self.writing = true;
	const guard = new RwLockWriteGuard(self, panicking());
	return self.poisoned ? err({ tag: "Poisoned", 0: new PoisonError(guard) }) : ok(guard);
}

/** `RwLock::is_poisoned`. */
export function isPoisonedRwLock<T>(self: RwLock<T>): boolean {
	return self.link === undefined ? self.poisoned : self.link.poisoned();
}

/** `RwLock::clear_poison`. */
export function clearPoisonRwLock<T>(self: RwLock<T>): undefined {
	if (self.link !== undefined) return self.link.clearPoison();
	self.poisoned = false;
}

/** `RwLock::into_inner`. */
export function intoInnerRwLock<T>(source: RwLock<T>): Result<T, PoisonError<T>> {
	return source.poisoned ? err(new PoisonError(source.value)) : ok(source.value);
}

/** `RwLock::get_mut` of a value that is an object, which its `&mut` is. */
export function getMutRwLock<T>(source: RwLock<T>): Result<T, PoisonError<T>> {
	return source.poisoned ? err(new PoisonError(source.value)) : ok(source.value);
}

/** `RwLock::get_mut` of a value held by a reference object. */
export function getMutRefRwLock<T>(source: RwLock<T>): Result<Ref<T>, PoisonError<Ref<T>>> {
	const place: Ref<T> = {
		get v(): T {
			return source.value;
		},
		set v(value: T) {
			source.value = value;
		},
	};
	return source.poisoned ? err(new PoisonError(place)) : ok(place);
}
