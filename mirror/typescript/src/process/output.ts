// `process::Output`: a finished child's status and what it wrote to each stream it was piped,
// an object of the three public fields.

import { debugList, debugStruct, entriesDebugList, fieldDebugStruct, finishDebugList, finishDebugStruct } from "../fmt/builders.ts";
import type { Formatter } from "../fmt/fmt.ts";
import type { Clone, Debug, PartialEq } from "../lang/traits.ts";
import { Debug as DebugU8 } from "../num/integer/namespaces/u8.ts";
import { defaultReadToEnd } from "../io/read/defaults.ts";
import { SliceRead } from "../io/read/readers.ts";
import { newOsString, type OsBytes, toOsString } from "../path/os-str.ts";
import { DebugStr } from "../str/records.ts";
import { DebugExitStatus, type ExitStatus } from "./exit-status.ts";

/** `process::Output`. */
export interface Output {
	status: ExitStatus;
	stdout: number[];
	stderr: number[];
}

const UTF8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** What a child wrote, as `Output`'s `Debug` shows it: its text where it is UTF-8, and its bytes
 * otherwise. */
const DebugWritten: Debug<number[]> = {
	fmt(bytes, formatter: Formatter) {
		let text: string | undefined;
		try {
			text = UTF8.decode(Uint8Array.from(bytes));
		} catch (_invalid) {
			// Bytes that are not UTF-8 are shown as the vector they are.
			text = undefined;
		}
		if (text !== undefined) return DebugStr.fmt(text, formatter);
		return finishDebugList(entriesDebugList(debugList(formatter), bytes, DebugU8));
	},
};

export const DebugOutput: Debug<Output> = {
	fmt(output, formatter) {
		let builder = fieldDebugStruct(debugStruct(formatter, "Output"), "status", output.status, DebugExitStatus);
		builder = fieldDebugStruct(builder, "stdout", output.stdout, DebugWritten);
		return finishDebugStruct(fieldDebugStruct(builder, "stderr", output.stderr, DebugWritten));
	},
};

/** What the child wrote to a pipe, in a vector grown as `read_to_end` grows it reading a pipe
 * that holds all of it; nothing where the stream was not piped. */
export function written(data: Uint8Array | null): OsBytes {
	const bytes = newOsString();
	if (data === null) return bytes;
	// A read of bytes held in memory never fails.
	defaultReadToEnd(SliceRead, { v: Array.from(data) }, bytes);
	return bytes;
}

function sameBytes(left: readonly number[], right: readonly number[]): boolean {
	return left.length === right.length && left.every((byte, index) => byte === right[index]);
}

export const PartialEqOutput: PartialEq<Output> = {
	isEq: true,
	eq: (left, right) =>
		left.status === right.status && sameBytes(left.stdout, right.stdout) && sameBytes(left.stderr, right.stderr),
};

/** A clone of each field: the vectors as `to_vec` makes them, of exactly their room. */
export const CloneOutput: Clone<Output> = {
	clone: (output) => ({ status: output.status, stdout: toOsString(output.stdout), stderr: toOsString(output.stderr) }),
};
