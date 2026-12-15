// `Debug` of a Unix `Command` as Rust writes it: a line a shell would run, its C strings written
// as `ByteStr` writes them and what `get_args` gives as `OsStr` does, or with `{:#?}` the struct of
// what it holds.

import { DebugBool } from "../bool/bool.ts";
import {
	debugList,
	debugMap,
	debugStruct,
	debugTuple,
	entriesDebugList,
	entryDebugMap,
	fieldDebugStruct,
	fieldDebugTuple,
	finishDebugList,
	finishDebugMap,
	finishDebugStruct,
	finishDebugTuple,
} from "../fmt/builders.ts";
import { alternate, type FmtResult, type Formatter, writeStrFormatter } from "../fmt/fmt.ts";
import { render } from "../fmt/text.ts";
import { debugCStr } from "../ffi/debug.ts";
import { DebugBorrowedFd, DebugFileDesc, standardStream } from "../fs/descriptors.ts";
import { HOST_OS } from "../fs/host.ts";
import type { Debug } from "../lang/traits.ts";
import { Debug as DebugU32 } from "../num/integer/namespaces/u32.ts";
import { Debug as DebugOption, type Option } from "../option/option.ts";
import { debugOsStr, DebugOsStr } from "../path/display.ts";
import { type OsBytes, toStringLossy } from "../path/os-str.ts";
import { changes, type Command } from "./command.ts";
import type { Stdio } from "./stdio.ts";

const DebugCString: Debug<OsBytes> = { fmt: (bytes, formatter) => debugCStr(bytes, formatter) };

/** What the platform's `Stdio` derives its `Debug` as, by the stream it stands for. */
const DebugPlatformStdio: Debug<Stdio> = {
	fmt(stdio, formatter) {
		if (typeof stdio === "string") {
			return writeStrFormatter(formatter, stdio === "inherit" ? "Inherit" : stdio === "ignore" ? "Null" : "MakePipe");
		}
		if (stdio.kind === "standard") {
			return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "StaticFd"), standardStream(stdio.fd), DebugBorrowedFd));
		}
		return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Fd"), stdio.file, DebugFileDesc));
	},
};

/** `CommandEnv`'s `Debug`: whether it clears, and each change. */
const DebugCommandEnv: Debug<Command> = {
	fmt(command, formatter) {
		const vars: Debug<Command> = {
			fmt(held, inner) {
				const map = debugMap(inner);
				for (const [key, value] of changes(held)) {
					entryDebugMap<OsBytes, Option<OsBytes>>(map, key, value ?? null, DebugOsStr, DebugOption(DebugOsStr));
				}
				return finishDebugMap(map);
			},
		};
		const builder = fieldDebugStruct(debugStruct(formatter, "CommandEnv"), "clear", command.clear, DebugBool);
		return finishDebugStruct(fieldDebugStruct(builder, "vars", command, vars));
	},
};

function structured(command: Command, formatter: Formatter): FmtResult {
	const argv: Debug<OsBytes[]> = {
		fmt: (held, inner) => finishDebugList(entriesDebugList(debugList(inner), held, DebugCString)),
	};
	let builder = fieldDebugStruct(debugStruct(formatter, "Command"), "program", command.program, DebugCString);
	builder = fieldDebugStruct(builder, "args", command.argv, argv);
	if (!command.unchanged()) builder = fieldDebugStruct(builder, "env", command, DebugCommandEnv);
	if (command.cwd !== undefined) builder = fieldDebugStruct(builder, "cwd", command.cwd, DebugOption(DebugCString));
	if (command.uid !== undefined) builder = fieldDebugStruct(builder, "uid", command.uid, DebugOption(DebugU32));
	if (command.gid !== undefined) builder = fieldDebugStruct(builder, "gid", command.gid, DebugOption(DebugU32));
	const stream = DebugOption(DebugPlatformStdio);
	if (command.stdin !== undefined) builder = fieldDebugStruct(builder, "stdin", command.stdin, stream);
	if (command.stdout !== undefined) builder = fieldDebugStruct(builder, "stdout", command.stdout, stream);
	if (command.stderr !== undefined) builder = fieldDebugStruct(builder, "stderr", command.stderr, stream);
	if (HOST_OS === "linux") builder = fieldDebugStruct(builder, "create_pidfd", false, DebugBool);
	return finishDebugStruct(builder);
}

function line(command: Command, formatter: Formatter): FmtResult {
	const pieces: string[] = [];
	if (command.cwd !== undefined) pieces.push(`cd ${render(command.cwd, debugCStr)} && `);
	const changed = changes(command);
	if (command.clear) pieces.push("env -i ");
	else {
		const removed = changed.filter(([, value]) => value === undefined);
		if (removed.length > 0) pieces.push("env ");
		for (const [key] of removed) pieces.push(`-u ${toStringLossy(key)[0]} `);
	}
	for (const [key, value] of changed) {
		if (value !== undefined) pieces.push(`${toStringLossy(key)[0]}=${render(value, debugOsStr)} `);
	}
	const [called = command.program, ...args] = command.argv;
	const shown = render(called, debugCStr);
	const program = render(command.program, debugCStr);
	if (program !== shown) pieces.push(`[${program}] `);
	pieces.push(shown);
	for (const argument of args) pieces.push(` ${render(argument, debugOsStr)}`);
	return writeStrFormatter(formatter, pieces.join(""));
}

export const DebugCommand: Debug<Command> = {
	fmt: (command, formatter) => (alternate(formatter) ? structured(command, formatter) : line(command, formatter)),
};
