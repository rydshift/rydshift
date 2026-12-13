// `fmt::Write` of a writer the runtime does not model: the record of its impl, whose `write_char`
// and `write_fmt`, where the impl writes none of its own, are Rust's defaults made of its
// `write_str`, and the records of `String`'s and `Formatter`'s impls.
import { LITERAL, panic } from "../lang/panic.ts";
import type { Ref } from "../lang/ref.ts";
import { placedFmtWrites } from "../io/places.ts";
import { pushStr } from "../string/basics.ts";
import { RustString } from "../string/rust-string.ts";
import { type Arguments, asStr } from "./arguments.ts";
import { DEFAULT_SPEC, type FmtResult, Formatter, OK_UNIT, outcome, writeChar, writeFmt, writeStrFormatter } from "./fmt.ts";

/** The record of an impl of `fmt::Write`, each method taking the writer as its `&mut self` is held. */
export interface WriteRecord<W> {
	writeStr(writer: W, text: string): FmtResult;
	writeChar(writer: W, character: string): FmtResult;
	writeFmt(writer: W, argumentsValue: Arguments): FmtResult;
}

/** `write_char`'s default: the character's UTF-8 by `write_str`. */
export function defaultWriteChar<W>(record: WriteRecord<W>, writer: W, character: string): FmtResult {
	return outcome(record.writeStr(writer, character));
}

/**
 * `write_fmt`'s default: a template that is text alone by `write_str`, and anything else by
 * `fmt::write` to the writer, which hands it each piece by its `write_str` and `write_char`.
 */
export function defaultWriteFmt<W>(record: WriteRecord<W>, writer: W, argumentsValue: Arguments): FmtResult {
	const text = asStr(argumentsValue);
	if (text !== null) return outcome(record.writeStr(writer, text));
	return writeFmt(
		new Formatter(DEFAULT_SPEC, {
			writeStr: (piece) => outcome(record.writeStr(writer, piece)),
			writeChar: (character) => outcome(record.writeChar(writer, character)),
		}),
		argumentsValue,
	);
}

/** What a `&mut String` is: a place of the text, or the string object itself; generic code types it as either the value or its place. */
type StringWriter = string | Ref<string> | RustString | Ref<RustString>;

function appendString(writer: StringWriter, text: string): undefined {
	// A `&mut String` of text is always its place: text itself cannot be written to.
	if (typeof writer === "string") return panic("rydshift: a string written to through no place", LITERAL);
	if (writer instanceof RustString) {
		const updated = pushStr(writer, text);
		writer.text = updated.text;
		writer.len = updated.len;
		writer.cap = updated.cap;
		return undefined;
	}
	if (typeof writer.v === "string") writer.v += text;
	else writer.v = pushStr(writer.v, text);
	return undefined;
}

/** `impl fmt::Write for String`: the text pushed, which never fails. */
export const WriteString: WriteRecord<StringWriter> = {
	writeStr: (writer, text) => {
		appendString(writer, text);
		return OK_UNIT;
	},
	writeChar: (writer, character) => {
		appendString(writer, character);
		return OK_UNIT;
	},
	writeFmt: (writer, argumentsValue) => defaultWriteFmt(WriteString, writer, argumentsValue),
};

/** `impl fmt::Write for Formatter`: what it writes, as its own methods write it. */
export const WriteFormatter: WriteRecord<Formatter | Ref<Formatter>> = placedFmtWrites<Formatter>({
	writeStr: writeStrFormatter,
	writeChar,
	writeFmt,
});
