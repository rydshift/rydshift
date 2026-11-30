import type { ParseIntError as ParseIntErrorObject, TryFromIntError as TryFromIntErrorObject } from "./errors.ts";

export * as I8 from "./namespaces/i8.ts";
export * as I16 from "./namespaces/i16.ts";
export * as I32 from "./namespaces/i32.ts";
export * as I64 from "./namespaces/i64.ts";
export * as I64Number from "./namespaces/i64-number.ts";
export * as I128 from "./namespaces/i128.ts";
export * as I128Number from "./namespaces/i128-number.ts";
export * as Isize from "./namespaces/isize.ts";
export * as IsizeWide from "./namespaces/isize-wide.ts";
export * as U8 from "./namespaces/u8.ts";
export * as U16 from "./namespaces/u16.ts";
export * as U32 from "./namespaces/u32.ts";
export * as U64 from "./namespaces/u64.ts";
export * as U64Number from "./namespaces/u64-number.ts";
export * as U128 from "./namespaces/u128.ts";
export * as U128Number from "./namespaces/u128-number.ts";
export * as Usize from "./namespaces/usize.ts";
export * as UsizeWide from "./namespaces/usize-wide.ts";
export * as ParseIntError from "./namespaces/parse-int-error.ts";
export * as IntegerCrossing from "./namespaces/integer-crossing.ts";
export type ParseIntErrorType = ParseIntErrorObject;
export * as TryFromIntError from "./namespaces/try-from-int-error.ts";
export type TryFromIntErrorType = TryFromIntErrorObject;

export type { ParseIntErrorKind } from "./errors.ts";
export type { CastSourceKind, IntegerNamespace, IntKindName } from "./types.ts";
