import { panic } from "../lang/panic.ts";
import type { Debug } from "../lang/traits.ts";
import type { Result } from "../result/result.ts";
import type { Arguments } from "./arguments.ts";
import { type Formatted, formattedLength } from "./numfmt.ts";

export interface FormatSpec {
	fill: string;
	align: "left" | "right" | "center" | null;
	sign: "+" | "-" | null;
	alternate: boolean;
	zeroPad: boolean;
	width: number | null;
	precision: number | null;
	debugHex: "lower" | "upper" | null;
}

export type FmtResult = Result<undefined, FmtError>;
/** `fmt::Alignment`, by the name of its variant. */
export type Alignment = "Left" | "Right" | "Center";

export const OK_UNIT: FmtResult = Object.freeze({ ok: true, value: undefined });

/** Whether `result`, what a formatting function gave, is an `Err`. */
export function failed(result: unknown): boolean {
	return typeof result === "object" && result !== null && "ok" in result && result.ok === false;
}

/** What `format!` and `to_string` panic with when an implementation fails on its own. */

export const DEFAULT_SPEC: FormatSpec = {
	fill: " ", align: null, sign: null, alternate: false, zeroPad: false,
	width: null, precision: null, debugHex: null,
};

/** What a formatting function gave, as a `fmt::Result`: an `Err` where it failed. */
export function outcome(result: unknown): FmtResult {
	return failed(result) ? { ok: false, error: new FmtError() } : OK_UNIT;
}

/** Runs each write in turn, stopping at the first that fails, as Rust's `?` does. */
export function written(...writes: readonly (() => unknown)[]): FmtResult {
	for (const write of writes) {
		const result = write();
		if (failed(result)) return outcome(result);
	}
	return OK_UNIT;
}

/** Where a formatter writes: `fmt::Write`'s two methods, each giving whether it failed. */
export interface FormatSink {
	writeStr(text: string): FmtResult;
	writeChar(character: string): FmtResult;
}

/** What `format!` writes to: everything it is given, kept. */
export class StringSink implements FormatSink {
	text = "";
	writeStr(text: string): FmtResult { this.text += text; return OK_UNIT; }
	writeChar(character: string): FmtResult { this.text += character; return OK_UNIT; }
}

export class Formatter {
	readonly spec: FormatSpec;
	readonly sink: FormatSink;

	constructor(spec: FormatSpec = DEFAULT_SPEC, sink: FormatSink = new StringSink()) { this.spec = spec; this.sink = sink; }
}

export function writeStrFormatter(self: Formatter, value: string): FmtResult { return self.sink.writeStr(value); }

export function writeChar(self: Formatter, value: string): FmtResult { return self.sink.writeChar(value); }

/** `fmt::write`: each piece that is not empty, and each argument with its own options. */
export function writeFmt(self: Formatter, argumentsValue: Arguments): FmtResult {
	for (let index = 0; index < argumentsValue.pieces.length; index += 1) {
		const piece = argumentsValue.pieces[index] ?? "";
		if (piece !== "") {
			const result = self.sink.writeStr(piece);
			if (failed(result)) return result;
		}
		const argument = argumentsValue.args[index];
		if (argument !== undefined) {
			if (argument.kind !== "render") panic("format argument was not created with arg()");
			const result = argument.render(new Formatter(argument.spec ?? DEFAULT_SPEC, self.sink));
			if (failed(result)) return outcome(result);
		}
	}
	return OK_UNIT;
}

/** Writes `count` fills, each by `write_char`. */
function fills(self: Formatter, count: number, fill: string = self.spec.fill): FmtResult {
	for (let written = 0; written < count; written += 1) {
		const result = self.sink.writeChar(fill);
		if (failed(result)) return result;
	}
	return OK_UNIT;
}

/**
 * Rust's `Formatter::padding`: the fills before a value `missing` short of the width, as the
 * alignment, or `fallback`, asks. Gives how many to write after it, or the error.
 */
function padding(self: Formatter, missing: number, fallback: "left" | "right", fill: string, align: FormatSpec["align"]): number | FmtResult {
	const alignment = align ?? fallback;
	const [before, after] = alignment === "left"
		? [0, missing]
		: alignment === "right"
		? [missing, 0]
		: [Math.floor(missing / 2), Math.floor((missing + 1) / 2)];
	const result = fills(self, before, fill);
	return failed(result) ? result : after;
}

/** The value written between the fills `padding` asks for, the fills after it by `fill`. */
export function padded(self: Formatter, missing: number, fallback: "left" | "right", body: () => FmtResult, fill: string = self.spec.fill, align: FormatSpec["align"] = self.spec.align): FmtResult {
	const after = padding(self, missing, fallback, fill, align);
	if (typeof after !== "number") return after;
	const result = body();
	return failed(result) ? result : fills(self, after, fill);
}

/** `Formatter::pad`: `value`, cut to the precision in characters and padded to the width. */
export function pad(self: Formatter, value: string): FmtResult {
	const { width, precision } = self.spec;
	if (width === null && precision === null) return self.sink.writeStr(value);
	const shown = precision === null ? value : [...value].slice(0, precision).join("");
	const characters = characterCount(shown);
	if (width === null || characters >= width) return self.sink.writeStr(shown);
	return padded(self, width - characters, "left", () => self.sink.writeStr(shown));
}

/** How many characters `text` holds, as `chars().count()` counts them, a lone surrogate as one. */
function characterCount(text: string): number {
	let count = text.length;
	for (let index = 1; index < text.length; index += 1) {
		const unit = text.charCodeAt(index);
		const before = text.charCodeAt(index - 1);
		if (unit >= 0xdc00 && unit <= 0xdfff && before >= 0xd800 && before <= 0xdbff) count -= 1;
	}
	return count;
}

/** `Formatter::pad_integral`: the digits, with the sign and, for `#`, the prefix, padded to the width. */
export function padIntegral(self: Formatter, isNonNegative: boolean, prefix: string, digits: string): FmtResult {
	const sign = isNonNegative ? (self.spec.sign === "+" ? "+" : "") : "-";
	const shownPrefix = self.spec.alternate ? prefix : "";
	const length = sign.length + characterCount(shownPrefix) + characterCount(digits);
	const width = self.spec.width;
	// Unpadded, the sign, the prefix and the digits are each their own write, as Rust's are.
	if (width === null || length >= width) {
		if (sign !== "") {
			const result = self.sink.writeChar(sign);
			if (failed(result)) return result;
		}
		if (shownPrefix !== "") {
			const result = self.sink.writeStr(shownPrefix);
			if (failed(result)) return result;
		}
		return self.sink.writeStr(digits);
	}
	const head = () => written(
		() => (sign === "" ? OK_UNIT : self.sink.writeChar(sign)),
		() => (shownPrefix === "" ? OK_UNIT : self.sink.writeStr(shownPrefix)),
	);
	if (self.spec.zeroPad) {
		const ahead = head();
		if (failed(ahead)) return ahead;
		return padded(self, width - length, "right", () => self.sink.writeStr(digits), "0", "right");
	}
	return padded(self, width - length, "right", () => written(head, () => self.sink.writeStr(digits)));
}

/** Sixty-four zeros, the most of a run `write_formatted_parts` writes at once. */
const ZEROES = "0".repeat(64);

/**
 * `Formatter::write_formatted_parts`: the sign, then each part by its own `write_str`, a run of
 * zeros 64 at a time.
 */
function writeFormatted(self: Formatter, formatted: Formatted): FmtResult {
	if (formatted.sign !== "") {
		const signed = self.sink.writeStr(formatted.sign);
		if (failed(signed)) return signed;
	}
	for (const part of formatted.parts) {
		if (typeof part === "string") {
			const result = self.sink.writeStr(part);
			if (failed(result)) return result;
			continue;
		}
		let zeros = part.zeros;
		while (zeros > ZEROES.length) {
			const result = self.sink.writeStr(ZEROES);
			if (failed(result)) return result;
			zeros -= ZEROES.length;
		}
		if (zeros > 0) {
			const result = self.sink.writeStr(ZEROES.slice(0, zeros));
			if (failed(result)) return result;
		}
	}
	return OK_UNIT;
}

/**
 * `Formatter::pad_formatted_parts`: `formatted` padded to the width. With `0`, the sign goes
 * first, however empty, and the rest is padded with zeros, as though it had none.
 */
export function padFormatted(self: Formatter, formatted: Formatted): FmtResult {
	const width = self.spec.width;
	if (width === null || width === 0) return writeFormatted(self, formatted);
	if (self.spec.zeroPad) {
		const signed = self.sink.writeStr(formatted.sign);
		if (failed(signed)) return signed;
		const unsigned: Formatted = { sign: "", parts: formatted.parts };
		const remaining = Math.max(width - formatted.sign.length, 0);
		const length = formattedLength(unsigned);
		if (remaining <= length) return writeFormatted(self, unsigned);
		return padded(self, remaining - length, "right", () => writeFormatted(self, unsigned), "0", "right");
	}
	const length = formattedLength(formatted);
	if (width <= length) return writeFormatted(self, formatted);
	return padded(self, width - length, "right", () => writeFormatted(self, formatted));
}

export function widthFormatter(self: Formatter): number | null { return self.spec.width; }

export function precision(self: Formatter): number | null { return self.spec.precision; }

export function fillFormatter(self: Formatter): string { return self.spec.fill; }

export function align(self: Formatter): Alignment | null {
	if (self.spec.align === null) return null;
	if (self.spec.align === "left") return "Left";
	if (self.spec.align === "right") return "Right";
	return "Center";
}

export function alternate(self: Formatter): boolean { return self.spec.alternate; }

export function signPlus(self: Formatter): boolean { return self.spec.sign === "+"; }

export function signMinus(self: Formatter): boolean { return self.spec.sign === "-"; }

export function signAwareZeroPad(self: Formatter): boolean { return self.spec.zeroPad; }

export function debugHex(self: Formatter): "lower" | "upper" | null { return self.spec.debugHex; }

/** What a formatter that keeps what it is written was written. */
export function toString(self: Formatter): string {
	if (!(self.sink instanceof StringSink)) throw new Error("rydshift: the text of a formatter that writes elsewhere");
	return self.sink.text;
}

export function specFormatter(self: Formatter): FormatSpec { return self.spec; }

export function pretty(self: Formatter): boolean { return self.spec.alternate; }

/** `fmt::Error`, which a formatting function gives where it fails. */
export function error(): FmtError {
	return new FmtError();
}

export function writeStr(formatter: Formatter, value: string): FmtResult { return writeStrFormatter(formatter, value); }

/** `core::fmt::Error`. */
export class FmtError extends Error {
	constructor() {
		super("an error occurred when formatting an argument");
		this.name = "FmtError";
	}
}

export const Display: { fmt(value: FmtError, formatter: Formatter): FmtResult } = {
	fmt: (_value, formatter) => writeStrFormatter(formatter, "an error occurred when formatting an argument"),
};

export const DebugFmtError: { fmt(value: FmtError, formatter: Formatter): FmtResult } = {
	fmt: (_value, formatter) => writeStrFormatter(formatter, "Error"),
};

/** A Debug record printing fixed text, for std's `<borrowed>` / `<locked>` placeholders. */
export function placeholder(text: string): Debug<undefined> {
	return { fmt: (_value, formatter) => writeStrFormatter(formatter, text) };
}
