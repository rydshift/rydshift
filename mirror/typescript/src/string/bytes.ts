import type { Cow } from "../borrow/cow.ts";
import type { Result } from "../result/index.ts";
import { err, ok } from "../result/result.ts";
import { FromUtf8Error, fromUtf8 as primitiveFromUtf8 } from "../str/utf8-error.ts";
import { textLength, utf8Bytes } from "../str/utf8.ts";
import { bufferOf, made } from "../vec/capacity.ts";
import { pushStr, withCapacity } from "./basics.ts";
import { RustString } from "./rust-string.ts";

export const BYTE_LAYOUT = { size: 1, align: 1, copy: true, freeze: true, name: "u8" };

export function intoBytes(value: RustString): number[] {
	return made(Array.from(utf8Bytes(value.text)), BYTE_LAYOUT, value.cap);
}

export function intoBoxedStr(value: RustString): string { return value.text; }

export function fromUtf8(bytes: number[]): Result<RustString, FromUtf8Error> {
	const decoded = primitiveFromUtf8(bytes);
	if (!decoded.ok) return err(decoded.error);
	const buffer = bufferOf(bytes);
	if (buffer === undefined) throw new Error("rydshift: String::from_utf8 was given a vector without its buffer");
	return ok(new RustString(decoded.value, textLength(decoded.value), buffer.cap));
}

/** `String::from_utf8_unchecked`, whose caller guarantees valid UTF-8. */
export function fromUtf8Unchecked(bytes: number[]): RustString {
	const decoded = primitiveFromUtf8(bytes);
	if (!decoded.ok) throw new Error("rydshift: invalid UTF-8 reached String::from_utf8_unchecked");
	const buffer = bufferOf(bytes);
	if (buffer === undefined) throw new Error("rydshift: String::from_utf8_unchecked was given a vector without its buffer");
	return new RustString(decoded.value, textLength(decoded.value), buffer.cap);
}

function validText(bytes: readonly number[]): string {
	const decoded = primitiveFromUtf8(Array.from(bytes));
	if (!decoded.ok) throw new Error("rydshift: UTF-8 validation disagreed while decoding a valid chunk");
	return decoded.value;
}

/**
 * `String::from_utf8_lossy`: text that is all valid is borrowed; any other is owned, pushed piece
 * by piece into a string made with room for the bytes.
 */
export function fromUtf8Lossy(bytes: readonly number[]): Cow<string, RustString> {
	const decoded = primitiveFromUtf8(Array.from(bytes));
	if (decoded.ok) return { tag: "Borrowed", 0: decoded.value };
	return { tag: "Owned", 0: lossyOwned(bytes) };
}

function lossyOwned(bytes: readonly number[]): RustString {
	let result = withCapacity(bytes.length);
	let position = 0;
	while (position < bytes.length) {
		const rest = bytes.slice(position);
		const checked = primitiveFromUtf8(Array.from(rest));
		if (checked.ok) return pushStr(result, checked.value);
		const validLength = checked.error.error.validUpTo;
		if (validLength > 0) result = pushStr(result, validText(rest.slice(0, validLength)));
		const invalidLength = checked.error.error.errorLen ?? rest.length - validLength;
		if (invalidLength > 0) result = pushStr(result, "\ufffd");
		position += validLength + invalidLength;
	}
	return result;
}
