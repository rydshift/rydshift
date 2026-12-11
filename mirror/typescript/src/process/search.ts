// Where `execvp` and `posix_spawnp` find a program named without a path, which neither Deno nor
// Node searches for as Rust does: the first file of the search path the process may run.

import { HOST_OS } from "../fs/host.ts";

interface Stats {
	isFile(): boolean;
}

interface Files {
	statSync(path: string): Stats;
	accessSync(path: string, mode: number): void;
	constants: { X_OK: number };
}

interface FilesProcess {
	getBuiltinModule?(name: "node:fs"): Files;
}

declare const process: FilesProcess | undefined;

/** The search path `execvp` and `posix_spawnp` take where `PATH` is not set: the C library's
 * `_CS_PATH` on Linux, `_PATH_DEFPATH` on Apple's systems. */
export const DEFAULT_PATH = HOST_OS === "darwin" ? "/usr/bin:/bin" : "/bin:/usr/bin";

/** What `execvp` goes on past to the next entry of its search path where `execve` fails with it;
 * `EACCES` too, which it names as its failure where no entry runs. */
const SEARCHED_PAST: ReadonlySet<string> = new Set(["ENOENT", "ENOTDIR", "ESTALE", "ENODEV", "ETIMEDOUT"]);

/** Why no program was found: the error `execvp` ends with, one the host met, or no file system. */
export type Unfound = { readonly code: "EACCES" | "ENOENT" } | { readonly error: unknown } | { readonly unsupported: true };

/** Where `execvp` finds `program` in `path`: the first file it may run, or why it found none,
 * `EACCES` where it met one it may not and `ENOENT` where it met none. A directory of the path
 * that is relative is taken from where the child starts. */
export function searched(program: string, path: string, cwd: string | undefined): string | Unfound {
	const files = typeof process === "undefined" ? undefined : process.getBuiltinModule?.("node:fs");
	if (files === undefined) return { unsupported: true };
	let refused = false;
	for (const directory of path.split(":")) {
		const relative = `${directory === "" ? "." : directory}/${program}`;
		const candidate = cwd === undefined || relative.startsWith("/") ? relative : `${cwd}/${relative}`;
		let failure: unknown;
		try {
			const stats = files.statSync(candidate);
			files.accessSync(candidate, files.constants.X_OK);
			if (stats.isFile()) return candidate;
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
		return { error: failure };
	}
	return { code: refused ? "EACCES" : "ENOENT" };
}
