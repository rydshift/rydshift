// A child whose standard input is a pipe, run to its end under Deno: its `Command` starts one
// only asynchronously, so a worker runs it while this thread waits.

import {
	ASKED,
	type DenoCommandOptions,
	END_LENGTH,
	HEADER_FIELDS,
	isPipedEnd,
	MEASURED,
	type PipedEnd,
	type PipedRequest,
	STATE,
	STDERR_LENGTH,
	STDOUT_LENGTH,
} from "./deno.ts";

/** How the child ended, and what it wrote to each stream. */
export interface PipedRun {
	readonly end: PipedEnd;
	readonly stdout: Uint8Array;
	readonly stderr: Uint8Array;
}

function waitPast(header: Int32Array, state: number): undefined {
	while (Atomics.load(header, STATE) === state) Atomics.wait(header, STATE, state);
}

export function pipedRun(program: string, options: DenoCommandOptions): PipedRun {
	const shared = new SharedArrayBuffer(Int32Array.BYTES_PER_ELEMENT * HEADER_FIELDS);
	const header = new Int32Array(shared);
	// A process starts a worker whatever its maker does next, so this thread may wait on it.
	const worker = new Worker(new URL("./piped-child.js", import.meta.url), { type: "module" });
	const request: PipedRequest = { program, options, header: shared };
	worker.postMessage(request);
	waitPast(header, ASKED);
	const endLength = Atomics.load(header, END_LENGTH);
	const stdoutLength = Atomics.load(header, STDOUT_LENGTH);
	const data = new SharedArrayBuffer(endLength + stdoutLength + Atomics.load(header, STDERR_LENGTH));
	worker.postMessage(data);
	waitPast(header, MEASURED);
	worker.terminate();
	// A copy is held by no other thread, which is what text is decoded from.
	const bytes = new Uint8Array(data).slice();
	const end: unknown = JSON.parse(new TextDecoder().decode(bytes.subarray(0, endLength)));
	if (!isPipedEnd(end)) throw new Error("the child's worker told no end");
	return {
		end,
		stdout: bytes.subarray(endLength, endLength + stdoutLength),
		stderr: bytes.subarray(endLength + stdoutLength),
	};
}
