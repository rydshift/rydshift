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
import { HOST_OS } from "../fs/host.ts";
import type { Debug } from "../lang/traits.ts";
import { Debug as DebugI32 } from "../num/integer/namespaces/i32.ts";
import { Debug as DebugOption, type Option } from "../option/option.ts";
import { debugOsStr, DebugOsStr } from "../path/display.ts";
import { type OsBytes, toStringLossy } from "../path/os-str.ts";
import type { Command } from "./command.ts";
import type { Stdio } from "./stdio.ts";

const DebugCString: Debug<OsBytes> = { fmt: (bytes, formatter) => debugCStr(bytes, formatter) };

/** A descriptor as `OwnedFd` and `BorrowedFd` show it, by `name`. */
const debugDescriptor = (name: string): Debug<number> => ({
	fmt: (fd, formatter) => finishDebugStruct(fieldDebugStruct(debugStruct(formatter, name), "fd", fd, DebugI32)),
});

const DebugFileDesc: Debug<number> = {
	fmt: (fd, formatter) => finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "FileDesc"), fd, debugDescriptor("OwnedFd"))),
};

/** What the platform's `Stdio` derives its `Debug` as, by the stream it stands for. */
const DebugPlatformStdio: Debug<Stdio> = {
	fmt(stdio, formatter) {
		if (typeof stdio === "string") {
			return writeStrFormatter(formatter, stdio === "inherit" ? "Inherit" : stdio === "ignore" ? "Null" : "MakePipe");
		}
		if (stdio.kind === "standard") {
			return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "StaticFd"), stdio.fd, debugDescriptor("BorrowedFd")));
		}
		const fd = stdio.kind === "file" ? stdio.file.fd : stdio.pipe.fd;
		return finishDebugTuple(fieldDebugTuple(debugTuple(formatter, "Fd"), fd, DebugFileDesc));
	},
};

/** The changes to the environment, in the order of their names, as the `BTreeMap` holds them. */
function changes(command: Command): (readonly [OsBytes, OsBytes | undefined])[] {
	return [...command.vars.values()].sort(([left], [right]) => {
		const shared = Math.min(left.length, right.length);
		for (let index = 0; index < shared; index++) {
			const difference = (left[index] ?? 0) - (right[index] ?? 0);
			if (difference !== 0) return difference;
		}
		return left.length - right.length;
	});
}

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
	let builder = fieldDebugStruct(debugStruct(formatter, "Command"), "program", command.argv[0] ?? [], DebugCString);
	builder = fieldDebugStruct(builder, "args", command.argv, argv);
	if (!command.unchanged()) builder = fieldDebugStruct(builder, "env", command, DebugCommandEnv);
	if (command.cwd !== undefined) builder = fieldDebugStruct(builder, "cwd", command.cwd, DebugOption(DebugCString));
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
	const [program, ...args] = command.argv;
	pieces.push(render(program ?? [], debugCStr));
	for (const argument of args) pieces.push(` ${render(argument, debugOsStr)}`);
	return writeStrFormatter(formatter, pieces.join(""));
}

export const DebugCommand: Debug<Command> = {
	fmt: (command, formatter) => (alternate(formatter) ? structured(command, formatter) : line(command, formatter)),
};
