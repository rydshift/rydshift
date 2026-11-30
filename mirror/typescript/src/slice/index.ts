// The slice family: what generated code names of it, the layout a sort is handed and how generic
// code composes one.
import type { TryFromSliceError as TryFromSliceErrorObject } from "./try-from-slice-error.ts";

export type { SliceIndexRecord } from "./slice-index.ts";
export type { SortLayout } from "./sort/layout.ts";
export type { RustLayout } from "./sort/rust-layout.ts";
export * as Layouts from "./namespaces/layouts.ts";
export * as TryFromSliceError from "./namespaces/try-from-slice-error.ts";
export type TryFromSliceErrorType = TryFromSliceErrorObject;
