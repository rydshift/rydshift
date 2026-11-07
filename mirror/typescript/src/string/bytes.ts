import type { Result } from "../result/index.ts";
import { err, ok } from "../result/result.ts";
import { FromUtf8Error, fromUtf8 as primitiveFromUtf8 } from "../str/utf8-error.ts";
import { textLength, utf8Bytes } from "../str/utf8.ts";
import { bufferOf, made } from "../vec/capacity.ts";
import { from, pushStr, withCapacity } from "./basics.ts";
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

function validText(bytes: readonly number[]): string {
	const decoded = primitiveFromUtf8(Array.from(bytes));
	if (!decoded.ok) throw new Error("rydshift: UTF-8 validation disagreed while decoding a valid chunk");
	return decoded.value;
}

export function fromUtf8Lossy(bytes: readonly number[]): RustString {
	const decoded = primitiveFromUtf8(Array.from(bytes));
	if (decoded.ok) return from(decoded.value);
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
