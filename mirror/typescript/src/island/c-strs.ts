// The codecs of C strings a worker's message carries: a C string as its bytes with the nul, and
// each error of making one by what it holds, each read back as it was written.

import { FromBytesUntilNulError, type FromBytesWithNulError, FromVecWithNulError, IntoStringError, NulError } from "../ffi/errors.ts";
import { u8 } from "./codec.ts";
import { utf8Error } from "./values.ts";
import { type Reader, readU64, readVariant, unit, type Wire, type Writer, writeU64, writeVariant } from "./wire.ts";
import { ownedVec, vec } from "./runs.ts";

/** A `CStr`, a `CString` or what writes one: its bytes, the nul last. */
export const cBytes: Wire<number[]> = vec(u8);

/** A vector an error gives back: its bytes and the room they grow in. */
const errorBytes: Wire<number[]> = ownedVec(u8);

/** A `usize` position, as eight bytes. */
function writePosition(writer: Writer, position: number): undefined {
	return writeU64(writer, BigInt(position));
}

function readPosition(reader: Reader): number {
	return Number(readU64(reader));
}

export const nulError: Wire<NulError> = {
	encode(writer, error) {
		writePosition(writer, error.position);
		return errorBytes.encode(writer, error.bytes);
	},
	decode(reader) {
		const position = readPosition(reader);
		return new NulError(position, errorBytes.decode(reader));
	},
};

export const fromVecWithNulError: Wire<FromVecWithNulError> = {
	encode(writer, error) {
		if (error.interior === null) {
			writeVariant(writer, 1);
		} else {
			writeVariant(writer, 0);
			writePosition(writer, error.interior);
		}
		return errorBytes.encode(writer, error.bytes);
	},
	decode(reader) {
		const variant = readVariant(reader);
		if (variant !== 0 && variant !== 1) throw new Error("rydshift: a message's `FromVecWithNulError` of no variant");
		const interior = variant === 0 ? readPosition(reader) : null;
		return new FromVecWithNulError(interior, errorBytes.decode(reader));
	},
};

export const intoStringError: Wire<IntoStringError> = {
	encode(writer, error) {
		cBytes.encode(writer, error.inner);
		return utf8Error.encode(writer, error.error);
	},
	decode(reader) {
		const inner = cBytes.decode(reader);
		return new IntoStringError(inner, utf8Error.decode(reader));
	},
};

export const fromBytesWithNulError: Wire<FromBytesWithNulError> = {
	encode(writer, error) {
		if (error.tag === "NotNulTerminated") return writeVariant(writer, 1);
		writeVariant(writer, 0);
		return writePosition(writer, error[0]);
	},
	decode(reader): FromBytesWithNulError {
		const variant = readVariant(reader);
		if (variant === 0) return { tag: "InteriorNul", 0: readPosition(reader) };
		if (variant === 1) return { tag: "NotNulTerminated" };
		throw new Error("rydshift: a message's `FromBytesWithNulError` of no variant");
	},
};

const FROM_BYTES_UNTIL_NUL_ERROR = new FromBytesUntilNulError();

export const fromBytesUntilNulError: Wire<FromBytesUntilNulError> = {
	encode: (writer) => unit.encode(writer, undefined),
	decode: () => FROM_BYTES_UNTIL_NUL_ERROR,
};
