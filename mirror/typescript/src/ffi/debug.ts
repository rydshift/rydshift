// What a C string's `Debug` writes: `ByteStr`'s, in quotes, each `char` of UTF-8 as `escape_debug`
// writes it but the ASCII ones, which `escape_ascii` writes, and the nul, `\0`; each byte that is
// not UTF-8 as `\xhh`. It writes with none of the formatter's options.

import { escapeCharDebug } from "../char/char.ts";
import type { FmtResult, Formatter } from "../fmt/fmt.ts";
import { writeStrFormatter } from "../fmt/fmt.ts";
import { Utf8Chunks } from "../str/lossy.ts";

/** `u8::escape_ascii`: a tab, a return, a newline, a backslash and both quotes escaped, a
 * printable byte as it is, and any other as `\xhh` in lowercase. */
export function escapedAscii(byte: number): string {
	switch (byte) {
		case 0x09:
			return "\\t";
		case 0x0d:
			return "\\r";
		case 0x0a:
			return "\\n";
		case 0x5c:
			return "\\\\";
		case 0x27:
			return "\\'";
		case 0x22:
			return "\\\"";
		default:
			return byte >= 0x20 && byte <= 0x7e ? String.fromCharCode(byte) : `\\x${byte.toString(16).padStart(2, "0")}`;
	}
}

/** `Debug for ByteStr` of `bytes`, the bytes of a C string before its nul. */
export function debugCStr(bytes: readonly number[], formatter: Formatter): FmtResult {
	let written = "\"";
	const chunks = new Utf8Chunks(bytes);
	for (let chunk = chunks.next(); chunk !== null; chunk = chunks.next()) {
		for (const character of chunk.valid) {
			const point = character.codePointAt(0) ?? 0;
			written += point === 0 ? "\\0" : point <= 0x7f ? escapedAscii(point) : escapeCharDebug(character, "\"");
		}
		for (const byte of chunk.invalid) written += escapedAscii(byte);
	}
	return writeStrFormatter(formatter, `${written}"`);
}
