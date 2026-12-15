// Running a command to its end, through Deno's `Command` or Node's `spawnSync`. Neither searches
// for a program as Rust does, so one named without a path is found here first, as Rust's
// `posix_spawnp` or `execvp` would find it, and fails with the error they end with.
// A browser runs no child, and fails each as Rust's `unsupported()` does.

import { hostError, unsupported } from "../env/host.ts";
import type { IoError } from "../io/error.ts";
import type { Result } from "../result/result.ts";
import { err, ok } from "../result/result.ts";
import { childWait, childWaitWithOutput, commandSpawn, dropChild, spawned } from "./child.ts";
import type { Command } from "./command.ts";
import { errorNumber } from "./descriptors.ts";
import { type ExitStatus, waitStatus } from "./exit-status.ts";
import { type Handed, handed } from "./handed.ts";
import { type Output, written } from "./output.ts";
import { exitAs } from "../io/io.ts";
import type { DenoCommandOptions, DenoOutput, DenoStdio } from "./deno.ts";
import { pipedRun } from "./piped.ts";
import { DEFAULT_PATH, searched } from "./search.ts";
import type { PlainStdio } from "./stdio.ts";

declare const Deno: { Command: new (program: string, options: DenoCommandOptions) => { outputSync(): DenoOutput } } | undefined;

interface SpawnOptions {
	argv0?: string;
	cwd?: string;
	env: Record<string, string>;
	stdio: Streams;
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

interface SpawningProcess {
	env: Record<string, string | undefined>;
	getBuiltinModule?: {
		(name: "node:child_process"): Spawning;
	};
}

declare const process: SpawningProcess | undefined;

/** A child run to its end: its wait status, and what it wrote to each stream that was piped. */
interface Ran {
	readonly status: ExitStatus;
	readonly stdout: Uint8Array | null;
	readonly stderr: Uint8Array | null;
}

/** The host's numbers of what `execvp` ends with, which Linux and Apple's systems share. */
const ENOENT = 2;
const EACCES = 13;

/** The `io::Error` of a failure to start the child: its error number, or the number of the
 * name Deno gives in its place. */
function spawnError(error: unknown): IoError {
	if (typeof error === "object" && error !== null && !("errno" in error) && "code" in error) {
		const code = typeof error.code === "string" ? errorNumber(error.code) : undefined;
		if (code !== undefined) return hostError({ errno: code });
	}
	return hostError(error);
}

function denoStdio(stdio: PlainStdio): DenoStdio {
	return stdio === "pipe" ? "piped" : stdio === "ignore" ? "null" : "inherit";
}

/** The command run by Deno's `Command`, handed the whole environment the child is given. Its
 * program is found here first, as Deno's search names no file it may not run: it is handed by
 * name, as Rust names it to the child, where Deno searches the same path, and found otherwise. */
function denoRun(running: NonNullable<typeof Deno>, given: Handed, streams: Streams): Result<Ran, IoError> {
	let program = given.program;
	if (!program.includes("/")) {
		const located = found(program, given.search, given.cwd);
		if (!located.ok) return located;
		const owner = typeof process === "undefined" ? undefined : process.env.PATH;
		if ((given.env.PATH ?? owner ?? DEFAULT_PATH) !== given.search) program = located.value;
	}
	const options: DenoCommandOptions = {
		args: given.args,
		clearEnv: true,
		env: given.env,
		stdin: denoStdio(streams[0]),
		stdout: denoStdio(streams[1]),
		stderr: denoStdio(streams[2]),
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
			stdout: streams[1] === "pipe" ? piped.stdout : null,
			stderr: streams[2] === "pipe" ? piped.stderr : null,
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
		stdout: streams[1] === "pipe" ? output.stdout : null,
		stderr: streams[2] === "pipe" ? output.stderr : null,
	});
}

/** Where `execvp` finds `program` in `path`, or the error it ends with. */
function found(program: string, path: string, cwd: string | undefined): Result<string, IoError> {
	const result = searched(program, path, cwd);
	if (typeof result === "string") return ok(result);
	if ("unsupported" in result) return err(unsupported());
	if ("code" in result) return err(hostError({ errno: result.code === "EACCES" ? EACCES : ENOENT }));
	return err(hostError(result.error));
}

/** The command run by Node's `spawnSync`, its program found first where it is named without a
 * path, and handed as the first argument it was named by. */
function nodeRun(host: NonNullable<SpawningProcess["getBuiltinModule"]>, given: Handed, streams: Streams): Result<Ran, IoError> {
	const options: SpawnOptions = {
		env: given.env,
		stdio: streams,
		// What the child writes is read whole, as Rust reads a pipe to its end.
		maxBuffer: Number.POSITIVE_INFINITY,
	};
	if (given.cwd !== undefined) options.cwd = given.cwd;
	// Nothing is written to a piped standard input: Rust closes it before it waits.
	if (streams[0] === "pipe") options.input = new Uint8Array(0);
	let file = given.program;
	if (!file.includes("/")) {
		const located = found(file, given.search, given.cwd);
		if (!located.ok) return located;
		file = located.value;
		options.argv0 = given.program;
	}
	const result = host("node:child_process").spawnSync(file, given.args, options);
	if (result.error !== undefined) return err(spawnError(result.error));
	return ok({ status: waitStatus(result.status, result.signal), stdout: result.stdout, stderr: result.stderr });
}

/** The child's streams, where the host hands each itself: none is of something the program holds,
 * and the child is given nothing only the worker gives. */
type Streams = [PlainStdio, PlainStdio, PlainStdio];

function plain(command: Command, streams: Handed["streams"]): Streams | undefined {
	if (command.asksWorker()) return undefined;
	const [stdin, stdout, stderr] = streams;
	if (typeof stdin !== "string" || typeof stdout !== "string" || typeof stderr !== "string") return undefined;
	return [stdin, stdout, stderr];
}

/** The child run to its end with each stream it was not told otherwise of as `fallback`, and
 * standard input as `stdin` where it was not told of it. */
function run(given: Handed, streams: Streams): Result<Ran, IoError> {
	if (typeof Deno !== "undefined") return denoRun(Deno, given, streams);
	const host = typeof process === "undefined" ? undefined : process.getBuiltinModule;
	if (host === undefined) return err(unsupported());
	return nodeRun(host, given, streams);
}

/** `status`: every stream inherited unless told otherwise, and the wait status. */
export function commandStatus(command: Command): Result<ExitStatus, IoError> {
	const given = handed(command, "inherit", "inherit");
	if (!given.ok) return given;
	const streams = plain(command, given.value.streams);
	if (streams === undefined) {
		const child = commandSpawn(command);
		if (!child.ok) return child;
		const status = childWait(child.value);
		dropChild(child.value);
		return status;
	}
	const ran = run(given.value, streams);
	return ran.ok ? ok(ran.value.status) : ran;
}

/**
 * `CommandExt::exec`: no host gives a program another's place, so the program runs as a child with
 * the streams of this one, which then ends as it did, what its standard output still held lost with
 * it. Gives back what kept the program from starting.
 */
export function commandExec(command: Command): IoError {
	const child = commandSpawn(command);
	if (!child.ok) return child.error;
	dropChild(child.value);
	const status = childWait(child.value);
	return status.ok ? exitAs(status.value) : status.error;
}

/** `output`: standard input empty and the others piped unless told otherwise, read to their end. */
export function commandOutput(command: Command): Result<Output, IoError> {
	const given = handed(command, "pipe", "ignore");
	if (!given.ok) return given;
	const streams = plain(command, given.value.streams);
	if (streams === undefined) {
		const child = spawned(command, "pipe", "ignore");
		return child.ok ? childWaitWithOutput(child.value) : child;
	}
	const ran = run(given.value, streams);
	if (!ran.ok) return ran;
	return ok({ status: ran.value.status, stdout: written(ran.value.stdout), stderr: written(ran.value.stderr) });
}
