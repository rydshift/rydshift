// What the process the program runs in gives `std::env`: under Deno and Node, the process's own
// arguments, environment and working directory; in a browser, which runs no process, those of a
// Unix process started with no arguments, an empty environment and no filesystem.

import { fromRawOsError, IoError, recordOsError } from "../io/error.ts";
import { ok } from "../result/result.ts";
import type { Result } from "../result/result.ts";

interface HostOs {
	userInfo(): { homedir: string };
	readonly constants: { readonly errno: Readonly<Record<string, number>> };
}

interface HostFs {
	realpathSync(path: string): string;
}

interface HostProcess {
	readonly ppid?: number;
	argv: string[];
	env: Record<string, string | undefined>;
	cwd(): string;
	chdir(directory: string): void;
	getuid?(): number;
	getgid?(): number;
	getBuiltinModule?(name: "node:os"): HostOs;
	getBuiltinModule?(name: "node:fs"): HostFs;
}

declare const process: HostProcess | undefined;

/** The host's process, where the program runs in one. */
export function hostProcess(): HostProcess | undefined {
	return typeof process === "undefined" ? undefined : process;
}

/** What a browser gives where Rust's `unsupported()` stands for a filesystem it has none of. */
export function unsupported(): IoError {
	return new IoError({ tag: "SimpleMessage", kind: "Unsupported", message: "operation not supported on this platform" });
}

/** `run_with_cstr`'s refusal of text that holds a NUL byte. */
export function interiorNul(): IoError {
	return new IoError({ tag: "SimpleMessage", kind: "InvalidInput", message: "file name contained an unexpected NUL byte" });
}

/** The `io::Error` of a failure the host reports by its error number, as Rust's
 * `last_os_error` reads `errno`. */
export function hostError(error: unknown): IoError {
	const number = hostErrno(error);
	if (number === undefined) throw error;
	const code = Math.abs(number);
	recordOsError(code);
	return fromRawOsError(code);
}

/** The error number of what the host threw: Node's `errno`, or the number of the error's name a
 * failure of Deno's own carries as its `code`. */
function hostErrno(error: unknown): number | undefined {
	if (typeof error !== "object" || error === null) return undefined;
	if ("errno" in error && typeof error.errno === "number") return error.errno;
	if (!("code" in error) || typeof error.code !== "string") return undefined;
	return hostProcess()?.getBuiltinModule?.("node:os").constants.errno[error.code];
}

/** `call`, which reaches the host, as an `io::Result`. */
export function hosted<T>(call: () => T): Result<T, IoError> {
	try {
		return ok(call());
	} catch (error) {
		return { ok: false, error: hostError(error) };
	}
}

/** The process's arguments, its program first. */
export function hostArguments(): string[] {
	return hostProcess()?.argv.slice(1) ?? [];
}

/** The process's environment, in its order, as the host holds it. */
export function hostEnvironment(): [string, string][] {
	const host = hostProcess();
	if (host === undefined) return [];
	const entries: [string, string][] = [];
	for (const [key, value] of Object.entries(host.env)) {
		if (value !== undefined) entries.push([key, value]);
	}
	return entries;
}

/** The user's home directory, by the account database, as `getpwuid_r` reads it. */
export function hostHome(): string | undefined {
	return hostProcess()?.getBuiltinModule?.("node:os").userInfo().homedir;
}

/** The program's own file, its links followed, as `current_exe` canonicalizes it. */
export function hostProgram(): Result<string, IoError> {
	const host = hostProcess();
	const program = host?.argv[1];
	const fs = host?.getBuiltinModule?.("node:fs");
	if (program === undefined || fs === undefined) return { ok: false, error: unsupported() };
	return hosted(() => fs.realpathSync(program));
}
