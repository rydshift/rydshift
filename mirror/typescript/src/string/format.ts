import type { Arguments } from "../fmt/arguments.ts";
import { failed, Formatter, OK_UNIT, type FormatSink, type FmtResult, writeFmt } from "../fmt/fmt.ts";
import { STREAM_DID_NOT } from "../fmt/text.ts";
import type { Display as DisplayRecord } from "../lang/traits.ts";
import type { Location } from "../lang/location.ts";
import { FORMATTED, panic } from "../lang/panic.ts";
import type { Ref } from "../lang/ref.ts";
import { stdAt } from "../lang/std-site.ts";
import { STRING_DISPLAY, STRING_FORMAT } from "../lang/std-locations.ts";
import { from, newString, withCapacity } from "./basics.ts";
import { grownCapacity } from "./capacity.ts";
import { RustString } from "./rust-string.ts";
import { textLength } from "../str/utf8.ts";

/** The string a formatting writes into, grown as `push_str` grows it, made once at the end. */
class RustStringSink implements FormatSink {
	text: string;
	len: number;
	cap: number;
	constructor(initial: RustString) {
		this.text = initial.text;
		this.len = initial.len;
		this.cap = initial.cap;
	}
	writeStr(text: string): FmtResult { this.append(text); return OK_UNIT; }
	writeChar(character: string): FmtResult { this.append(character); return OK_UNIT; }
	append(suffix: string): void {
		const suffixLength = textLength(suffix);
		this.cap = grownCapacity(this.len, this.cap, suffixLength);
		this.text += suffix;
		this.len += suffixLength;
	}
	get value(): RustString { return new RustString(this.text, this.len, this.cap); }
}

function estimatedCapacity(argumentsValue: Arguments): number {
	if (argumentsValue.args.length === 0) return textLength(argumentsValue.pieces[0] ?? "");
	let literalLength = 0;
	for (const piece of argumentsValue.pieces) literalLength += textLength(piece);
	return textLength(argumentsValue.pieces[0] ?? "") === 0 && literalLength < 16 ? 0 : literalLength * 2;
}

function driven(initial: RustString, write: (formatter: Formatter) => unknown, failure: string, at: Location): RustString {
	const sink = new RustStringSink(initial);
	if (failed(write(new Formatter(undefined, sink)))) panic(failure, FORMATTED, "report", at);
	return sink.value;
}

export function format(argumentsValue: Arguments): RustString {
	if (argumentsValue.args.length === 0 && argumentsValue.pieces.length <= 1) return from(argumentsValue.pieces[0] ?? "");
	return driven(withCapacity(estimatedCapacity(argumentsValue)), (formatter) => writeFmt(formatter, argumentsValue), `${STREAM_DID_NOT}: Error`, stdAt(STRING_FORMAT));
}

export function shown<T>(value: T, formatterFunction: (value: T, formatter: Formatter) => unknown): RustString {
	return driven(newString(), (formatter) => formatterFunction(value, formatter), `${STREAM_DID_NOT}: Error`, stdAt(STRING_FORMAT));
}

export function display<T>(value: T, formatterFunction: (value: T, formatter: Formatter) => unknown): RustString {
	return driven(newString(), (formatter) => formatterFunction(value, formatter), "a Display implementation returned an error unexpectedly: Error", stdAt(STRING_DISPLAY));
}

export function toString<T>(value: T, displayRecord: DisplayRecord<T>): RustString {
	return displayRecord.specToString?.(value) ?? display(value, displayRecord.fmt);
}

export function unspecialized<T>(displayRecord: DisplayRecord<T>): DisplayRecord<T> {
	return { fmt: displayRecord.fmt };
}

export function writeString(target: Ref<RustString>, argumentsValue: Arguments): FmtResult {
	const sink = new RustStringSink(target.v);
	const result = writeFmt(new Formatter(undefined, sink), argumentsValue);
	target.v = sink.value;
	return result;
}
