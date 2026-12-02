import type {
	Mutex as MutexObject,
	MutexGuard as MutexGuardObject,
	PoisonError as PoisonErrorObject,
	RwLock as RwLockObject,
	RwLockReadGuard as RwLockReadGuardObject,
	RwLockWriteGuard as RwLockWriteGuardObject,
} from "./sync.ts";
import type { Once as OnceObject, OnceState as OnceStateObject } from "./once.ts";

export * as Mutex from "./namespaces/mutex.ts";
export type MutexType<T> = MutexObject<T>;
export * as MutexGuard from "./namespaces/mutex-guard.ts";
export type MutexGuardType<T> = MutexGuardObject<T>;
export * as RwLock from "./namespaces/rw-lock.ts";
export type RwLockType<T> = RwLockObject<T>;
export * as RwLockReadGuard from "./namespaces/rw-lock-read-guard.ts";
export type RwLockReadGuardType<T> = RwLockReadGuardObject<T>;
export * as RwLockWriteGuard from "./namespaces/rw-lock-write-guard.ts";
export type RwLockWriteGuardType<T> = RwLockWriteGuardObject<T>;
export * as PoisonError from "./namespaces/poison-error.ts";
export type PoisonErrorType<T> = PoisonErrorObject<T>;
export * as TryLockError from "./namespaces/try-lock-error.ts";
export * as SendError from "./namespaces/send-error.ts";
export * as TrySendError from "./namespaces/try-send-error.ts";
export * as RecvError from "./namespaces/recv-error.ts";
export * as TryRecvError from "./namespaces/try-recv-error.ts";
export * as RecvTimeoutError from "./namespaces/recv-timeout-error.ts";
export * as Once from "./namespaces/once.ts";
export type OnceType = OnceObject;
export * as OnceState from "./namespaces/once-state.ts";
export type OnceStateType = OnceStateObject;
export type { TryLockError as TryLockErrorType } from "./sync.ts";
