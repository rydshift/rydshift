import type {
	FmtError as FmtErrorObject,
	Formatter as FormatterObject,
} from "./fmt.ts";
import type {
	DebugList as DebugListObject,
	DebugMap as DebugMapObject,
	DebugStruct as DebugStructObject,
	DebugTuple as DebugTupleObject,
} from "./builders.ts";

export * as Fmt from "./namespaces/fmt.ts";
export * as Formatter from "./namespaces/formatter.ts";
export type FormatterType = FormatterObject;
export * as DebugStruct from "./namespaces/debug-struct.ts";
export type DebugStructType = DebugStructObject;
export * as DebugTuple from "./namespaces/debug-tuple.ts";
export type DebugTupleType = DebugTupleObject;
export * as DebugList from "./namespaces/debug-list.ts";
export type DebugListType = DebugListObject;
export * as DebugMap from "./namespaces/debug-map.ts";
export type DebugMapType = DebugMapObject;
export * as FmtError from "./namespaces/fmt-error.ts";
export type FmtErrorType = FmtErrorObject;

export { writeStr } from "./fmt.ts";
export { arg } from "./arguments.ts";
export { debugStructFieldsFinish, debugTupleFieldsFinish } from "./builders.ts";
export { format, panicArguments } from "./text.ts";
export type { Alignment, FmtResult, FormatSpec } from "./fmt.ts";
export type { Argument, Arguments, PlaceholderSpec } from "./arguments.ts";
export type { WriteRecord } from "./write.ts";
