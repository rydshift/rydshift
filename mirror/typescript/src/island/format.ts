import { FmtError, type FmtResult, type FormatSpec, Formatter, StringSink, writeStrFormatter } from "../fmt/fmt.ts";
import { char } from "./codec.ts";
import { readSpec } from "./host-errors.ts";
import { type Encoder, type Reader, type Wire, type Writer, writeU16, writeU8 } from "./wire.ts";
import { text } from "./text-wire.ts";

/** The number an alignment crosses as, after 0 for none. */
function alignment(align: FormatSpec["align"]): number {
	switch (align) {
		case null: return 0;
		case "left": return 1;
		case "right": return 2;
		case "center": return 3;
	}
}

function sign(sign: FormatSpec["sign"]): number {
	switch (sign) {
		case null: return 0;
		case "+": return 1;
		case "-": return 2;
	}
}

function debugHex(hex: FormatSpec["debugHex"]): number {
	switch (hex) {
		case null: return 0;
		case "lower": return 1;
		case "upper": return 2;
	}
}

/** A width or a precision, which Rust holds in 16 bits. */
function count(writer: Writer, value: number | null): undefined {
	if (value === null) {
		writeU8(writer, 0);
		return;
	}
	if (!Number.isInteger(value) || value < 0 || value > 0xFFFF) {
		throw new Error(`a width or a precision of ${value} is more than a formatter can be told`);
	}
	writeU8(writer, 1);
	writeU16(writer, value);
}

/**
 * A formatter lent to an island: how it formats. The island formats with a formatter of the
 * same options, and what it writes comes back as text.
 */
export const formatter: Encoder<Formatter> = {
	encode(writer, value) {
		const spec = value.spec;
		char.encode(writer, spec.fill);
		writeU8(writer, alignment(spec.align));
		writeU8(writer, sign(spec.sign));
		writeU8(writer, spec.alternate ? 1 : 0);
		writeU8(writer, spec.zeroPad ? 1 : 0);
		count(writer, spec.width);
		count(writer, spec.precision);
		writeU8(writer, debugHex(spec.debugHex));
	},
};

/**
 * A formatter the island lends the program for a call it forwards: one of the island's options,
 * which writes into text that goes back after the answer, for the island to write where its own
 * formatter writes.
 */
export const lentFormatter = {
	decode(reader: Reader): Formatter {
		return new Formatter(readSpec(reader), new StringSink());
	},
	encode(writer: Writer, value: Formatter): undefined {
		if (!(value.sink instanceof StringSink)) {
			throw new Error("a formatter the island lent writes into text of its own");
		}
		text.encode(writer, value.sink.text);
	},
};

/**
 * Writes what an island formatted where `formatter` writes, which indents each line as deep as
 * a value nested in pretty output is, as Rust's `PadAdapter` does.
 */
export function formatted(formatter: Formatter, text: string): FmtResult {
	return writeStrFormatter(formatter, text);
}

/** `core::fmt::Error`, which carries nothing. */
export const fmtError: Wire<FmtError> = {
	encode() { return; },
	decode: () => new FmtError(),
};
