// The records of `fs::OpenOptions`, `fs::DirBuilder` and `fs::TryLockError`, as Rust derives
// and writes them.

import { DebugBool } from "../bool/bool.ts";
import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import type { Formatter } from "../fmt/fmt.ts";
import { Debug as DebugIoError } from "../io/error.ts";
import type { Clone, Debug, Display } from "../lang/traits.ts";
import { Debug as DebugI32 } from "../num/integer/namespaces/i32.ts";
import { DebugStr, DisplayStr } from "../str/records.ts";
import { OpenOptions, type TryLockError } from "./file.ts";
import type { DirBuilder } from "./functions.ts";
import { writeMode } from "./metadata.ts";
import { errorRecord } from "../lang/dyn.ts";

const DebugMode: Debug<number> = { fmt: writeMode };

/** `OpenOptions(OpenOptions { .. })`: the library's tuple of the system's options. */
export const DebugOpenOptions: Debug<OpenOptions> = {
	fmt: (options, formatter) =>
		finishDebugTuple(
			fieldDebugTuple(debugTuple(formatter, "OpenOptions"), options, {
				fmt: (held: OpenOptions, inner: Formatter) => {
					let built = fieldDebugStruct(debugStruct(inner, "OpenOptions"), "read", held.read, DebugBool);
					built = fieldDebugStruct(built, "write", held.write, DebugBool);
					built = fieldDebugStruct(built, "append", held.append, DebugBool);
					built = fieldDebugStruct(built, "truncate", held.truncate, DebugBool);
					built = fieldDebugStruct(built, "create", held.create, DebugBool);
					built = fieldDebugStruct(built, "create_new", held.createNew, DebugBool);
					built = fieldDebugStruct(built, "custom_flags", held.customFlags, DebugI32);
					return finishDebugStruct(fieldDebugStruct(built, "mode", held.mode, DebugMode));
				},
			}),
		),
};

export const CloneOpenOptions: Clone<OpenOptions> = {
	clone: (options) => Object.assign(new OpenOptions(), options),
};

/** `DirBuilder { inner: DirBuilder { mode }, recursive }`. */
export const DebugDirBuilder: Debug<DirBuilder> = {
	fmt: (builder, formatter) =>
		finishDebugStruct(
			fieldDebugStruct(
				fieldDebugStruct(debugStruct(formatter, "DirBuilder"), "inner", builder.mode, {
					fmt: (mode: number, inner: Formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(inner, "DirBuilder"), "mode", mode, DebugMode)),
				}),
				"recursive",
				builder.recursive,
				DebugBool,
			),
		),
};

/** The error's own `Debug`, and `WouldBlock` as the text `"WouldBlock"` writes by its `Debug`. */
export const DebugTryLockError: Debug<TryLockError> = {
	fmt: (error, formatter) => (error.tag === "Error" ? DebugIoError.fmt(error[0], formatter) : DebugStr.fmt("WouldBlock", formatter)),
};

export const DisplayTryLockError: Display<TryLockError> = {
	fmt: (error, formatter) =>
		DisplayStr.fmt(
			error.tag === "Error" ? "lock acquisition failed due to I/O error" : "lock acquisition failed because the operation would block",
			formatter,
		),
};

export const ErrorTryLockError = errorRecord((_error: TryLockError): null => null);
