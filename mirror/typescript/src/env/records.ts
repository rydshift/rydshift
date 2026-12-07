// The records of `env::VarError` and `env::JoinPathsError`, as Rust derives and writes them.

import { debugStruct, debugTuple, fieldDebugStruct, fieldDebugTuple, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import { Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import type { Clone, Debug, Display, PartialEq } from "../lang/traits.ts";
import { DebugOsStr } from "../path/display.ts";
import { toOsString } from "../path/os-str.ts";
import type { JoinPathsError, VarError } from "./env.ts";
import { errorRecord } from "../lang/dyn.ts";

export const DebugVarError: Debug<VarError> = {
	fmt: (error, formatter) =>
		error.tag === "NotPresent"
			? writeStrFormatter(formatter, "NotPresent")
			: finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "NotUnicode"), error[0], DebugOsStr)),
};

/** `write!`'s text, the value that is not UTF-8 written by its own `Debug`, unpadded. */
export const DisplayVarError: Display<VarError> = {
	fmt: (error, formatter) => {
		if (error.tag === "NotPresent") return writeStrFormatter(formatter, "environment variable not found");
		const written = writeStrFormatter(formatter, "environment variable was not valid unicode: ");
		return written.ok ? DebugOsStr.fmt(error[0], new Formatter(undefined, formatter.sink)) : written;
	},
};

export const CloneVarError: Clone<VarError> = {
	clone: (error) => (error.tag === "NotPresent" ? error : { tag: "NotUnicode", 0: toOsString(error[0]) }),
};

export const EqVarError: PartialEq<VarError> = {
	isEq: true,
	eq: (left, right) =>
		left.tag === "NotPresent"
			? right.tag === "NotPresent"
			: right.tag === "NotUnicode" && left[0].length === right[0].length && left[0].every((byte, index) => byte === right[0][index]),
};

export const ErrorVarError = errorRecord((_error: VarError): null => null);

export const DebugJoinPathsError: Debug<JoinPathsError> = {
	fmt: (_error, formatter) =>
		finishDebugStruct(
			fieldDebugStruct(debugStruct(formatter, "JoinPathsError"), "inner", undefined, {
				fmt: (_inner, inner) => writeStrFormatter(inner, "JoinPathsError"),
			}),
		),
};

export const DisplayJoinPathsError: Display<JoinPathsError> = {
	fmt: (_error, formatter) => writeStrFormatter(formatter, "path segment contains separator `:`"),
};

export const ErrorJoinPathsError = errorRecord((_error: JoinPathsError): null => null);
