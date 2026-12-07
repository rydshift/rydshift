// Running a command to its end, through Deno's `Command` or Node's `spawnSync`. Neither searches
// for a program as Rust does, so one named without a path is found here first, as Rust's
// `posix_spawnp` or `execvp` would find it, and fails with the error they end with.
// A browser runs no child, and fails each as Rust's `unsupported()` does.

import { environmentPairs } from "../env/env.ts";
import { hostError, unsupported } from "../env/host.ts";
import { HOST_OS } from "../fs/host.ts";
import { IoError } from "../io/error.ts";
import { defaultReadToEnd } from "../io/read/defaults.ts";
import { SliceRead } from "../io/read/readers.ts";
import { newOsString, type OsBytes } from "../path/os-str.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { capturedEnvironment, type Command } from "./command.ts";
import { type ExitStatus, SIGNALS } from "./exit-status.ts";
import type { Output } from "./output.ts";
import type { DenoCommandOptions, DenoOutput, DenoStdio } from "./deno.ts";
import { pipedRun } from "./piped.ts";
import type { Stdio } from "./stdio.ts";

declare const Deno: { Command: new (program: string, options: DenoCommandOptions) => { outputSync(): DenoOutput } } | undefined;

interface SpawnOptions {
	argv0?: string;
	cwd?: string;
	env: Record<string, string>;
	stdio: [Stdio, Stdio, Stdio];
	maxBuffer: number;
	input?: Uint8Array;
}

interface SpawnResult {
	readonly status: number | null;
	readonly signal: string | null;
	readonly stdout: Uint8Array | null;
	readonly stderr: Uint8Array | null;
	readonly error?: unknown;
}

interface Spawning {
	spawnSync(file: string, args: readonly string[], options: SpawnOptions): SpawnResult;
}

interface Stats {
	isFile(): boolean;
}

interface Files {
	statSync(path: string): Stats;
	accessSync(path: string, mode: number): void;
	constants: { X_OK: number };
}

interface Errors {
	constants: { errno: Readonly<Record<string, number>> };
}

interface SpawningProcess {
	env: Record<string, string | undefined>;
	getBuiltinModule?: {
		(name: "node:child_process"): Spawning;
		(name: "node:fs"): Files;
		(name: "node:os"): Errors;
	};
}

declare const process: SpawningProcess | undefined;

/** A child run to its end: its wait status, and what it wrote to each stream that was piped. */
interface Ran {
	readonly status: ExitStatus;
	readonly stdout: Uint8Array | null;
	readonly stderr: Uint8Array | null;
}

/** Names the host gives a signal beside the one Rust's table names it by. */
const ALIASES: Readonly<Record<string, string>> = { SIGIOT: "SIGABRT", SIGPOLL: "SIGIO", SIGUNUSED: "SIGSYS" };

/** The search path `execvp` and `posix_spawnp` take where `PATH` is not set: the C library's
 * `_CS_PATH` on Linux, `_PATH_DEFPATH` on Apple's systems. */
const DEFAULT_PATH = HOST_OS === "darwin" ? "/usr/bin:/bin" : "/bin:/usr/bin";

const ENOENT = 2;
const EACCES = 13;

/** What `execvp` goes on past to the next entry of its search path where `execve` fails with it;
 * `EACCES` too, which it names as its failure where no entry runs. */
const SEARCHED_PAST: ReadonlySet<string> = new Set(["ENOENT", "ENOTDIR", "ESTALE", "ENODEV", "ETIMEDOUT"]);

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

/** The `io::Error` of a failure to start the child: its error number, or the number of the
 * name Deno gives in its place. */
function spawnError(error: unknown): IoError {
	if (typeof error === "object" && error !== null && !("errno" in error) && "code" in error) {
		const errors = typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:os");
		const code = typeof error.code === "string" ? errors?.constants.errno[error.code] : undefined;
		if (code !== undefined) return hostError({ errno: code });
	}
	return hostError(error);
}

/** The wait status of a child that exited with `code`, or that the signal named ended. */
function waitStatus(code: number | null, signal: string | null): ExitStatus {
	if (signal !== null) {
		const name = ALIASES[signal] ?? signal;
		return SIGNALS.find(([, named]) => named === name)?.[0] ?? 0;
	}
	return ((code ?? 0) & 0xff) << 8;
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
interface Handed {
	readonly program: string;
	readonly args: string[];
	readonly env: Record<string, string>;
	readonly cwd: string | undefined;
	readonly streams: [Stdio, Stdio, Stdio];
	readonly search: string;
}

/** The program's own `PATH`, as `posix_spawnp` reads it in the parent. */
function ownPath(): string | undefined {
	const found = environmentPairs().find(([key]) => key.length === 4 && text(key) === "PATH");
	return found === undefined ? undefined : text(found[1]);
}

function handed(command: Command, fallback: Stdio, stdin: Stdio): Result<Handed, IoError> {
	const pairs = environment(command);
	if (command.sawNul) return err(sawNul());
	try {
		const [program, ...args] = command.argv.map(text);
		if (program === undefined) return err(sawNul());
		const env = hostEnvironment(pairs);
		// Rust runs `execvp` in the child where the command set or removed `PATH`, and
		// `posix_spawnp` in the parent otherwise.
		const search = (command.sawPath ? env.PATH : ownPath()) ?? DEFAULT_PATH;
		return ok({
			program,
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

function denoStdio(stdio: Stdio): DenoStdio {
	return stdio === "pipe" ? "piped" : stdio === "ignore" ? "null" : "inherit";
}

/** The command run by Deno's `Command`, handed the whole environment the child is given. Its
 * program is found here first, as Deno's search names no file it may not run: it is handed by
 * name, as Rust names it to the child, where Deno searches the same path, and found otherwise. */
function denoRun(running: NonNullable<typeof Deno>, given: Handed): Result<Ran, IoError> {
	let program = given.program;
	if (!program.includes("/")) {
		const found = searched(program, given.search, given.cwd);
		if (!found.ok) return found;
		const owner = typeof process === "undefined" ? undefined : process.env.PATH;
		if ((given.env.PATH ?? owner ?? DEFAULT_PATH) !== given.search) program = found.value;
	}
	const options: DenoCommandOptions = {
		args: given.args,
		clearEnv: true,
		env: given.env,
		stdin: denoStdio(given.streams[0]),
		stdout: denoStdio(given.streams[1]),
		stderr: denoStdio(given.streams[2]),
	};
	if (given.cwd !== undefined) options.cwd = given.cwd;
	// Deno refuses a piped standard input to a child it runs synchronously.
	if (options.stdin === "piped") {
		const piped = pipedRun(program, options);
		if (piped.end.kind === "failed") {
			const { code, message } = piped.end;
			return err(spawnError(code === undefined ? new Error(message) : { code, message }));
		}
		return ok({
			status: waitStatus(piped.end.code, piped.end.signal),
			stdout: given.streams[1] === "pipe" ? piped.stdout : null,
			stderr: given.streams[2] === "pipe" ? piped.stderr : null,
		});
	}
	let output: DenoOutput;
	try {
		output = new running.Command(program, options).outputSync();
	} catch (error) {
		return err(spawnError(error));
	}
	return ok({
		status: waitStatus(output.code, output.signal),
		stdout: given.streams[1] === "pipe" ? output.stdout : null,
		stderr: given.streams[2] === "pipe" ? output.stderr : null,
	});
}

/** Where `execvp` finds `program` in `path`: the first file it may run, or the error it ends
 * with, `EACCES` where it met one it may not and `ENOENT` where it met none. A directory of the
 * path that is relative is taken from where the child starts. */
function searched(program: string, path: string, cwd: string | undefined): Result<string, IoError> {
	const files = typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:fs");
	if (files === undefined) return err(unsupported());
	let refused = false;
	for (const directory of path.split(":")) {
		const relative = `${directory === "" ? "." : directory}/${program}`;
		const candidate = cwd === undefined || relative.startsWith("/") ? relative : `${cwd}/${relative}`;
		let failure: unknown;
		try {
			const stats = files.statSync(candidate);
			files.accessSync(candidate, files.constants.X_OK);
			if (stats.isFile()) return ok(candidate);
			// `execve` refuses what is not a regular file as it does a file it may not run.
			refused = true;
			continue;
		} catch (error) {
			failure = error;
		}
		const code = typeof failure === "object" && failure !== null && "code" in failure ? failure.code : undefined;
		if (code === "EACCES") {
			refused = true;
			continue;
		}
		if (typeof code === "string" && SEARCHED_PAST.has(code)) continue;
		return err(hostError(failure));
	}
	return err(hostError({ errno: refused ? EACCES : ENOENT }));
}

/** The command run by Node's `spawnSync`, its program found first where it is named without a
 * path, and handed as the first argument it was named by. */
function nodeRun(host: NonNullable<SpawningProcess["getBuiltinModule"]>, given: Handed): Result<Ran, IoError> {
	const options: SpawnOptions = {
		env: given.env,
		stdio: given.streams,
		// What the child writes is read whole, as Rust reads a pipe to its end.
		maxBuffer: Number.POSITIVE_INFINITY,
	};
	if (given.cwd !== undefined) options.cwd = given.cwd;
	// Nothing is written to a piped standard input: Rust closes it before it waits.
	if (given.streams[0] === "pipe") options.input = new Uint8Array(0);
	let file = given.program;
	if (!file.includes("/")) {
		const found = searched(file, given.search, given.cwd);
		if (!found.ok) return found;
		file = found.value;
		options.argv0 = given.program;
	}
	const result = host("node:child_process").spawnSync(file, given.args, options);
	if (result.error !== undefined) return err(spawnError(result.error));
	return ok({ status: waitStatus(result.status, result.signal), stdout: result.stdout, stderr: result.stderr });
}

/** The child run to its end with each stream it was not told otherwise of as `fallback`, and
 * standard input as `stdin` where it was not told of it. */
function run(command: Command, fallback: Stdio, stdin: Stdio): Result<Ran, IoError> {
	const given = handed(command, fallback, stdin);
	if (!given.ok) return given;
	if (typeof Deno !== "undefined") return denoRun(Deno, given.value);
	const host = typeof process === "undefined" ? undefined : process.getBuiltinModule;
	if (host === undefined) return err(unsupported());
	return nodeRun(host, given.value);
}

/** `status`: every stream inherited unless told otherwise, and the wait status. */
export function commandStatus(command: Command): Result<ExitStatus, IoError> {
	const ran = run(command, "inherit", "inherit");
	return ran.ok ? ok(ran.value.status) : ran;
}

/** What the child wrote to a pipe, in a vector grown as `read_to_end` grows it reading a pipe
 * that holds all of it; nothing where the stream was not piped. */
function written(data: Uint8Array | null): OsBytes {
	const bytes = newOsString();
	if (data === null) return bytes;
	// A read of bytes held in memory never fails.
	defaultReadToEnd(SliceRead, { v: Array.from(data) }, bytes);
	return bytes;
}

/** `output`: standard input empty and the others piped unless told otherwise, read to their end. */
export function commandOutput(command: Command): Result<Output, IoError> {
	const ran = run(command, "pipe", "ignore");
	if (!ran.ok) return ran;
	return ok({ status: ran.value.status, stdout: written(ran.value.stdout), stderr: written(ran.value.stderr) });
}
