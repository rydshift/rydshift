// `process::Command` as Rust's Unix library builds one up: the program and its arguments as the C
// strings it keeps of them, the changes to the environment by name, the directory, and the
// streams it was told to give the child.

import { environmentPairs } from "../env/env.ts";
import type { Iter } from "../iter/iter.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import { ofText, type OsBytes, toOsString } from "../path/os-str.ts";
import { dropStdio, type Stdio } from "./stdio.ts";

/** What `os2c` keeps of text that holds a NUL byte, which no C string can. */
const WITH_NUL = ofText("<string-with-nul>");

/** `process::Command`. */
export class Command {
	/** The program `execvp` is given to find. */
	readonly program: OsBytes;
	/** What the program is told it is called, its own name unless `arg0` gave another, then each
	 * argument. */
	readonly argv: OsBytes[];
	/** The user and the group the child runs as, the program's unless it was told. */
	uid: number | undefined = undefined;
	gid: number | undefined = undefined;
	/** Whether the child starts a session of its own. */
	setsid = false;
	/** Whether `env_clear` was called, after which only what is set reaches the child. */
	clear = false;
	/** Each variable set or removed since, keyed by its name's bytes. */
	readonly vars = new Map<string, [OsBytes, OsBytes | undefined]>();
	cwd: OsBytes | undefined = undefined;
	stdin: Stdio | undefined = undefined;
	stdout: Stdio | undefined = undefined;
	stderr: Stdio | undefined = undefined;
	/** Whether text it was given held a NUL byte, which makes running it fail. */
	sawNul = false;
	/** Whether `PATH` was set or removed. */
	sawPath = false;

	constructor(program: OsBytes) {
		this.program = this.cString(program);
		this.argv = [this.program];
	}

	/** `os2c`: the bytes as a C string keeps them, or a stand-in where they hold a NUL byte. */
	cString(bytes: readonly number[]): OsBytes {
		if (!bytes.includes(0)) return toOsString(bytes);
		this.sawNul = true;
		return toOsString(WITH_NUL);
	}

	/** `have_changed_path`: whether the program is searched for in the child's environment. */
	changedPath(): boolean {
		return this.sawPath || this.clear;
	}

	/** Whether the child is started with what only the worker's `spawn` gives it. */
	asksWorker(): boolean {
		return this.setsid || this.uid !== undefined || this.gid !== undefined || this.argv[0] !== this.program;
	}

	/** Whether nothing changes the environment the child is given. */
	unchanged(): boolean {
		return !this.clear && this.vars.size === 0;
	}
}

/** A variable's name as the map of changes keys it: each byte a character. */
function keyOf(bytes: readonly number[]): string {
	return String.fromCharCode(...bytes);
}

/** `maybe_saw_path`: notes a change to `PATH`. */
function sawPath(command: Command, key: readonly number[]): void {
	if (keyOf(key) === "PATH") command.sawPath = true;
}

export function commandNew(program: readonly number[]): Command {
	return new Command(toOsString(program));
}

export function commandArg(command: Command, argument: readonly number[]): Command {
	command.argv.push(command.cString(argument));
	return command;
}

/** `CommandExt::arg0`. */
export function commandArg0(command: Command, argument: readonly number[]): Command {
	command.argv[0] = command.cString(argument);
	return command;
}

export function commandUid(command: Command, id: number): Command {
	command.uid = id;
	return command;
}

export function commandGid(command: Command, id: number): Command {
	command.gid = id;
	return command;
}

export function commandSetsid(command: Command, setsid: boolean): Command {
	command.setsid = setsid;
	return command;
}

/** `args`: each item viewed and added in turn, then dropped. */
export function commandArgs<T>(
	command: Command,
	items: Iter<T>,
	view: (item: T) => readonly number[],
	dropItem?: (item: T) => void,
): Command {
	try {
		for (const item of items) {
			commandArg(command, view(item));
			items.release(item, dropItem);
		}
	} finally {
		items.drop();
	}
	return command;
}

export function commandEnv(command: Command, key: readonly number[], value: readonly number[]): Command {
	sawPath(command, key);
	command.vars.set(keyOf(key), [toOsString(key), toOsString(value)]);
	return command;
}

/** `envs`: each pair's name and value viewed and set in turn, then dropped. */
export function commandEnvs<T>(
	command: Command,
	items: Iter<T>,
	view: (item: T) => readonly [readonly number[], readonly number[]],
	dropItem?: (item: T) => void,
): Command {
	try {
		for (const item of items) {
			const [key, value] = view(item);
			commandEnv(command, key, value);
			items.release(item, dropItem);
		}
	} finally {
		items.drop();
	}
	return command;
}

/** `env_remove`: a removal kept as a change, or forgotten where the environment is cleared. */
export function commandEnvRemove(command: Command, key: readonly number[]): Command {
	sawPath(command, key);
	if (command.clear) command.vars.delete(keyOf(key));
	else command.vars.set(keyOf(key), [toOsString(key), undefined]);
	return command;
}

export function commandEnvClear(command: Command): Command {
	command.clear = true;
	command.vars.clear();
	return command;
}

export function commandCurrentDir(command: Command, directory: readonly number[]): Command {
	command.cwd = command.cString(directory);
	return command;
}

export function commandStdin(command: Command, stdio: Stdio): Command {
	if (command.stdin !== undefined) dropStdio(command.stdin);
	command.stdin = stdio;
	return command;
}

export function commandStdout(command: Command, stdio: Stdio): Command {
	if (command.stdout !== undefined) dropStdio(command.stdout);
	command.stdout = stdio;
	return command;
}

export function commandStderr(command: Command, stdio: Stdio): Command {
	if (command.stderr !== undefined) dropStdio(command.stderr);
	command.stderr = stdio;
	return command;
}

/** The drop: what each stream it was given is made of closes. */
export function dropCommand(command: Command): undefined {
	for (const stream of [command.stdin, command.stdout, command.stderr]) if (stream !== undefined) dropStdio(stream);
}

export function commandGetProgram(command: Command): OsBytes {
	return command.program;
}

export function commandGetCurrentDir(command: Command): Option<OsBytes> {
	return command.cwd === undefined ? null : some(command.cwd);
}

export function commandGetEnvClear(command: Command): boolean {
	return command.clear;
}

/** Which of two names sorts first, by their bytes, as the `BTreeMap` of changes orders them. */
function byBytes(left: readonly number[], right: readonly number[]): number {
	const shared = Math.min(left.length, right.length);
	for (let index = 0; index < shared; index++) {
		const difference = (left[index] ?? 0) - (right[index] ?? 0);
		if (difference !== 0) return difference;
	}
	return left.length - right.length;
}

/** The changes to the environment, in the order of their names, as the `BTreeMap` holds them. */
export function changes(command: Command): (readonly [OsBytes, OsBytes | undefined])[] {
	return [...command.vars.values()].sort(([left], [right]) => byBytes(left, right));
}

/** `capture`: the environment the child is given where it changes, in the order of its names:
 * the program's own unless cleared, with each change made. */
export function capturedEnvironment(command: Command): [OsBytes, OsBytes][] {
	const captured = new Map<string, [OsBytes, OsBytes]>();
	if (!command.clear) {
		for (const [key, value] of environmentPairs()) captured.set(keyOf(key), [key, value]);
	}
	for (const [held, [key, value]] of command.vars) {
		if (value === undefined) captured.delete(held);
		else captured.set(held, [key, value]);
	}
	return [...captured.values()].sort(([left], [right]) => byBytes(left, right));
}
