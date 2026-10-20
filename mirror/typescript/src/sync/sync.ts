import {
	type Formatter,
	placeholder,
	debugStruct as debugStructFormatter,
	fieldDebugStruct,
	finishNonExhaustiveDebugStruct,
} from "../fmt/fmt.ts";
import { panic } from "../lang/panic.ts";
import { type Ref, REF_BRAND } from "../lang/ref.ts";
import { err, ok } from "../result/result.ts";
import type { Result } from "../result/index.ts";
import type { Debug, Display } from "../lang/traits.ts";
import { DebugBool } from "../bool/bool.ts";
import { DebugStr } from "../str/records.ts";
import type { TryLockError } from "./index.ts";

export class PoisonError<T> {
	constructor(readonly value: T) {}
}

/** `PoisonError::into_inner`: the guard the poisoned lock was taken with. */
export function intoInnerPoisonError<T>(error: PoisonError<T>): T {
	return error.value;
}

/** `PoisonError::get_ref`: a shared borrow of that guard, which is the guard. */
export function getRefPoisonError<T>(error: PoisonError<T>): T {
	return error.value;
}

export const DebugPoisonError: Debug<PoisonError<unknown>> = {
	fmt: (_value, formatter: Formatter) => finishNonExhaustiveDebugStruct(debugStructFormatter(formatter, "PoisonError")),
};

export const DebugTryLockError = {
		fmt: (value: TryLockError<unknown>, formatter: Formatter) =>
			DebugStr.fmt(value.tag === "WouldBlock" ? "WouldBlock" : "Poisoned(..)", formatter),
	} satisfies Debug<TryLockError<unknown>>;

export class MutexGuard<T> implements Ref<T> {
	readonly [REF_BRAND] = true;
	active = true;

	constructor(public readonly owner: Mutex<T>) {}

	get v(): T {
		return readValueMutex(this.owner);
	}

	set v(value: T) {
		writeValueMutex(this.owner, value);
	}
}

export function DebugMutexGuard<T>(inner: Debug<T>): Debug<MutexGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function DisplayMutexGuard<T>(inner: Display<T>): Display<MutexGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function dropMutexGuard<T>(self: MutexGuard<T>): undefined {
	if (!self.active) return;
	self.active = false;
	release(self.owner);
}

export class Mutex<T> {
	locked = false;

	constructor(public value: T) {}
}

export function newMutex<T>(value: T): Mutex<T> {
	return new Mutex(value);
}

export function intoInner<T>(source: Mutex<T>): Result<T, PoisonError<T>> {
	if (source.locked) panic("rydshift: cannot consume a locked Mutex");
	return ok(source.value);
}

export function getMut<T extends object>(source: Mutex<T>): Result<T, PoisonError<T>> {
	return ok(source.value);
}

export function getMutRef<T>(source: Mutex<T>): Result<Ref<T>, PoisonError<Ref<T>>> {
	return ok({
		get v(): T {
			return source.value;
		},
		set v(value: T) {
			source.value = value;
		},
	});
}

export function DebugMutex<T>(inner: Debug<T>): Debug<Mutex<T>> {
	return {
		fmt: (source, formatter: Formatter) => {
			const builder = debugStructFormatter(formatter, "Mutex");
			if (source.locked) fieldDebugStruct(builder, "data", "<locked>", DebugStr);
			else fieldDebugStruct(builder, "data", source.value, inner);
			finishNonExhaustiveDebugStruct(fieldDebugStruct(builder, "poisoned", false, DebugBool));
		},
	};
}

export function lock<T>(self: Mutex<T>): Result<MutexGuard<T>, PoisonError<MutexGuard<T>>> {
	if (self.locked) {
		return panic("rydshift: re-entrant Mutex::lock would deadlock");
	}
	self.locked = true;
	return ok(new MutexGuard(self));
}

export function tryLock<T>(self: Mutex<T>): Result<MutexGuard<T>, TryLockError<MutexGuard<T>>> {
	if (self.locked) return err({ tag: "WouldBlock" });
	self.locked = true;
	return ok(new MutexGuard(self));
}

export function readValueMutex<T>(self: Mutex<T>): T {
	return self.value;
}

export function writeValueMutex<T>(self: Mutex<T>, value: T): undefined {
	self.value = value;
}

export function release<T>(self: Mutex<T>): undefined {
	self.locked = false;
}

export class RwLockReadGuard<T> {
	active = true;

	constructor(public readonly owner: RwLock<T>) {}

	get v(): T {
		return readValueRwLock(this.owner);
	}
}

export function DebugRwLockReadGuard<T>(inner: Debug<T>): Debug<RwLockReadGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function DisplayRwLockReadGuard<T>(inner: Display<T>): Display<RwLockReadGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function dropRwLockReadGuard<T>(self: RwLockReadGuard<T>): undefined {
	if (!self.active) return;
	self.active = false;
	releaseRead(self.owner);
}

export class RwLockWriteGuard<T> implements Ref<T> {
	readonly [REF_BRAND] = true;
	active = true;

	constructor(public readonly owner: RwLock<T>) {}

	get v(): T {
		return readValueRwLock(this.owner);
	}

	set v(value: T) {
		writeValueRwLock(this.owner, value);
	}
}

export function DebugRwLockWriteGuard<T>(inner: Debug<T>): Debug<RwLockWriteGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function DisplayRwLockWriteGuard<T>(inner: Display<T>): Display<RwLockWriteGuard<T>> {
	return { fmt: (guard, formatter) => inner.fmt(guard.v, formatter) };
}

export function dropRwLockWriteGuard<T>(self: RwLockWriteGuard<T>): undefined {
	if (!self.active) return;
	self.active = false;
	releaseWrite(self.owner);
}

export class RwLock<T> {
	readers = 0;
	writing = false;

	constructor(public value: T) {}
}

export function newRwLock<T>(value: T): RwLock<T> {
	return new RwLock(value);
}

export function DebugRwLock<T>(inner: Debug<T>): Debug<RwLock<T>> {
	return {
		fmt: (source, formatter: Formatter) => {
			const builder = debugStructFormatter(formatter, "RwLock");
			if (source.writing) fieldDebugStruct(builder, "data", undefined, placeholder("<locked>"));
			else fieldDebugStruct(builder, "data", source.value, inner);
			finishNonExhaustiveDebugStruct(fieldDebugStruct(builder, "poisoned", false, DebugBool));
		},
	};
}

export function read<T>(self: RwLock<T>): Result<RwLockReadGuard<T>, PoisonError<RwLockReadGuard<T>>> {
	if (self.writing) return panic("rydshift: RwLock::read would deadlock");
	self.readers += 1;
	return ok(new RwLockReadGuard(self));
}

export function write<T>(self: RwLock<T>): Result<RwLockWriteGuard<T>, PoisonError<RwLockWriteGuard<T>>> {
	if (self.writing || self.readers !== 0) {
		return panic("rydshift: RwLock::write would deadlock");
	}
	self.writing = true;
	return ok(new RwLockWriteGuard(self));
}

export function readValueRwLock<T>(self: RwLock<T>): T {
	return self.value;
}

export function writeValueRwLock<T>(self: RwLock<T>, value: T): undefined {
	self.value = value;
}

export function releaseRead<T>(self: RwLock<T>): undefined {
	if (self.readers > 0) self.readers -= 1;
}

export function releaseWrite<T>(self: RwLock<T>): undefined {
	self.writing = false;
}
