// `std::env` as Rust's Unix library runs it: the arguments and environment it reads once, as the
// vectors of bytes it copies them into, the directories it asks the system for, and the paths a
// variable lists, split at `:`. The environment is held as Rust's process holds it, in its order,
// as bytes: what the program sets is set on the host too, and reads back as it was set.

import { render } from "../fmt/text.ts";
import { Display as IoErrorDisplay, IoError } from "../io/error.ts";
import { FORMATTED, panic } from "../lang/panic.ts";
import { stdAt } from "../lang/std-site.ts";
import { ENV_REMOVE_VAR, ENV_SET_VAR } from "../lang/std-locations.ts";
import type { Option } from "../option/option.ts";
import { some } from "../option/option.ts";
import type { Iter } from "../iter/iter.ts";
import { DebugOsStr } from "../path/display.ts";
import { intoRustString, intoString, newOsString, type OsBytes, ofText, push, toOsString } from "../path/os-str.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { fromUtf8 } from "../str/utf8-error.ts";
import { hosted, hostEnvironment, hostHome, hostProcess, hostProgram, interiorNul, unsupported } from "./host.ts";
import { Args, ArgsOs, SEPARATOR, SplitPaths, type StringHolding, Vars, VarsOs } from "./iterators.ts";
import type { RustString } from "../string/rust-string.ts";

/** `env::VarError`. */
export type VarError = { readonly tag: "NotPresent" } | { readonly tag: "NotUnicode"; readonly 0: OsBytes };

/** `env::JoinPathsError`, which holds nothing. */
export class JoinPathsError {}

const EQUALS = 0x3d;

/** The host's text of `bytes`, which only bytes that are UTF-8 have. */
function hostText(bytes: readonly number[]): string {
	const decoded = fromUtf8(Array.from(bytes));
	return decoded.ok ? decoded.value : String.fromCharCode(...bytes);
}

/** A variable's name as the environment's map keys it: each byte a character. */
function keyOf(bytes: readonly number[]): string {
	return String.fromCharCode(...bytes);
}

/** The environment, read from the host the first time the program asks for it. */
let environment: Map<string, [OsBytes, OsBytes]> | undefined;

function variables(): Map<string, [OsBytes, OsBytes]> {
	if (environment === undefined) {
		environment = new Map();
		for (const [key, value] of hostEnvironment()) {
			const name = ofText(key);
			environment.set(keyOf(name), [name, ofText(value)]);
		}
	}
	return environment;
}

/** The environment's names and values, in its order, as a child that inherits it is given them. */
export function environmentPairs(): readonly (readonly [OsBytes, OsBytes])[] {
	return [...variables().values()];
}

/** What `setenv` and `unsetenv` refuse a name for: none, `=` in it, `EINVAL`. */
function refusedName(key: readonly number[]): IoError | undefined {
	if (key.includes(0)) return interiorNul();
	if (key.length === 0 || key.includes(EQUALS)) return new IoError({ tag: "Os", code: 22 });
	return undefined;
}

/** Strings the program holds plainly, and with their room. */
export const PLAIN_STRINGS: StringHolding<string> = { fromBytes: intoString };
export const STRING_OBJECTS: StringHolding<RustString> = { fromBytes: intoRustString };

export function args<T>(holding: StringHolding<T>): Args<T> {
	return new Args(argsOs(), holding);
}

export function vars<T>(holding: StringHolding<T>): Vars<T> {
	return new Vars(varsOs(), holding);
}

export function argsOs(): ArgsOs {
	const host = hostProcess();
	const given = host === undefined ? [] : host.argv.slice(1);
	return new ArgsOs(given.map((argument) => toOsString(ofText(argument))));
}

export function varsOs(): VarsOs {
	return new VarsOs([...variables().values()].map(([key, value]) => [toOsString(key), toOsString(value)]));
}

/** `env::var_os`: the value, copied, where the variable is set. */
export function variableOs(key: readonly number[]): Option<OsBytes> {
	if (key.includes(0)) return null;
	const held = variables().get(keyOf(key));
	return held === undefined ? null : some(toOsString(held[1]));
}

/** `env::var`: the value as a string, or why there is none. */
export function variable<T>(key: readonly number[], holding: StringHolding<T>): Result<T, VarError> {
	const value = variableOs(key);
	if (value === null) return err({ tag: "NotPresent" });
	const text = holding.fromBytes(value);
	return text.ok ? text : err({ tag: "NotUnicode", 0: text.error });
}

/** `env::set_var`, which panics where the system refuses the name or the value. */
export function setVariable(key: readonly number[], value: readonly number[]): undefined {
	const refused = refusedName(key) ?? (value.includes(0) ? interiorNul() : undefined);
	if (refused !== undefined) {
		const described = render(refused, (error, formatter) => IoErrorDisplay.fmt(error, formatter));
		panic(
			`failed to set environment variable \`${render(key, DebugOsStr.fmt)}\` to \`${render(value, DebugOsStr.fmt)}\`: ${described}`,
			FORMATTED,
			"report",
			stdAt(ENV_SET_VAR),
		);
	}
	variables().set(keyOf(key), [toOsString(key), toOsString(value)]);
	const host = hostProcess();
	if (host !== undefined) host.env[hostText(key)] = hostText(value);
	return undefined;
}

/** `env::remove_var`, which panics where the system refuses the name. */
export function removeVariable(key: readonly number[]): undefined {
	const refused = refusedName(key);
	if (refused !== undefined) {
		const described = render(refused, (error, formatter) => IoErrorDisplay.fmt(error, formatter));
		panic(
			`failed to remove environment variable \`${render(key, DebugOsStr.fmt)}\`: ${described}`,
			FORMATTED,
			"report",
			stdAt(ENV_REMOVE_VAR),
		);
	}
	variables().delete(keyOf(key));
	const host = hostProcess();
	if (host !== undefined) delete host.env[hostText(key)];
	return undefined;
}

/** `env::current_dir`: the working directory, in a vector of exactly its room. */
export function currentDir(): Result<OsBytes, IoError> {
	const host = hostProcess();
	if (host === undefined) return err(unsupported());
	const directory = hosted(() => host.cwd());
	return directory.ok ? ok(toOsString(ofText(directory.value))) : directory;
}

/** `env::set_current_dir`. */
export function setCurrentDir(path: readonly number[]): Result<undefined, IoError> {
	if (path.includes(0)) return err(interiorNul());
	const host = hostProcess();
	if (host === undefined) return err(unsupported());
	return hosted(() => {
		host.chdir(hostText(path));
		return undefined;
	});
}

/** `env::current_exe`: the program's file, canonical. */
export function currentExe(): Result<OsBytes, IoError> {
	const program = hostProgram();
	return program.ok ? ok(toOsString(ofText(program.value))) : program;
}

/** `env::home_dir`: `HOME` where it is set and not empty, and the account's otherwise. */
export function homeDir(): Option<OsBytes> {
	const home = variableOs(ofText("HOME"));
	if (home !== null && home.length > 0) return some(home);
	const account = hostHome();
	return account === undefined ? null : some(toOsString(ofText(account)));
}

/** `env::temp_dir`: `TMPDIR` where it is set, and `/tmp` otherwise, as a system without a
 * per-user temporary directory gives. */
export function tempDir(): OsBytes {
	return variableOs(ofText("TMPDIR")) ?? toOsString(ofText("/tmp"));
}

export function splitPaths(unparsed: readonly number[]): SplitPaths {
	return new SplitPaths(toOsString(unparsed));
}

/** `env::join_paths`: each path `view` reads of the items of `paths`, after a separator but the
 * first, in a vector grown as pushes grow it; an error at the first path that holds a separator.
 * Each item is dropped once read, and the iterator, with what it has left, however it ends. */
export function joinPaths<T>(
	paths: Iter<T>,
	view: (item: T) => readonly number[],
	dropItem?: (item: T) => void,
): Result<OsBytes, JoinPathsError> {
	const joined = newOsString();
	try {
		let first = true;
		for (const item of paths) {
			const path = view(item);
			if (!first) push(joined, [SEPARATOR]);
			first = false;
			const holds = path.includes(SEPARATOR);
			if (!holds) push(joined, path);
			paths.release(item, dropItem);
			if (holds) return err(new JoinPathsError());
		}
		return ok(joined);
	} finally {
		paths.drop();
	}
}
