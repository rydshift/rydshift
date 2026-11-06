import type {
	BorrowError as BorrowErrorObject,
	BorrowMutError as BorrowMutErrorObject,
	BorrowRef as BorrowRefObject,
	BorrowRefMut as BorrowRefMutObject,
	Cell as CellObject,
	RefCell as RefCellObject,
} from "./cell.ts";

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
