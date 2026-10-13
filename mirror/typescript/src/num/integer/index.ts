import type { ParseIntError as ParseIntErrorObject, TryFromIntError as TryFromIntErrorObject } from "./errors.ts";

export * as I8 from "./namespaces/i8.ts";
export * as I16 from "./namespaces/i16.ts";
export * as I32 from "./namespaces/i32.ts";
export * as I64 from "./namespaces/i64.ts";
export * as I128 from "./namespaces/i128.ts";
export * as Isize from "./namespaces/isize.ts";
export * as U8 from "./namespaces/u8.ts";
export * as U16 from "./namespaces/u16.ts";
export * as U32 from "./namespaces/u32.ts";
export * as U64 from "./namespaces/u64.ts";
export * as U128 from "./namespaces/u128.ts";
export * as Usize from "./namespaces/usize.ts";
export * as ParseIntError from "./namespaces/parse-int-error.ts";
export type ParseIntError = ParseIntErrorObject;
export * as TryFromIntError from "./namespaces/try-from-int-error.ts";
export type TryFromIntError = TryFromIntErrorObject;

export type { ParseIntErrorKind } from "./errors.ts";
export type { CastSourceKind, IntegerNamespace, IntKindName } from "./types.ts";
