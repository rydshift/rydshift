// The records of a C string and of the errors of making one: a C string written as `ByteStr`
// writes its bytes before the nul, compared and hashed by its bytes, and each error as Rust
// derives and writes it.

import type { Cow } from "../borrow/cow.ts";
import type { Ordering } from "../cmp/index.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import { type FmtResult, type Formatter, pad, writeStrFormatter } from "../fmt/fmt.ts";
import type { Hasher } from "../hash/hash.ts";
import type { Dyn } from "../lang/index.ts";
import type { Location } from "../lang/location.ts";
import type { ErrorVtable } from "../lang/dyn.ts";
import type { Clone, Debug, Default, Display, FromStr, Hash, Ord, PartialEq, PartialOrd } from "../lang/traits.ts";
import { DebugUnit } from "../lang/unit.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";
import { Debug as DebugUsize } from "../num/integer/namespaces/usize.ts";
import { displayOsStr } from "../path/display.ts";
import { compareBytes, equalBytes } from "../path/os-str.ts";
import { CloneUtf8Error, DebugUtf8Error, DisplayUtf8Error, PartialEqUtf8Error } from "../str/utf8-error.ts";
import { made } from "../vec/capacity.ts";
import { Debug as DebugVec } from "../vec/records.ts";
import { type CBytes, C_BYTES, content, empty, indexFrom, newOfText, toOwned } from "./c-str.ts";
import { debugCStr } from "./debug.ts";
import { type FromBytesUntilNulError, type FromBytesWithNulError, FromVecWithNulError, IntoStringError, NulError } from "./errors.ts";

/** A C string, or a `Cow` of one, as either side of a comparison holds it. */
export type CViewed = readonly number[] | Cow<readonly number[], CBytes>;

function bytesOf(value: CViewed): readonly number[] {
	return "tag" in value ? value[0] : value;
}

function ordering(compared: number): Ordering {
	return compared < 0 ? "Less" : compared > 0 ? "Greater" : "Equal";
}

/** `Debug for CStr`, for `CString` and for `c_str::Display`. */
export const DebugCStr: Debug<readonly number[]> = { fmt: (text, formatter) => debugCStr(content(text), formatter) };

/** `Display for c_str::Display`: `ByteStr`'s, of the bytes before the nul. */
export const DisplayCStr: Display<readonly number[]> = { fmt: (text, formatter) => displayOsStr(content(text), formatter) };

/** C strings, and `Cow`s of them, compared by their bytes. */
export const EqCStr: PartialEq<CViewed> = { isEq: true, eq: (left, right) => equalBytes(bytesOf(left), bytesOf(right)) };

/** `CStr`'s order of the bytes before the nul, which `CString`'s derive, comparing them with it,
 * agrees with: no other byte is less than the nul. */
export const OrdCStr: PartialOrd<readonly number[]> & Ord<readonly number[]> = {
	partialCmp: (left, right) => ordering(compareBytes(left, right)),
	cmp: (left, right) => ordering(compareBytes(left, right)),
};

/** Both derives hash the bytes with the nul as `[u8]` hashes them: a length prefix, then one write. */
export const HashCStr: Hash<readonly number[]> = {
	hash: (bytes, state: Hasher) => {
		state.writeLengthPrefix(bytes.length);
		return state.write(bytes.slice());
	},
};

/** `Clone for CString` and for `Box<CStr>`: a copy of the box. */
export const CloneCStr: Clone<CBytes> = { clone: (text) => toOwned(text) };

export const DefaultCStr: Default<CBytes> = { default: () => empty() };

/** `FromStr for CString`: `CString::new` of the text. */
export const FromStrCStr: FromStr<CBytes, NulError> = { fromStr: (text) => newOfText(text) };

/** `Index<RangeFull> for CString`: the C string it owns. */
export const IndexCStr = { index: (text: CBytes): CBytes => text };

/** `Index<RangeFrom<usize>> for CStr`: the C string from a position before its end. */
export const IndexFromCStr = {
	index: (text: CBytes, range: { readonly start: number | bigint }, at?: Location): CBytes => indexFrom(text, range, at),
};

/** A copy of `bytes` of exactly their room. */
function copied(bytes: readonly number[]): number[] {
	return made(bytes.slice(), C_BYTES, bytes.length);
}

const sourceless = (_value: unknown): null => null;

export const DebugNulError: Debug<NulError> = {
	fmt: (error, formatter) =>
		finishDebugTuple(fieldDebugTuple(fieldDebugTuple(debugTuple(formatter, "NulError"), error.position, DebugUsize), error.bytes, DebugVec(DebugU8))),
};
export const DisplayNulError: Display<NulError> = {
	fmt: (error, formatter) => writeStrFormatter(formatter, `nul byte found in provided data at position: ${error.position}`),
};
export const CloneNulError: Clone<NulError> = { clone: (error) => new NulError(error.position, copied(error.bytes)) };
export const EqNulError: PartialEq<NulError> = {
	isEq: true,
	eq: (left, right) => left.position === right.position && equalBytes(left.bytes, right.bytes),
};
export const ErrorNulError = { source: sourceless };

/** The derive's, of its private kind and its bytes. */
export const DebugFromVecWithNulError: Debug<FromVecWithNulError> = {
	fmt: (error, formatter) => {
		const kind: Debug<number | null> = {
			fmt: (interior, inner): FmtResult =>
				interior === null
					? writeStrFormatter(inner, "NotNulTerminated")
					: finishDebugTuple(fieldDebugTuple(debugTuple(inner, "InteriorNul"), interior, DebugUsize)),
		};
		return finishDebugStruct(
			fieldDebugStruct(fieldDebugStruct(debugStruct(formatter, "FromVecWithNulError"), "error_kind", error.interior, kind), "bytes", error.bytes, DebugVec(DebugU8)),
		);
	},
};
export const DisplayFromVecWithNulError: Display<FromVecWithNulError> = {
	fmt: (error, formatter) =>
		writeStrFormatter(
			formatter,
			error.interior === null ? "data provided is not nul terminated" : `data provided contains an interior nul byte at pos ${error.interior}`,
		),
};
export const CloneFromVecWithNulError: Clone<FromVecWithNulError> = {
	clone: (error) => new FromVecWithNulError(error.interior, copied(error.bytes)),
};
export const EqFromVecWithNulError: PartialEq<FromVecWithNulError> = {
	isEq: true,
	eq: (left, right) => left.interior === right.interior && equalBytes(left.bytes, right.bytes),
};
export const ErrorFromVecWithNulError = { source: sourceless };

export const DebugIntoStringError: Debug<IntoStringError> = {
	fmt: (error, formatter) =>
		finishDebugStruct(fieldDebugStruct(fieldDebugStruct(debugStruct(formatter, "IntoStringError"), "inner", error.inner, DebugCStr), "error", error.error, DebugUtf8Error)),
};
/** The message, padded as a `str` is. */
export const DisplayIntoStringError: Display<IntoStringError> = {
	fmt: (_error, formatter: Formatter) => pad(formatter, "C string contained non-utf8 bytes"),
};
export const CloneIntoStringError: Clone<IntoStringError> = {
	clone: (error) => new IntoStringError(toOwned(error.inner), CloneUtf8Error.clone(error.error)),
};
export const EqIntoStringError: PartialEq<IntoStringError> = {
	isEq: true,
	eq: (left, right) => equalBytes(left.inner, right.inner) && PartialEqUtf8Error.eq(left.error, right.error),
};
/** Its source is the `Utf8Error` it holds. */
export const ErrorIntoStringError = {
	source: (error: IntoStringError): Dyn<ErrorVtable> => ({
		data: error.error,
		layout: undefined,
		vtable: { source: sourceless, Error: { source: sourceless }, Debug: DebugUtf8Error, Display: DisplayUtf8Error },
	}),
};

export const DebugFromBytesWithNulError: Debug<FromBytesWithNulError<number | bigint>> = {
	fmt: (error, formatter) =>
		error.tag === "NotNulTerminated"
			? writeStrFormatter(formatter, "NotNulTerminated")
			: finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "InteriorNul"), "position", error[0], DebugUsize)),
};
export const DisplayFromBytesWithNulError: Display<FromBytesWithNulError<number | bigint>> = {
	fmt: (error, formatter) =>
		writeStrFormatter(
			formatter,
			error.tag === "NotNulTerminated" ? "data provided is not nul terminated" : `data provided contains an interior nul byte at byte position ${error[0]}`,
		),
};
/** Its own copy, of whichever position the program holds. */
export const CloneFromBytesWithNulError = {
	clone: <Position>(error: FromBytesWithNulError<Position>): FromBytesWithNulError<Position> => error,
};
export const EqFromBytesWithNulError: PartialEq<FromBytesWithNulError<number | bigint>> = {
	isEq: true,
	eq: (left, right) => (left.tag === "NotNulTerminated" ? right.tag === "NotNulTerminated" : right.tag === "InteriorNul" && left[0] === right[0]),
};
export const ErrorFromBytesWithNulError = { source: sourceless };

/** The derive's, of the unit it holds. */
export const DebugFromBytesUntilNulError: Debug<FromBytesUntilNulError> = {
	fmt: (_error, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "FromBytesUntilNulError"), undefined, DebugUnit)),
};
export const DisplayFromBytesUntilNulError: Display<FromBytesUntilNulError> = {
	fmt: (_error, formatter) => writeStrFormatter(formatter, "data provided does not contain a nul"),
};
export const CloneFromBytesUntilNulError: Clone<FromBytesUntilNulError> = { clone: (error) => error };
export const EqFromBytesUntilNulError: PartialEq<FromBytesUntilNulError> = { isEq: true, eq: () => true };
export const ErrorFromBytesUntilNulError = { source: sourceless };
