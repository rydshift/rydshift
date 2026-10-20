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

function repeated(fill: string, count: number): string { return count <= 0 ? "" : fill.repeat(count); }

function resolvedCount(value: number | { readonly arg: number } | null, args: readonly Argument[]): number | null {
	if (value === null || typeof value === "number") return value;
	const argument = args[value.arg];
	if (argument === undefined) return panic("format argument index out of range");
	return argument.kind === "count"
		? argument.count
		: panic("format count argument was not created with count()");
}

function renderDebugValue<T>(formatter: Formatter, value: T, record?: Debug<T>): string {
	const child = new Formatter(specFormatter(formatter), indentLevel(formatter) + 1);
	if (record !== undefined) record.fmt(value, child);
	else if (isDynamicDebug(value)) value.vtable.Debug.fmt(value.data, child);
	else panic("debug builder value is missing its Debug record");
	return toString(child);
}

export class Formatter {
	readonly spec: FormatSpec;
	output = "";
	readonly indent: number;

	constructor(spec: FormatSpec = DEFAULT_SPEC, indent = 0) { this.spec = spec; this.indent = indent; }
}

export function writeStrFormatter(self: Formatter, value: string): FmtResult { self.output += value; return OK_UNIT; }

export function writeChar(self: Formatter, value: string): FmtResult { self.output += value; return OK_UNIT; }

export function writeFmt(self: Formatter, argumentsValue: Arguments): FmtResult {
	for (let index = 0; index < argumentsValue.pieces.length; index += 1) {
		writeStrFormatter(self, argumentsValue.pieces[index] ?? "");
		const argument = argumentsValue.args[index];
		if (argument !== undefined) {
			if (argument.kind !== "render") panic("format argument was not created with arg()");
			const child = new Formatter(argument.spec ?? DEFAULT_SPEC, self.indent);
			argument.render(child);
			writeStrFormatter(self, toString(child));
		}
	}
	return OK_UNIT;
}

export function pad(self: Formatter, value: string): FmtResult {
	const characters = [...value];
	const truncated = self.spec.precision === null ? value : characters.slice(0, self.spec.precision).join("");
	writeAligned(self, truncated, [...truncated].length, "left");
	return OK_UNIT;
}

export function padIntegral(self: Formatter, isNonNegative: boolean, prefix: string, digits: string): FmtResult {
	const sign = isNonNegative ? (self.spec.sign === "+" ? "+" : "") : "-";
	const renderedPrefix = self.spec.alternate ? prefix : "";
	const body = sign + renderedPrefix + digits;
	const bodyLength = [...body].length;
	const width = self.spec.width ?? 0;
	if (bodyLength >= width) return writeStrFormatter(self, body);
	const missing = width - bodyLength;
	if (self.spec.zeroPad) return writeStrFormatter(self, sign + renderedPrefix + repeated("0", missing) + digits);
	writeAligned(self, body, bodyLength, "right");
	return OK_UNIT;
}

// Numeric records call this after producing Rust-compatible decimal digits.
export function padNumeric(self: Formatter, value: string): FmtResult {
	const hasSign = value.startsWith("-") || value.startsWith("+");
	// A NaN has no sign to show, whatever the formatter asks for.
	const sign = hasSign ? value[0] ?? "" : self.spec.sign === "+" && value !== "NaN" ? "+" : "";
	return padFormattedParts(self, sign, "", hasSign ? value.slice(1) : value);
}

export function padFormattedParts(self: Formatter, sign: string, prefix: string, body: string): FmtResult {
	const rendered = sign + prefix + body;
	const renderedLength = [...rendered].length;
	const width = self.spec.width ?? 0;
	if (renderedLength >= width) return writeStrFormatter(self, rendered);
	const missing = width - renderedLength;
	if (self.spec.zeroPad) return writeStrFormatter(self, sign + prefix + repeated("0", missing) + body);
	writeAligned(self, rendered, renderedLength, "right");
	return OK_UNIT;
}

export function writePadding(self: Formatter, count: number): undefined { self.output += repeated(self.spec.fill, count); }

export function writeAligned(self: Formatter, value: string, length: number, defaultAlignment: "left" | "right"): undefined {
	const missing = Math.max(0, (self.spec.width ?? 0) - length);
	const alignment = self.spec.align ?? defaultAlignment;
	if (alignment === "left") { self.output += value; writePadding(self, missing); return; }
	if (alignment === "right") { writePadding(self, missing); self.output += value; return; }
	const left = Math.floor(missing / 2);
	writePadding(self, left);
	self.output += value;
	writePadding(self, missing - left);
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

export function toString(self: Formatter): string { return self.output; }

export function specFormatter(self: Formatter): FormatSpec { return self.spec; }

export function pretty(self: Formatter): boolean { return self.spec.alternate; }

export function indentLevel(self: Formatter): number { return self.indent; }

export function indentFormatter(self: Formatter): string { return "    ".repeat(self.indent); }

export function childIndent(self: Formatter): string { return "    ".repeat(self.indent + 1); }

export class DebugStruct {
	readonly formatter: Formatter;
	readonly name: string;
	readonly fields: string[] = [];
	constructor(formatter: Formatter, name: string) { this.formatter = formatter; this.name = name; }
}

export function fieldDebugStruct<T>(self: DebugStruct, name: string, value: T, record?: Debug<T>): DebugStruct { self.fields.push(`${name}: ${renderDebugValue(self.formatter, value, record)}`); return self; }

export function finishNonExhaustiveDebugStruct(self: DebugStruct): FmtResult { return finishWithDebugStruct(self, true); }

export function finishDebugStruct(self: DebugStruct): FmtResult { return finishWithDebugStruct(self, false); }

export function finishWithDebugStruct(self: DebugStruct, nonExhaustive: boolean): FmtResult {
	if (self.fields.length === 0 && !nonExhaustive) return writeStrFormatter(self.formatter, self.name);
	if (!pretty(self.formatter)) {
		const suffix = nonExhaustive ? (self.fields.length === 0 ? ".." : ", ..") : "";
		return writeStrFormatter(self.formatter, `${self.name} { ${self.fields.join(", ")}${suffix} }`);
	}
	writeStrFormatter(self.formatter, `${self.name} {\n`);
	for (const field of self.fields) writeStrFormatter(self.formatter, `${childIndent(self.formatter)}${field},\n`);
	if (nonExhaustive) writeStrFormatter(self.formatter, `${childIndent(self.formatter)}..\n`);
	return writeStrFormatter(self.formatter, `${indentFormatter(self.formatter)}}`);
}

export class DebugTuple {
	readonly formatter: Formatter;
	readonly name: string;
	readonly fields: string[] = [];
	constructor(formatter: Formatter, name: string) { this.formatter = formatter; this.name = name; }
}

export function fieldDebugTuple<T>(self: DebugTuple, value: T, record?: Debug<T>): DebugTuple { self.fields.push(renderDebugValue(self.formatter, value, record)); return self; }

export function finishNonExhaustiveDebugTuple(self: DebugTuple): FmtResult { return finishWithDebugTuple(self, true); }

export function finishDebugTuple(self: DebugTuple): FmtResult { return finishWithDebugTuple(self, false); }

export function finishWithDebugTuple(self: DebugTuple, nonExhaustive: boolean): FmtResult {
	const open = self.name.length === 0 ? "(" : `${self.name}(`;
	if (self.fields.length === 0 && !nonExhaustive) return writeStrFormatter(self.formatter, self.name.length === 0 ? "()" : self.name);
	if (!pretty(self.formatter)) {
		const entries = nonExhaustive ? [...self.fields, ".."] : self.fields;
		const comma = entries.length === 1 && self.name.length === 0 ? "," : "";
		return writeStrFormatter(self.formatter, `${open}${entries.join(", ")}${comma})`);
	}
	writeStrFormatter(self.formatter, `${open}\n`);
	for (const field of self.fields) writeStrFormatter(self.formatter, `${childIndent(self.formatter)}${field},\n`);
	if (nonExhaustive) writeStrFormatter(self.formatter, `${childIndent(self.formatter)}..\n`);
	return writeStrFormatter(self.formatter, `${indentFormatter(self.formatter)})`);
}

export class DebugList {
	readonly formatter: Formatter;
	readonly open: string;
	readonly close: string;
	readonly entries: string[] = [];
	constructor(formatter: Formatter, open: string, close: string) { this.formatter = formatter; this.open = open; this.close = close; }
}

export function entryDebugList<T>(self: DebugList, value: T, record?: Debug<T>): DebugList { self.entries.push(renderDebugValue(self.formatter, value, record)); return self; }

export function entriesDebugList<T>(self: DebugList, values: Iterable<T>, record?: Debug<T>): DebugList {
	consume(values, (value) => entryDebugList(self, value, record));
	return self;
}

export function finishNonExhaustiveDebugList(self: DebugList): FmtResult { return finishWithDebugList(self, true); }

export function finishDebugList(self: DebugList): FmtResult { return finishWithDebugList(self, false); }

export function finishWithDebugList(self: DebugList, nonExhaustive: boolean): FmtResult {
	if (self.entries.length === 0 && !nonExhaustive) return writeStrFormatter(self.formatter, self.open + self.close);
	if (!pretty(self.formatter)) {
		const suffix = nonExhaustive ? (self.entries.length === 0 ? ".." : ", ..") : "";
		return writeStrFormatter(self.formatter, `${self.open}${self.entries.join(", ")}${suffix}${self.close}`);
	}
	writeStrFormatter(self.formatter, `${self.open}\n`);
	for (const entry of self.entries) writeStrFormatter(self.formatter, `${childIndent(self.formatter)}${entry},\n`);
	if (nonExhaustive) writeStrFormatter(self.formatter, `${childIndent(self.formatter)}..\n`);
	return writeStrFormatter(self.formatter, `${indentFormatter(self.formatter)}${self.close}`);
}

export class DebugMap {
	readonly formatter: Formatter;
	readonly entries: string[] = [];
	pendingKey: string | null = null;
	constructor(formatter: Formatter) { this.formatter = formatter; }
}

export function entryDebugMap<K, V>(self: DebugMap, key: K, value: V, keyRecord?: Debug<K>, valueRecord?: Debug<V>): DebugMap { valueDebugMap(keyDebugMap(self, key, keyRecord), value, valueRecord); return self; }

export function keyDebugMap<K>(self: DebugMap, key: K, record?: Debug<K>): DebugMap {
	if (self.pendingKey !== null) panic("attempted to begin a new map entry without completing the previous one");
	self.pendingKey = renderDebugValue(self.formatter, key, record);
	return self;
}

export function valueDebugMap<V>(self: DebugMap, value: V, record?: Debug<V>): DebugMap {
	if (self.pendingKey === null) panic("attempted to format a map value before its key");
	self.entries.push(`${self.pendingKey}: ${renderDebugValue(self.formatter, value, record)}`);
	self.pendingKey = null;
	return self;
}

export function entriesDebugMap<K, V>(self: DebugMap, values: Iterable<readonly [K, V]>, keyRecord: Debug<K>, valueRecord: Debug<V>): DebugMap {
	consume(values, (entry) => entryDebugMap(self, entry[0], entry[1], keyRecord, valueRecord));
	return self;
}

export function finishNonExhaustiveDebugMap(self: DebugMap): FmtResult { return finishWithDebugMap(self, true); }

export function finishDebugMap(self: DebugMap): FmtResult { return finishWithDebugMap(self, false); }

export function finishWithDebugMap(self: DebugMap, nonExhaustive: boolean): FmtResult {
	if (self.pendingKey !== null) panic("attempted to finish a map with a partial entry");
	if (self.entries.length === 0 && !nonExhaustive) return writeStrFormatter(self.formatter, "{}");
	if (!pretty(self.formatter)) {
		const suffix = nonExhaustive ? (self.entries.length === 0 ? ".." : ", ..") : "";
		return writeStrFormatter(self.formatter, `{${self.entries.join(", ")}${suffix}}`);
	}
	writeStrFormatter(self.formatter, "{\n");
	for (const entry of self.entries) writeStrFormatter(self.formatter, `${childIndent(self.formatter)}${entry},\n`);
	if (nonExhaustive) writeStrFormatter(self.formatter, `${childIndent(self.formatter)}..\n`);
	return writeStrFormatter(self.formatter, `${indentFormatter(self.formatter)}}`);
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

export function format(argumentsValue: Arguments): string { const formatter = new Formatter(); writeFmt(formatter, argumentsValue); return toString(formatter); }
export function display<T>(value: T, formatterFunction: (value: T, formatter: Formatter) => unknown): string { const formatter = new Formatter(); formatterFunction(value, formatter); return toString(formatter); }
export function asStr(argumentsValue: Arguments): string | null { return argumentsValue.args.length === 0 && argumentsValue.pieces.length === 1 ? argumentsValue.pieces[0] ?? "" : null; }

export function assertFailed<L, R>(kind: "Eq" | "Ne" | "Match", left: L, right: R, message: Arguments | null, leftDebug: Debug<L>, rightDebug: Debug<R>): never {
	const operator = kind === "Eq" ? "==" : kind === "Ne" ? "!=" : "matches";
	const detail = message === null ? "" : `: ${format(message)}`;
	return panic(`assertion \`left ${operator} right\` failed${detail}\n  left: ${display(left, leftDebug.fmt)}\n right: ${display(right, rightDebug.fmt)}`);
}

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
