import type {
	DebugList as DebugListObject,
	DebugMap as DebugMapObject,
	DebugStruct as DebugStructObject,
	DebugTuple as DebugTupleObject,
	FmtError as FmtErrorObject,
	Formatter as FormatterObject,
} from "./fmt.ts";

export * as Fmt from "./namespaces/fmt.ts";
export * as Formatter from "./namespaces/formatter.ts";
export type Formatter = FormatterObject;
export * as DebugStruct from "./namespaces/debug-struct.ts";
export type DebugStruct = DebugStructObject;
export * as DebugTuple from "./namespaces/debug-tuple.ts";
export type DebugTuple = DebugTupleObject;
export * as DebugList from "./namespaces/debug-list.ts";
export type DebugList = DebugListObject;
export * as DebugMap from "./namespaces/debug-map.ts";
export type DebugMap = DebugMapObject;
export * as FmtError from "./namespaces/fmt-error.ts";
export type FmtError = FmtErrorObject;

export { arg, debugStructFieldsFinish, debugTupleFieldsFinish, writeStr } from "./fmt.ts";
export { format } from "./text.ts";
export type { Alignment, Argument, Arguments, FmtResult, FormatSpec, PlaceholderSpec } from "./fmt.ts";
