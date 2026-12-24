// Owned conversions that hand a buffer on, for a program that reads where text or bytes lie: what
// one makes lies where the buffer it was made of did, as Rust's reuses that allocation.
import { elementsAt, placePart, rowAddress, rowPlace } from "../lang/address.ts";
import type { Result } from "../result/result.ts";
import { ok } from "../result/result.ts";
import type { FromUtf8Error } from "../str/utf8-error.ts";
import { bufferOf } from "../vec/capacity.ts";
import { bufferPlace } from "./buffer.ts";
import { fromUtf8, fromUtf8Unchecked, intoBytes } from "./bytes.ts";
import { type RustString, StringBuffer } from "./rust-string.ts";

/** `bytes`, a vector of the buffer of `owner`: its elements lie where the string's text did. */
export function bytesOfString(bytes: number[], owner: RustString): number[] {
	if (owner.cap > 0) elementsAt(bytes, bufferPlace(owner).address, BigInt(owner.cap));
	return bytes;
}

/** `bytes`, a vector of the buffer of `source`: its elements lie where the source's did. */
export function bytesOfBytes(bytes: number[], source: readonly number[]): number[] {
	const cap = bufferOf(bytes)?.cap ?? bytes.length;
	if (cap > 0) elementsAt(bytes, rowAddress(source, 1n, 1n), BigInt(cap));
	return bytes;
}

/** `made`, a string of the buffer of `bytes`: its text lies where their elements did. */
export function stringOfBytes(made: RustString, bytes: readonly number[]): RustString {
	if (made.cap === 0) return made;
	const storage = {};
	placePart(storage, rowPlace(bytes, 1n, 1n, 0n));
	const buffer = new StringBuffer();
	buffer.storage = storage;
	buffer.cap = made.cap;
	made.buffer = buffer;
	return made;
}

/** `String::into_bytes` and `Vec::from` of a string, where its buffer lies. */
export function placedIntoBytes(value: RustString): number[] {
	return bytesOfString(intoBytes(value), value);
}

/** `String::from_utf8`: the string where the vector's buffer lies, or the vector back in the error. */
export function placedFromUtf8(bytes: number[]): Result<RustString, FromUtf8Error> {
	const made = fromUtf8(bytes);
	return made.ok ? ok(stringOfBytes(made.value, bytes)) : made;
}

/** `String::from_utf8_unchecked`, where the vector's buffer lies. */
export function placedFromUtf8Unchecked(bytes: number[]): RustString {
	return stringOfBytes(fromUtf8Unchecked(bytes), bytes);
}
