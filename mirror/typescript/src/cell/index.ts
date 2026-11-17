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
export type Cell<T> = CellObject<T>;
export * as RefCell from "./namespaces/ref-cell.ts";
export type RefCell<T> = RefCellObject<T>;
export * as BorrowRef from "./namespaces/borrow-ref.ts";
export type BorrowRef<T> = BorrowRefObject<T>;
export * as BorrowRefMut from "./namespaces/borrow-ref-mut.ts";
export type BorrowRefMut<T> = BorrowRefMutObject<T>;
export * as BorrowError from "./namespaces/borrow-error.ts";
export type BorrowError = BorrowErrorObject;
export * as BorrowMutError from "./namespaces/borrow-mut-error.ts";
export type BorrowMutError = BorrowMutErrorObject;
export * as OnceCell from "./namespaces/once-cell.ts";
export type OnceCell<T> = OnceCellObject<T>;
export * as OnceLock from "./namespaces/once-lock.ts";
export type OnceLock<T> = OnceCellObject<T>;
export * as LazyCell from "./namespaces/lazy-cell.ts";
export type LazyCell<T> = LazyCellObject<T>;
export * as LazyLock from "./namespaces/lazy-lock.ts";
export type LazyLock<T> = LazyCellObject<T>;
