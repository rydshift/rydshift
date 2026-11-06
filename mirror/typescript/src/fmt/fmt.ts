import { panic } from "../lang/panic.ts";
import type { Debug } from "../lang/traits.ts";
import type { Result } from "../result/index.ts";
import { consume } from "../iter/consume.ts";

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

const DEFAULT_SPEC: FormatSpec = {
	fill: " ", align: null, sign: null, alternate: false, zeroPad: false,
	width: null, precision: null, debugHex: null,
};

export type Argument = RenderArgument | CountArgument;

export interface RenderArgument {
	readonly kind: "render";
	readonly render: (formatter: Formatter) => unknown;
	readonly spec: FormatSpec | null;
}

export interface CountArgument {
	readonly kind: "count";
	readonly count: number;
}

export interface PlaceholderSpec extends Omit<FormatSpec, "width" | "precision"> {
	readonly arg: number;
	readonly width: number | { readonly arg: number } | null;
	readonly precision: number | { readonly arg: number } | null;
}

export type Arguments = { readonly pieces: readonly string[]; readonly args: readonly Argument[] };

/** A `&dyn Debug`: its vtable carries the `Debug` record under the trait's name. */
interface DynamicDebug {
	readonly data: unknown;
	readonly vtable: { readonly Debug: { readonly fmt: (value: unknown, formatter: Formatter) => unknown } };
}

function isDynamicDebug(value: unknown): value is DynamicDebug {
	if (typeof value !== "object" || value === null || !("data" in value) || !("vtable" in value)) return false;
	const vtable = value.vtable;
	if (typeof vtable !== "object" || vtable === null || !("Debug" in vtable)) return false;
	const record = vtable.Debug;
	return typeof record === "object" && record !== null && "fmt" in record && typeof record.fmt === "function";
}

function resolvedCount(value: number | { readonly arg: number } | null, args: readonly Argument[]): number | null {
	if (value === null || typeof value === "number") return value;
	const argument = args[value.arg];
	if (argument === undefined) return panic("format argument index out of range");
	return argument.kind === "count"
		? argument.count
		: panic("format count argument was not created with count()");
}

/** What a formatting function gave, as a `fmt::Result`: an `Err` where it failed. */
function outcome(result: unknown): FmtResult {
	return failed(result) ? { ok: false, error: new FmtError() } : OK_UNIT;
}

/** Runs each write in turn, stopping at the first that fails, as Rust's `?` does. */
function written(...writes: readonly (() => unknown)[]): FmtResult {
	for (const write of writes) {
		const result = write();
		if (failed(result)) return outcome(result);
	}
	return OK_UNIT;
}

/** Writes `value` by its `Debug` record, or the record its trait object's vtable holds. */
function debugged<T>(formatter: Formatter, value: T, record?: Debug<T>): FmtResult {
	if (record !== undefined) return outcome(record.fmt(value, formatter));
	if (isDynamicDebug(value)) return outcome(value.vtable.Debug.fmt(value.data, formatter));
	return panic("debug builder value is missing its Debug record");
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

/**
 * What `{:#?}` writes a field through, as Rust's `PadAdapter`: every line it is written indented
 * by four spaces.
 */
class PadAdapter implements FormatSink {
	onNewline = true;
	constructor(readonly inner: FormatSink) {}
	writeStr(text: string): FmtResult {
		let start = 0;
		while (start < text.length) {
			const newline = text.indexOf("\n", start);
			const end = newline === -1 ? text.length : newline + 1;
			if (this.onNewline) {
				const indented = this.inner.writeStr("    ");
				if (failed(indented)) return indented;
			}
			this.onNewline = text[end - 1] === "\n";
			const line = this.inner.writeStr(text.slice(start, end));
			if (failed(line)) return line;
			start = end;
		}
		return OK_UNIT;
	}
	writeChar(character: string): FmtResult { return this.writeStr(character); }
}

export class Formatter {
	readonly spec: FormatSpec;
	readonly sink: FormatSink;

	constructor(spec: FormatSpec = DEFAULT_SPEC, sink: FormatSink = new StringSink()) { this.spec = spec; this.sink = sink; }
}

/** A formatter with `formatter`'s options that writes to `sink`. */
function wrapped(formatter: Formatter, sink: FormatSink): Formatter { return new Formatter(formatter.spec, sink); }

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
function padded(self: Formatter, missing: number, fallback: "left" | "right", body: () => FmtResult, fill: string = self.spec.fill, align: FormatSpec["align"] = self.spec.align): FmtResult {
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
	const characters = [...shown].length;
	if (width === null || characters >= width) return self.sink.writeStr(shown);
	return padded(self, width - characters, "left", () => self.sink.writeStr(shown));
}

/** `Formatter::pad_integral`: the digits, with the sign and, for `#`, the prefix, padded to the width. */
export function padIntegral(self: Formatter, isNonNegative: boolean, prefix: string, digits: string): FmtResult {
	const sign = isNonNegative ? (self.spec.sign === "+" ? "+" : "") : "-";
	const shownPrefix = self.spec.alternate ? prefix : "";
	const length = sign.length + [...shownPrefix].length + [...digits].length;
	const head = () => written(
		() => (sign === "" ? OK_UNIT : self.sink.writeChar(sign)),
		() => (shownPrefix === "" ? OK_UNIT : self.sink.writeStr(shownPrefix)),
	);
	const width = self.spec.width;
	if (width === null || length >= width) return written(head, () => self.sink.writeStr(digits));
	if (self.spec.zeroPad) {
		const ahead = head();
		if (failed(ahead)) return ahead;
		return padded(self, width - length, "right", () => self.sink.writeStr(digits), "0", "right");
	}
	return padded(self, width - length, "right", () => written(head, () => self.sink.writeStr(digits)));
}

// Numeric records call this after producing Rust-compatible decimal digits.
export function padNumeric(self: Formatter, value: string): FmtResult {
	const hasSign = value.startsWith("-") || value.startsWith("+");
	// A NaN has no sign to show, whatever the formatter asks for.
	const sign = hasSign ? value[0] ?? "" : self.spec.sign === "+" && value !== "NaN" ? "+" : "";
	return padFormattedParts(self, sign, "", hasSign ? value.slice(1) : value);
}

/** `Formatter::pad_formatted_parts`: the sign, then the body, padded to the width, with zeros after the sign where the formatter pads with them. */
export function padFormattedParts(self: Formatter, sign: string, prefix: string, body: string): FmtResult {
	const rendered = sign + prefix + body;
	const length = [...rendered].length;
	const width = self.spec.width;
	if (width === null || length >= width) return self.sink.writeStr(rendered);
	if (self.spec.zeroPad) return self.sink.writeStr(sign + prefix + "0".repeat(width - length) + body);
	return padded(self, width - length, "right", () => self.sink.writeStr(rendered));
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

export function debugStruct(self: Formatter, name: string): DebugStruct { return new DebugStruct(self, name); }

export function debugTuple(self: Formatter, name: string): DebugTuple { return new DebugTuple(self, name); }

export function debugList(self: Formatter): DebugList { return new DebugList(self, "[", "]"); }

export function debugSet(self: Formatter): DebugList { return new DebugList(self, "{", "}"); }

export function debugMap(self: Formatter): DebugMap { return new DebugMap(self); }

export function debugStructField1Finish(self: Formatter, name: string, name1: string, value1: unknown): FmtResult { return debugStructFieldsFinish(self, name, [name1], [value1]); }

export function debugStructField2Finish(self: Formatter, name: string, name1: string, value1: unknown, name2: string, value2: unknown): FmtResult { return debugStructFieldsFinish(self, name, [name1, name2], [value1, value2]); }

export function debugStructField3Finish(self: Formatter, name: string, name1: string, value1: unknown, name2: string, value2: unknown, name3: string, value3: unknown): FmtResult { return debugStructFieldsFinish(self, name, [name1, name2, name3], [value1, value2, value3]); }

export function debugStructField4Finish(self: Formatter, name: string, name1: string, value1: unknown, name2: string, value2: unknown, name3: string, value3: unknown, name4: string, value4: unknown): FmtResult { return debugStructFieldsFinish(self, name, [name1, name2, name3, name4], [value1, value2, value3, value4]); }

export function debugStructField5Finish(self: Formatter, name: string, name1: string, value1: unknown, name2: string, value2: unknown, name3: string, value3: unknown, name4: string, value4: unknown, name5: string, value5: unknown): FmtResult { return debugStructFieldsFinish(self, name, [name1, name2, name3, name4, name5], [value1, value2, value3, value4, value5]); }

export function debugStructFieldsFinishFormatter(self: Formatter, name: string, names: readonly string[], values: readonly unknown[]): FmtResult { return debugStructFieldsFinish(self, name, names, values); }

export function debugTupleField1Finish(self: Formatter, name: string, value1: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1]); }

export function debugTupleField2Finish(self: Formatter, name: string, value1: unknown, value2: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1, value2]); }

export function debugTupleField3Finish(self: Formatter, name: string, value1: unknown, value2: unknown, value3: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1, value2, value3]); }

export function debugTupleField4Finish(self: Formatter, name: string, value1: unknown, value2: unknown, value3: unknown, value4: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1, value2, value3, value4]); }

export function debugTupleField5Finish(self: Formatter, name: string, value1: unknown, value2: unknown, value3: unknown, value4: unknown, value5: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1, value2, value3, value4, value5]); }

export function debugTupleFieldsFinishFormatter(self: Formatter, name: string, values: readonly unknown[]): FmtResult { return debugTupleFieldsFinish(self, name, values); }

/** What a formatter that keeps what it is written was written. */
export function toString(self: Formatter): string {
	if (!(self.sink instanceof StringSink)) throw new Error("rydshift: the text of a formatter that writes elsewhere");
	return self.sink.text;
}

export function specFormatter(self: Formatter): FormatSpec { return self.spec; }

export function pretty(self: Formatter): boolean { return self.spec.alternate; }

/** `fmt::DebugStruct`: the name written at once, then each field as it comes. */
export class DebugStruct {
	result: FmtResult;
	hasFields = false;
	constructor(readonly formatter: Formatter, name: string) { this.result = writeStrFormatter(formatter, name); }
}

export function fieldDebugStruct<T>(self: DebugStruct, name: string, value: T, record?: Debug<T>): DebugStruct {
	if (!failed(self.result)) {
		const formatter = self.formatter;
		if (pretty(formatter)) {
			const writer = wrapped(formatter, new PadAdapter(formatter.sink));
			self.result = written(
				() => (self.hasFields ? OK_UNIT : writeStrFormatter(formatter, " {\n")),
				() => writeStrFormatter(writer, name),
				() => writeStrFormatter(writer, ": "),
				() => debugged(writer, value, record),
				() => writeStrFormatter(writer, ",\n"),
			);
		} else {
			self.result = written(
				() => writeStrFormatter(formatter, self.hasFields ? ", " : " { "),
				() => writeStrFormatter(formatter, name),
				() => writeStrFormatter(formatter, ": "),
				() => debugged(formatter, value, record),
			);
		}
	}
	self.hasFields = true;
	return self;
}

export function finishDebugStruct(self: DebugStruct): FmtResult {
	if (self.hasFields && !failed(self.result)) {
		self.result = writeStrFormatter(self.formatter, pretty(self.formatter) ? "}" : " }");
	}
	return self.result;
}

/** `DebugStruct::finish_non_exhaustive`: `..` where the fields end. */
export function finishNonExhaustiveDebugStruct(self: DebugStruct): FmtResult {
	if (failed(self.result)) return self.result;
	const formatter = self.formatter;
	if (!self.hasFields) self.result = writeStrFormatter(formatter, " { .. }");
	else if (pretty(formatter)) {
		const writer = wrapped(formatter, new PadAdapter(formatter.sink));
		self.result = written(() => writeStrFormatter(writer, "..\n"), () => writeStrFormatter(formatter, "}"));
	} else self.result = writeStrFormatter(formatter, ", .. }");
	return self.result;
}

/** `fmt::DebugTuple`: the name written at once, then each field as it comes. */
export class DebugTuple {
	result: FmtResult;
	fields = 0;
	readonly emptyName: boolean;
	constructor(readonly formatter: Formatter, name: string) {
		this.result = writeStrFormatter(formatter, name);
		this.emptyName = name.length === 0;
	}
}

export function fieldDebugTuple<T>(self: DebugTuple, value: T, record?: Debug<T>): DebugTuple {
	if (!failed(self.result)) {
		const formatter = self.formatter;
		if (pretty(formatter)) {
			const writer = wrapped(formatter, new PadAdapter(formatter.sink));
			self.result = written(
				() => (self.fields === 0 ? writeStrFormatter(formatter, "(\n") : OK_UNIT),
				() => debugged(writer, value, record),
				() => writeStrFormatter(writer, ",\n"),
			);
		} else {
			self.result = written(
				() => writeStrFormatter(formatter, self.fields === 0 ? "(" : ", "),
				() => debugged(formatter, value, record),
			);
		}
	}
	self.fields += 1;
	return self;
}

export function finishDebugTuple(self: DebugTuple): FmtResult {
	if (self.fields > 0 && !failed(self.result)) {
		const formatter = self.formatter;
		self.result = written(
			() => (self.fields === 1 && self.emptyName && !pretty(formatter) ? writeStrFormatter(formatter, ",") : OK_UNIT),
			() => writeStrFormatter(formatter, ")"),
		);
	}
	return self.result;
}

/** `DebugTuple::finish_non_exhaustive`: `..` where the fields end. */
export function finishNonExhaustiveDebugTuple(self: DebugTuple): FmtResult {
	if (failed(self.result)) return self.result;
	const formatter = self.formatter;
	if (self.fields === 0) self.result = writeStrFormatter(formatter, "(..)");
	else if (pretty(formatter)) {
		const writer = wrapped(formatter, new PadAdapter(formatter.sink));
		self.result = written(() => writeStrFormatter(writer, "..\n"), () => writeStrFormatter(formatter, ")"));
	} else self.result = writeStrFormatter(formatter, ", ..)");
	return self.result;
}

/** `fmt::DebugList` and `fmt::DebugSet`: entries between brackets, as Rust's `DebugInner` writes them. */
export class DebugList {
	result: FmtResult;
	hasFields = false;
	constructor(readonly formatter: Formatter, open: string, readonly close: string) { this.result = writeStrFormatter(formatter, open); }
}

export function entryDebugList<T>(self: DebugList, value: T, record?: Debug<T>): DebugList {
	if (!failed(self.result)) {
		const formatter = self.formatter;
		if (pretty(formatter)) {
			const writer = wrapped(formatter, new PadAdapter(formatter.sink));
			self.result = written(
				() => (self.hasFields ? OK_UNIT : writeStrFormatter(formatter, "\n")),
				() => debugged(writer, value, record),
				() => writeStrFormatter(writer, ",\n"),
			);
		} else {
			self.result = written(
				() => (self.hasFields ? writeStrFormatter(formatter, ", ") : OK_UNIT),
				() => debugged(formatter, value, record),
			);
		}
	}
	self.hasFields = true;
	return self;
}

export function entriesDebugList<T>(self: DebugList, values: Iterable<T>, record?: Debug<T>): DebugList {
	consume(values, (value) => entryDebugList(self, value, record));
	return self;
}

export function finishDebugList(self: DebugList): FmtResult {
	if (!failed(self.result)) self.result = writeStrFormatter(self.formatter, self.close);
	return self.result;
}

/**
 * `finish_non_exhaustive`: `..` where the entries end. A list's, unlike a set's, gives what it
 * wrote without keeping it, as Rust's `DebugList` does.
 */
export function finishNonExhaustiveDebugList(self: DebugList): FmtResult {
	if (failed(self.result)) return self.result;
	const formatter = self.formatter;
	let ended: FmtResult;
	if (!self.hasFields) ended = writeStrFormatter(formatter, `..${self.close}`);
	else if (pretty(formatter)) {
		const writer = wrapped(formatter, new PadAdapter(formatter.sink));
		ended = written(() => writeStrFormatter(writer, "..\n"), () => writeStrFormatter(formatter, self.close));
	} else ended = writeStrFormatter(formatter, `, ..${self.close}`);
	if (self.close !== "]") self.result = ended;
	return ended;
}

/**
 * `fmt::DebugMap`: keys and values between braces, as Rust's writes them. Under `{:#?}` a key
 * and its value are written through one `PadAdapter`, so the value goes on the key's line.
 */
export class DebugMap {
	result: FmtResult;
	hasFields = false;
	hasKey = false;
	adapter: PadAdapter;
	constructor(readonly formatter: Formatter) {
		this.adapter = new PadAdapter(formatter.sink);
		this.result = writeStrFormatter(formatter, "{");
	}
}

export function entryDebugMap<K, V>(self: DebugMap, key: K, value: V, keyRecord?: Debug<K>, valueRecord?: Debug<V>): DebugMap { valueDebugMap(keyDebugMap(self, key, keyRecord), value, valueRecord); return self; }

export function keyDebugMap<K>(self: DebugMap, key: K, record?: Debug<K>): DebugMap {
	if (failed(self.result)) return self;
	if (self.hasKey) panic("attempted to begin a new map entry without completing the previous one");
	const formatter = self.formatter;
	if (pretty(formatter)) {
		self.adapter = new PadAdapter(formatter.sink);
		const writer = wrapped(formatter, self.adapter);
		self.result = written(
			() => (self.hasFields ? OK_UNIT : writeStrFormatter(formatter, "\n")),
			() => debugged(writer, key, record),
			() => writeStrFormatter(writer, ": "),
		);
	} else {
		self.result = written(
			() => (self.hasFields ? writeStrFormatter(formatter, ", ") : OK_UNIT),
			() => debugged(formatter, key, record),
			() => writeStrFormatter(formatter, ": "),
		);
	}
	if (!failed(self.result)) self.hasKey = true;
	return self;
}

export function valueDebugMap<V>(self: DebugMap, value: V, record?: Debug<V>): DebugMap {
	if (!failed(self.result)) {
		if (!self.hasKey) panic("attempted to format a map value before its key");
		const formatter = self.formatter;
		if (pretty(formatter)) {
			const writer = wrapped(formatter, self.adapter);
			self.result = written(() => debugged(writer, value, record), () => writeStrFormatter(writer, ",\n"));
		} else self.result = debugged(formatter, value, record);
		if (!failed(self.result)) self.hasKey = false;
	}
	self.hasFields = true;
	return self;
}

export function entriesDebugMap<K, V>(self: DebugMap, values: Iterable<readonly [K, V]>, keyRecord: Debug<K>, valueRecord: Debug<V>): DebugMap {
	consume(values, (entry) => entryDebugMap(self, entry[0], entry[1], keyRecord, valueRecord));
	return self;
}

export function finishDebugMap(self: DebugMap): FmtResult {
	if (failed(self.result)) return self.result;
	if (self.hasKey) panic("attempted to finish a map with a partial entry");
	self.result = writeStrFormatter(self.formatter, "}");
	return self.result;
}

/** `finish_non_exhaustive`: `..` where the entries end. */
export function finishNonExhaustiveDebugMap(self: DebugMap): FmtResult {
	if (failed(self.result)) return self.result;
	if (self.hasKey) panic("attempted to finish a map with a partial entry");
	const formatter = self.formatter;
	if (!self.hasFields) self.result = writeStrFormatter(formatter, "..}");
	else if (pretty(formatter)) {
		const writer = wrapped(formatter, new PadAdapter(formatter.sink));
		self.result = written(() => writeStrFormatter(writer, "..\n"), () => writeStrFormatter(formatter, "}"));
	} else self.result = writeStrFormatter(formatter, ", ..}");
	return self.result;
}

export function arg<T>(value: T, formatterFunction: (value: T, formatter: Formatter) => unknown, spec: FormatSpec | null = null): Argument {
	return { kind: "render", render: (formatter) => formatterFunction(value, formatter), spec };
}

export function count(value: number): Argument {
	return { kind: "count", count: value };
}

function isDefaultPlaceholder(placeholder: PlaceholderSpec, index: number): boolean {
	return placeholder.arg === index && placeholder.fill === " " && placeholder.align === null &&
		placeholder.sign === null && !placeholder.alternate && !placeholder.zeroPad &&
		placeholder.width === null && placeholder.precision === null && placeholder.debugHex === null;
}

function composeArguments(args: readonly Argument[], placeholders: readonly PlaceholderSpec[]): Argument[] {
	const composed: Argument[] = [];
	for (const placeholder of placeholders) {
		const source = args[placeholder.arg];
		if (source === undefined) panic("format argument index out of range");
		if (source.kind !== "render") panic("format placeholder refers to a count argument");
		const spec: FormatSpec = {
			fill: placeholder.fill, align: placeholder.align, sign: placeholder.sign,
			alternate: placeholder.alternate, zeroPad: placeholder.zeroPad,
			width: resolvedCount(placeholder.width, args), precision: resolvedCount(placeholder.precision, args),
			debugHex: placeholder.debugHex,
		};
		composed.push({ kind: "render", render: source.render, spec });
	}
	return composed;
}

export function compose(pieces: readonly string[], args: readonly Argument[], placeholders: readonly PlaceholderSpec[]): Arguments {
	if (placeholders.length === 0) return { pieces, args: [] };
	if (args.length === placeholders.length) {
		let useArgumentsDirectly = true;
		for (let index = 0; index < placeholders.length; index += 1) {
			const placeholder = placeholders[index];
			if (placeholder === undefined) { useArgumentsDirectly = false; break; }
			const source = args[placeholder.arg];
			if (source === undefined) panic("format argument index out of range");
			if (source.kind !== "render") panic("format placeholder refers to a count argument");
			if (!isDefaultPlaceholder(placeholder, index) || source.spec !== null) {
				useArgumentsDirectly = false;
				break;
			}
		}
		if (useArgumentsDirectly) return { pieces, args };
	}
	return { pieces, args: composeArguments(args, placeholders) };
}

/** `fmt::Error`, which a formatting function gives where it fails. */
export function error(): FmtError {
	return new FmtError();
}
export function asStr(argumentsValue: Arguments): string | null { return argumentsValue.args.length === 0 && argumentsValue.pieces.length === 1 ? argumentsValue.pieces[0] ?? "" : null; }

export function debugStructFieldsFinish(formatter: Formatter, name: string, names: readonly string[], values: readonly unknown[], records: readonly Debug<unknown>[] = []): FmtResult {
	if (names.length !== values.length) panic(`assertion \`left == right\` failed\n  left: ${names.length}\n right: ${values.length}`);
	const builder = debugStruct(formatter, name);
	for (let index = 0; index < names.length; index += 1) {
		const fieldName = names[index];
		if (fieldName !== undefined) fieldDebugStruct(builder, fieldName, values[index], records[index]);
	}
	return finishDebugStruct(builder);
}

export function debugTupleFieldsFinish(formatter: Formatter, name: string, values: readonly unknown[], records: readonly Debug<unknown>[] = []): FmtResult {
	const builder = debugTuple(formatter, name);
	for (let index = 0; index < values.length; index += 1) fieldDebugTuple(builder, values[index], records[index]);
	return finishDebugTuple(builder);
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
