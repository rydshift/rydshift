import type {
	Mutex as MutexObject,
	MutexGuard as MutexGuardObject,
	PoisonError as PoisonErrorObject,
	RwLock as RwLockObject,
	RwLockReadGuard as RwLockReadGuardObject,
	RwLockWriteGuard as RwLockWriteGuardObject,
} from "./sync.ts";

export * as Mutex from "./namespaces/mutex.ts";
export type Mutex<T> = MutexObject<T>;
export * as MutexGuard from "./namespaces/mutex-guard.ts";
export type MutexGuard<T> = MutexGuardObject<T>;
export * as RwLock from "./namespaces/rw-lock.ts";
export type RwLock<T> = RwLockObject<T>;
export * as RwLockReadGuard from "./namespaces/rw-lock-read-guard.ts";
export type RwLockReadGuard<T> = RwLockReadGuardObject<T>;
export * as RwLockWriteGuard from "./namespaces/rw-lock-write-guard.ts";
export type RwLockWriteGuard<T> = RwLockWriteGuardObject<T>;
export * as PoisonError from "./namespaces/poison-error.ts";
export type PoisonError<T> = PoisonErrorObject<T>;
export * as TryLockError from "./namespaces/try-lock-error.ts";
export * as SendError from "./namespaces/send-error.ts";
export * as TrySendError from "./namespaces/try-send-error.ts";
export * as RecvError from "./namespaces/recv-error.ts";
export * as TryRecvError from "./namespaces/try-recv-error.ts";
export * as RecvTimeoutError from "./namespaces/recv-timeout-error.ts";
/** `std::sync::TryLockError<T>`, shaped like any other Rust enum with a payload. */
export type TryLockError<T> = { readonly tag: "Poisoned"; readonly 0: PoisonErrorObject<T> } | { readonly tag: "WouldBlock" };
