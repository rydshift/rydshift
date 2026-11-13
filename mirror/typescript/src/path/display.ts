// What an `OsStr`, and so a `Path`, writes: its `Debug` is Rust's `Utf8Chunks::debug`, text with
// each `char` escaped as text's `Debug` escapes it and each byte that is not UTF-8 as `\xHH`; its
// `display` is `ByteStr`'s, each run of bytes that are not UTF-8 one U+FFFD, cut to the precision
// and padded to the width in `char`s. Each is written by the calls Rust's makes.

import { escapeCharDebug } from "../char/char.ts";
import { DEFAULT_SPEC, type FmtResult, failed, Formatter, OK_UNIT, padded, padIntegral, writeChar, writeStrFormatter } from "../fmt/fmt.ts";
import type { Debug, Display } from "../lang/traits.ts";
import { Utf8Chunks } from "../str/lossy.ts";
import { utf8Length } from "../str/utf8.ts";

const HEX_BYTE = { ...DEFAULT_SPEC, zeroPad: true, width: 2 };
const REPLACEMENT = "\u{FFFD}";

export function debugOsStr(bytes: readonly number[], formatter: Formatter): FmtResult {
	const opened = writeChar(formatter, "\"");
	if (failed(opened)) return opened;
	const chunks = new Utf8Chunks(bytes);
	for (let chunk = chunks.next(); chunk !== null; chunk = chunks.next()) {
		let plain = "";
		for (const character of chunk.valid) {
			const escaped = escapeCharDebug(character, "\"");
			if (escaped === character) {
				plain += character;
				continue;
			}
			const run = writeStrFormatter(formatter, plain);
			if (failed(run)) return run;
			plain = "";
			for (const part of escaped) {
				const written = writeChar(formatter, part);
				if (failed(written)) return written;
			}
		}
		const rest = writeStrFormatter(formatter, plain);
		if (failed(rest)) return rest;
		for (const byte of chunk.invalid) {
			const escape = writeStrFormatter(formatter, "\\x");
			if (failed(escape)) return escape;
			const digits = padIntegral(new Formatter(HEX_BYTE, formatter.sink), true, "", byte.toString(16).toUpperCase());
			if (failed(digits)) return digits;
		}
	}
	return writeChar(formatter, "\"");
}

/** Each chunk of the first `length` bytes: its valid text, then U+FFFD where invalid bytes end it. */
function emit(bytes: readonly number[], length: number, formatter: Formatter): FmtResult {
	const chunks = new Utf8Chunks(bytes.slice(0, length));
	for (let chunk = chunks.next(); chunk !== null; chunk = chunks.next()) {
		const valid = writeStrFormatter(formatter, chunk.valid);
		if (failed(valid)) return valid;
		if (chunk.invalid.length > 0) {
			const replaced = writeStrFormatter(formatter, REPLACEMENT);
			if (failed(replaced)) return replaced;
		}
	}
	return OK_UNIT;
}

/** How many bytes the precision keeps, and how many `char`s they write. */
function truncated(bytes: readonly number[], precision: number | null): [number, number] {
	const chunks = new Utf8Chunks(bytes);
	if (precision === null) {
		let width = 0;
		for (let chunk = chunks.next(); chunk !== null; chunk = chunks.next()) {
			width += [...chunk.valid].length + (chunk.invalid.length > 0 ? 1 : 0);
		}
		return [bytes.length, width];
	}
	if (precision === 0) return [0, 0];
	let remaining = precision;
	let width = 0;
	let offset = 0;
	for (let chunk = chunks.next(); chunk !== null; chunk = chunks.next()) {
		const characters = [...chunk.valid];
		if (characters.length >= remaining) {
			return [offset + utf8Length(characters.slice(0, remaining).join("")), precision];
		}
		offset += utf8Length(chunk.valid);
		width += characters.length;
		remaining -= characters.length;
		if (chunk.invalid.length > 0) {
			offset += chunk.invalid.length;
			width += 1;
			remaining -= 1;
			if (remaining === 0) return [offset, precision];
		}
	}
	return [bytes.length, width];
}

export function displayOsStr(bytes: readonly number[], formatter: Formatter): FmtResult {
	const width = formatter.spec.width ?? 0;
	const precision = formatter.spec.precision;
	if (width === 0 && precision === null) return emit(bytes, bytes.length, formatter);
	const [length, shown] = truncated(bytes, precision);
	return padded(formatter, Math.max(0, width - shown), "left", () => emit(bytes, length, formatter));
}

export const DebugOsStr: Debug<readonly number[]> = { fmt: debugOsStr };

export const DisplayOsStr: Display<readonly number[]> = { fmt: displayOsStr };
