// `process::CommandArgs` and `process::CommandEnvs`: what is left of a command's arguments, and of
// the changes it makes to the environment, in the order of their names.

import { debugList, debugStruct, debugTuple, entryDebugList, fieldDebugStruct, fieldDebugTuple, finishDebugList, finishDebugStruct, finishDebugTuple } from "../fmt/builders.ts";
import type { Formatter } from "../fmt/fmt.ts";
import { debugCStr } from "../ffi/debug.ts";
import { Iter } from "../iter/iter.ts";
import type { Debug } from "../lang/traits.ts";
import { Debug as DebugOption, type Option, some } from "../option/option.ts";
import { DebugOsStr } from "../path/display.ts";
import type { OsBytes } from "../path/os-str.ts";
import { changes, type Command } from "./command.ts";

/** An iterator that gives what is left of `items` in turn, and knows how many are. */
abstract class Remaining<T> extends Iter<T> {
	private at = 0;

	constructor(private readonly items: readonly T[]) {
		super();
	}

	remaining(): readonly T[] {
		return this.items.slice(this.at);
	}

	next(): Option<T> {
		const item = this.items[this.at];
		if (item === undefined) return null;
		this.at += 1;
		return some(item);
	}

	override sizeHint(): [number, Option<number>] {
		const left = this.items.length - this.at;
		return [left, some(left)];
	}
}

export class CommandArgs extends Remaining<OsBytes> {}

export class CommandEnvs extends Remaining<[OsBytes, Option<OsBytes>]> {}

export const commandGetArgs = (command: Command): CommandArgs => new CommandArgs(command.argv.slice(1));

export const commandGetEnvs = (command: Command): CommandEnvs =>
	new CommandEnvs(changes(command).map(([name, value]) => [name, value ?? null]));

/** `CommandArgs { inner: [..] }`, each argument as the C string the command keeps. */
export const DebugCommandArgs: Debug<CommandArgs> = {
	fmt: (iterator, formatter) =>
		finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "CommandArgs"), "inner", iterator, {
			fmt(held: CommandArgs, inner: Formatter) {
				const list = debugList(inner);
				for (const argument of held.remaining()) entryDebugList(list, argument, { fmt: debugCStr });
				return finishDebugList(list);
			},
		})),
};

/** A change: its name, and its value where it sets one. */
const DebugChange: Debug<readonly [OsBytes, Option<OsBytes>]> = {
	fmt: ([name, value], formatter) =>
		finishDebugTuple(fieldDebugTuple(fieldDebugTuple(debugTuple(formatter, ""), name, DebugOsStr), value, DebugOption(DebugOsStr))),
};

/** `CommandEnvs { iter: [..] }`, each change as its name and its value. */
export const DebugCommandEnvs: Debug<CommandEnvs> = {
	fmt: (iterator, formatter) =>
		finishDebugStruct(fieldDebugStruct(debugStruct(formatter, "CommandEnvs"), "iter", iterator, {
			fmt(held: CommandEnvs, inner: Formatter) {
				const list = debugList(inner);
				for (const change of held.remaining()) entryDebugList(list, change, DebugChange);
				return finishDebugList(list);
			},
		})),
};
