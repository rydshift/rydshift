import type {
	FromBytesUntilNulError as FromBytesUntilNulErrorObject,
	FromBytesWithNulError as FromBytesWithNulErrorValue,
	FromVecWithNulError as FromVecWithNulErrorObject,
	IntoStringError as IntoStringErrorObject,
	NulError as NulErrorObject,
} from "./errors.ts";
import type { CBytes } from "./c-str.ts";
export * as CStr from "./namespaces/c-str.ts";
export type CStrType = CBytes;
export type { CStrBytes } from "./bytes.ts";
export * as NulError from "./namespaces/nul-error.ts";
export type NulErrorType = NulErrorObject;
export * as FromVecWithNulError from "./namespaces/from-vec-with-nul-error.ts";
export type FromVecWithNulErrorType = FromVecWithNulErrorObject;
export * as IntoStringError from "./namespaces/into-string-error.ts";
export type IntoStringErrorType = IntoStringErrorObject;
export * as FromBytesWithNulError from "./namespaces/from-bytes-with-nul-error.ts";
export type FromBytesWithNulErrorType<Position = number> = FromBytesWithNulErrorValue<Position>;
export * as FromBytesUntilNulError from "./namespaces/from-bytes-until-nul-error.ts";
export type FromBytesUntilNulErrorType = FromBytesUntilNulErrorObject;
