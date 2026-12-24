// `fmt::DebugStruct`, `DebugTuple`, `DebugList`, `DebugSet` and `DebugMap`, as Rust's write them:
// each part written as it comes, and under `{:#?}` each field through a `PadAdapter`.
import { FORMATTED, LITERAL, panic } from "../lang/panic.ts";
import { stdAt, type StdSite } from "../lang/std-site.ts";
import {
	DEBUG_LIST_ENTRIES_NEXT,
	DEBUG_MAP,
	DEBUG_MAP_ENTRIES_NEXT,
	DEBUG_SET_ENTRIES_NEXT,
	DEBUG_STRUCT_FIELDS_FINISH,
} from "../lang/std-locations.ts";
import { deref, type Ref } from "../lang/ref.ts";
import type { Debug } from "../lang/traits.ts";
import { consume } from "../iter/consume.ts";
import { failed, type FmtResult, Formatter, type FormatSink, OK_UNIT, outcome, pretty, written, writeStrFormatter } from "./fmt.ts";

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

/** Writes `value` by its `Debug` record, or the record its trait object's vtable holds. */
function debugged<T>(formatter: Formatter, value: T, record?: Debug<T>): FmtResult {
	if (record !== undefined) return outcome(record.fmt(value, formatter));
	if (isDynamicDebug(value)) return outcome(value.vtable.Debug.fmt(value.data, formatter));
	return panic("debug builder value is missing its Debug record");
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

/** A formatter with `formatter`'s options that writes to `sink`. */
function wrapped(formatter: Formatter, sink: FormatSink): Formatter { return new Formatter(formatter.spec, sink); }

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

export function debugStructFieldsFinishFormatter(self: Formatter, name: string, names: readonly (string | Ref<string>)[], values: readonly unknown[]): FmtResult { return debugStructFieldsFinish(self, name, names, values); }

export function debugTupleField1Finish(self: Formatter, name: string, value1: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1]); }

export function debugTupleField2Finish(self: Formatter, name: string, value1: unknown, value2: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1, value2]); }

export function debugTupleField3Finish(self: Formatter, name: string, value1: unknown, value2: unknown, value3: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1, value2, value3]); }

export function debugTupleField4Finish(self: Formatter, name: string, value1: unknown, value2: unknown, value3: unknown, value4: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1, value2, value3, value4]); }

export function debugTupleField5Finish(self: Formatter, name: string, value1: unknown, value2: unknown, value3: unknown, value4: unknown, value5: unknown): FmtResult { return debugTupleFieldsFinish(self, name, [value1, value2, value3, value4, value5]); }

export function debugTupleFieldsFinishFormatter(self: Formatter, name: string, values: readonly unknown[]): FmtResult { return debugTupleFieldsFinish(self, name, values); }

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

/** Writes each value; one taken by value is dropped with `dropValue` once written, or as a panic unwinds out of its write. */
export function entriesDebugList<T>(self: DebugList, values: Iterable<T>, record?: Debug<T>, dropValue?: (value: T) => void): DebugList {
	return entriesStepped(self, values, DEBUG_LIST_ENTRIES_NEXT, record, dropValue);
}

/** A set's `entries`, which steps its iterator at a site of its own. */
export function entriesDebugSet<T>(self: DebugList, values: Iterable<T>, record?: Debug<T>, dropValue?: (value: T) => void): DebugList {
	return entriesStepped(self, values, DEBUG_SET_ENTRIES_NEXT, record, dropValue);
}

function entriesStepped<T>(self: DebugList, values: Iterable<T>, site: StdSite, record?: Debug<T>, dropValue?: (value: T) => void): DebugList {
	consume(values, (value) => {
		try {
			entryDebugList(self, value, record);
		} finally {
			dropValue?.(value);
		}
	}, undefined, site);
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
	if (self.hasKey) panic("attempted to begin a new map entry without completing the previous one", LITERAL, "report", stdAt(DEBUG_MAP));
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
		if (!self.hasKey) panic("attempted to format a map value before its key", LITERAL, "report", stdAt(DEBUG_MAP));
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

/** Writes each entry; one taken by value is dropped with `dropEntry` once written, or as a panic unwinds out of its write. */
export function entriesDebugMap<K, V>(
	self: DebugMap,
	values: Iterable<readonly [K, V]>,
	keyRecord: Debug<K>,
	valueRecord: Debug<V>,
	dropEntry?: (entry: readonly [K, V]) => void,
): DebugMap {
	consume(values, (entry) => {
		try {
			entryDebugMap(self, entry[0], entry[1], keyRecord, valueRecord);
		} finally {
			dropEntry?.(entry);
		}
	}, undefined, DEBUG_MAP_ENTRIES_NEXT);
	return self;
}

export function finishDebugMap(self: DebugMap): FmtResult {
	if (failed(self.result)) return self.result;
	if (self.hasKey) panic("attempted to finish a map with a partial entry", LITERAL, "report", stdAt(DEBUG_MAP));
	self.result = writeStrFormatter(self.formatter, "}");
	return self.result;
}

/** `finish_non_exhaustive`: `..` where the entries end. */
export function finishNonExhaustiveDebugMap(self: DebugMap): FmtResult {
	if (failed(self.result)) return self.result;
	if (self.hasKey) panic("attempted to finish a map with a partial entry", LITERAL, "report", stdAt(DEBUG_MAP));
	const formatter = self.formatter;
	if (!self.hasFields) self.result = writeStrFormatter(formatter, "..}");
	else if (pretty(formatter)) {
		const writer = wrapped(formatter, new PadAdapter(formatter.sink));
		self.result = written(() => writeStrFormatter(writer, "..\n"), () => writeStrFormatter(formatter, "}"));
	} else self.result = writeStrFormatter(formatter, ", ..}");
	return self.result;
}

export function debugStructFieldsFinish(formatter: Formatter, name: string, names: readonly (string | Ref<string>)[], values: readonly unknown[], records: readonly Debug<unknown>[] = []): FmtResult {
	if (names.length !== values.length) panic(`assertion \`left == right\` failed\n  left: ${names.length}\n right: ${values.length}`, FORMATTED, "report", stdAt(DEBUG_STRUCT_FIELDS_FINISH));
	const builder = debugStruct(formatter, name);
	for (let index = 0; index < names.length; index += 1) {
		const fieldName = names[index];
		if (fieldName !== undefined) fieldDebugStruct(builder, deref(fieldName), values[index], records[index]);
	}
	return finishDebugStruct(builder);
}

export function debugTupleFieldsFinish(formatter: Formatter, name: string, values: readonly unknown[], records: readonly Debug<unknown>[] = []): FmtResult {
	const builder = debugTuple(formatter, name);
	for (let index = 0; index < values.length; index += 1) fieldDebugTuple(builder, values[index], records[index]);
	return finishDebugTuple(builder);
}

