// What the runtime uses of Deno's `Command`, which runs a child as Rust's `Command` does.

export interface DenoStatus {
	readonly code: number;
	readonly signal: string | null;
}

export interface DenoOutput extends DenoStatus {
	readonly stdout: Uint8Array;
	readonly stderr: Uint8Array;
}

export type DenoStdio = "inherit" | "piped" | "null";

export interface DenoCommandOptions {
	args: string[];
	cwd?: string;
	clearEnv: boolean;
	env: Record<string, string>;
	stdin: DenoStdio;
	stdout: DenoStdio;
	stderr: DenoStdio;
}

/** A child run with its standard input a pipe: how it ended, or why it did not start. */
export type PipedEnd =
	| { readonly kind: "ended"; readonly code: number; readonly signal: string | null }
	| { readonly kind: "failed"; readonly code: string | undefined; readonly message: string };

/** The header the two sides share: where the exchange is, and the length of each part. */
export const STATE = 0;
export const END_LENGTH = 1;
export const STDOUT_LENGTH = 2;
export const STDERR_LENGTH = 3;
export const HEADER_FIELDS = 4;

/** The exchange's states: asked, each part measured, every part written. */
export const ASKED = 0;
export const MEASURED = 1;
export const WRITTEN = 2;

/** What the worker is first handed: the command, and the header. */
export interface PipedRequest {
	readonly program: string;
	readonly options: DenoCommandOptions;
	readonly header: SharedArrayBuffer;
}

function isRecord(value: unknown): value is Record<string, unknown> {
	return typeof value === "object" && value !== null;
}

const STDIOS: readonly unknown[] = ["inherit", "piped", "null"];

function isStdio(value: unknown): value is DenoStdio {
	return STDIOS.includes(value);
}

function isOptions(value: unknown): value is DenoCommandOptions {
	return isRecord(value)
		&& Array.isArray(value.args) && value.args.every((argument) => typeof argument === "string")
		&& (value.cwd === undefined || typeof value.cwd === "string")
		&& typeof value.clearEnv === "boolean"
		&& isRecord(value.env) && Object.values(value.env).every((entry) => typeof entry === "string")
		&& isStdio(value.stdin) && isStdio(value.stdout) && isStdio(value.stderr);
}

export function isPipedRequest(value: unknown): value is PipedRequest {
	return isRecord(value) && typeof value.program === "string" && isOptions(value.options)
		&& value.header instanceof SharedArrayBuffer;
}

export function isPipedEnd(value: unknown): value is PipedEnd {
	if (!isRecord(value)) return false;
	if (value.kind === "ended") {
		return typeof value.code === "number" && (value.signal === null || typeof value.signal === "string");
	}
	return value.kind === "failed" && (value.code === undefined || typeof value.code === "string")
		&& typeof value.message === "string";
}
