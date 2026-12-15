// What a command hands the host to start a child: its text decoded, the environment the child is
// given and where its program is searched for, refused as Rust's `spawn` refuses it.

import { environmentPairs } from "../env/env.ts";
import { IoError } from "../io/error.ts";
import type { OsBytes } from "../path/os-str.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { capturedEnvironment, type Command } from "./command.ts";
import { DEFAULT_PATH } from "./search.ts";
import type { Stdio } from "./stdio.ts";

const UTF8 = new TextDecoder("utf-8", { fatal: true, ignoreBOM: true });

/** Text the host hands a child, which it takes only as UTF-8. */
class NotText extends Error {}

function text(bytes: readonly number[]): string {
	try {
		return UTF8.decode(Uint8Array.from(bytes));
	} catch (_invalid) {
		throw new NotText();
	}
}

/** `spawn`'s refusal of a command that was given text holding a NUL byte. */
function sawNul(): IoError {
	return new IoError({ tag: "SimpleMessage", kind: "InvalidInput", message: "nul byte found in provided data" });
}

/** What no host can hand a child: text that is not UTF-8, which it takes only as text. */
function notText(): IoError {
	return new IoError({
		tag: "SimpleMessage",
		kind: "InvalidInput",
		message: "the host hands a child process only text that is UTF-8",
	});
}

/** The environment the child is given: what `capture` makes of it where it changes, in the order
 * of its names, and the program's own otherwise. A pair that holds a NUL byte is noted as
 * `construct_envp` notes it. */
function environment(command: Command): readonly (readonly [OsBytes, OsBytes])[] {
	if (command.unchanged()) return environmentPairs();
	const captured = capturedEnvironment(command);
	if (captured.some(([key, value]) => key.includes(0) || value.includes(0))) command.sawNul = true;
	return captured;
}

function hostEnvironment(pairs: readonly (readonly [OsBytes, OsBytes])[]): Record<string, string> {
	const handed: Record<string, string> = {};
	for (const [key, value] of pairs) handed[text(key)] = text(value);
	return handed;
}

/** What a command hands the host, its text decoded, and the path its program is searched in
 * where it is named without one. */
export interface Handed {
	readonly program: string;
	/** What the program is told it is called. */
	readonly called: string;
	readonly args: string[];
	readonly env: Record<string, string>;
	readonly cwd: string | undefined;
	readonly streams: readonly [Stdio, Stdio, Stdio];
	readonly search: string;
}

/** The program's own `PATH`, as `posix_spawnp` reads it in the parent. */
function ownPath(): string | undefined {
	const found = environmentPairs().find(([key]) => key.length === 4 && text(key) === "PATH");
	return found === undefined ? undefined : text(found[1]);
}

/** What `command` hands the host, each stream it was not told of as `fallback`, and standard
 * input as `stdin`. */
export function handed(command: Command, fallback: Stdio, stdin: Stdio): Result<Handed, IoError> {
	const pairs = environment(command);
	if (command.sawNul) return err(sawNul());
	try {
		const program = text(command.program);
		const [called = program, ...args] = command.argv.map(text);
		const env = hostEnvironment(pairs);
		// Rust runs `execvp` in the child where the command cleared the environment or changed `PATH`, and
		// `posix_spawnp` in the parent otherwise.
		const search = (command.changedPath() ? env.PATH : ownPath()) ?? DEFAULT_PATH;
		return ok({
			program,
			called,
			args,
			env,
			cwd: command.cwd === undefined ? undefined : text(command.cwd),
			streams: [command.stdin ?? stdin, command.stdout ?? fallback, command.stderr ?? fallback],
			search,
		});
	} catch (error) {
		if (error instanceof NotText) return err(notText());
		throw error;
	}
}
