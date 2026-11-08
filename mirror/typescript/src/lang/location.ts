// `core::panic::Location`: where a panic began, as rustc reports a call site, and what a
// `#[track_caller]` function is handed for its caller.
import { debugStruct, fieldDebugStruct, finishDebugStruct } from "../fmt/builders.ts";
import { type FmtResult, type Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import { Debug as DebugU32 } from "../num/integer/namespaces/u32.ts";
import { DebugStr } from "../str/records.ts";
import type { Clone, Debug, Display } from "./traits.ts";

/** A source file, a line and a column, each counted from one. */
export class Location {
	constructor(
		readonly file: string,
		readonly line: number,
		readonly column: number,
	) {}
}

/** The location at `file`, `line` and `column`. */
export function at(file: string, line: number, column: number): Location {
	return new Location(file, line, column);
}

export function file(location: Location): string {
	return location.file;
}

export function line(location: Location): number {
	return location.line;
}

export function column(location: Location): number {
	return location.column;
}

/** `file:line:column`. */
export const DisplayLocation: Display<Location> = {
	fmt: (location: Location, formatter: Formatter): FmtResult =>
		writeStrFormatter(formatter, `${location.file}:${location.line}:${location.column}`),
};

/** Rust's `Debug`. */
export const DebugLocation: Debug<Location> = {
	fmt: (location: Location, formatter: Formatter): FmtResult => {
		let builder = fieldDebugStruct(debugStruct(formatter, "Location"), "file", location.file, DebugStr);
		builder = fieldDebugStruct(builder, "line", location.line, DebugU32);
		return finishDebugStruct(fieldDebugStruct(builder, "column", location.column, DebugU32));
	},
};

export const CloneLocation: Clone<Location> = { clone: (value) => value };
export const CopyLocation = CloneLocation;
