// The errors of making a C string, and what each gives back.

import type { Utf8Error } from "../str/utf8-error.ts";

/** `ffi::NulError`: where `CString::new` found a nul, and the vector it made of what it was given. */
export class NulError {
	constructor(
		readonly position: number,
		readonly bytes: number[],
	) {}
}

/** `ffi::FromVecWithNulError`: the position of an interior nul, or `null` where none ends the
 * bytes, and the vector given back. */
export class FromVecWithNulError {
	constructor(
		readonly interior: number | null,
		readonly bytes: number[],
	) {}
}

/** `ffi::IntoStringError`: the C string that is not UTF-8, and where it stops being. */
export class IntoStringError {
	constructor(
		readonly inner: number[],
		readonly error: Utf8Error,
	) {}
}

/** `ffi::FromBytesWithNulError`: an interior nul, at its position, or none at the end. */
export type FromBytesWithNulError = { readonly tag: "InteriorNul"; readonly 0: number } | { readonly tag: "NotNulTerminated" };

/** `ffi::FromBytesUntilNulError`: bytes that hold no nul. */
export class FromBytesUntilNulError {}

/** `nul_position` and `into_vec` of a `NulError`. */
export const nulPosition = (error: NulError): number => error.position;
export const nulErrorIntoVec = (error: NulError): number[] => error.bytes;

/** `as_bytes` and `into_bytes` of a `FromVecWithNulError`. */
export const fromVecErrorAsBytes = (error: FromVecWithNulError): number[] => error.bytes;
export const fromVecErrorIntoBytes = (error: FromVecWithNulError): number[] => error.bytes;

/** `into_cstring` and `utf8_error` of an `IntoStringError`. */
export const intoCString = (error: IntoStringError): number[] => error.inner;
export const utf8Error = (error: IntoStringError): Utf8Error => error.error;
