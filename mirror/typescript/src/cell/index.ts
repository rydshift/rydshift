import type {
	BorrowError as BorrowErrorObject,
	BorrowMutError as BorrowMutErrorObject,
	Cell as CellObject,
	RefCell as RefCellObject,
} from "./cell.ts";
import type {
	BorrowRef as BorrowRefObject,
	BorrowRefMut as BorrowRefMutObject,
} from "./borrow-guards.ts";
import type { LazyCell as LazyCellObject, OnceCell as OnceCellObject } from "./once.ts";

export * as Cell from "./namespaces/cell.ts";
export type CellType<T> = CellObject<T>;
export * as RefCell from "./namespaces/ref-cell.ts";
export type RefCellType<T> = RefCellObject<T>;
export * as BorrowRef from "./namespaces/borrow-ref.ts";
export type BorrowRefType<T> = BorrowRefObject<T>;
export * as BorrowRefMut from "./namespaces/borrow-ref-mut.ts";
export type BorrowRefMutType<T> = BorrowRefMutObject<T>;
export * as BorrowError from "./namespaces/borrow-error.ts";
export type BorrowErrorType = BorrowErrorObject;
export * as BorrowMutError from "./namespaces/borrow-mut-error.ts";
export type BorrowMutErrorType = BorrowMutErrorObject;
export * as OnceCell from "./namespaces/once-cell.ts";
export type OnceCellType<T> = OnceCellObject<T>;
export * as OnceLock from "./namespaces/once-lock.ts";
export type OnceLockType<T> = OnceCellObject<T>;
export * as LazyCell from "./namespaces/lazy-cell.ts";
export type LazyCellType<T> = LazyCellObject<T>;
export * as LazyLock from "./namespaces/lazy-lock.ts";
export type LazyLockType<T> = LazyCellObject<T>;
