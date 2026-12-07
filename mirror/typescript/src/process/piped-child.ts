// The worker that runs a child whose standard input is a pipe, which Deno starts only
// asynchronously: the thread that asked waits on the header until each part is written.

import { workerScope } from "../island/scope.ts";
import {
	type DenoCommandOptions,
	type DenoStatus,
	END_LENGTH,
	isPipedRequest,
	MEASURED,
	type PipedEnd,
	type PipedRequest,
	STATE,
	STDERR_LENGTH,
	STDOUT_LENGTH,
	WRITTEN,
} from "./deno.ts";

interface Child {
	readonly stdin: WritableStream<Uint8Array>;
	readonly stdout: ReadableStream<Uint8Array>;
	readonly stderr: ReadableStream<Uint8Array>;
	readonly status: Promise<DenoStatus>;
}

declare const Deno: { Command: new (program: string, options: DenoCommandOptions) => { spawn(): Child } };

const scope = workerScope();
const EMPTY = new Uint8Array(0);

/** What the child wrote to `stream` where it is piped: a stream that is not piped throws when
 * it is read. */
async function read(piped: boolean, stream: () => ReadableStream<Uint8Array>): Promise<Uint8Array> {
	return piped ? new Uint8Array(await new Response(stream()).arrayBuffer()) : EMPTY;
}

async function run(asked: PipedRequest): Promise<[PipedEnd, Uint8Array, Uint8Array]> {
	try {
		const child = new Deno.Command(asked.program, asked.options).spawn();
		// Rust drops the pipe's writing end before it waits, so the child reads its end at once.
		await child.stdin.close();
		const [status, stdout, stderr] = await Promise.all([
			child.status,
			read(asked.options.stdout === "piped", () => child.stdout),
			read(asked.options.stderr === "piped", () => child.stderr),
		]);
		return [{ kind: "ended", code: status.code, signal: status.signal }, stdout, stderr];
	} catch (error) {
		const code = typeof error === "object" && error !== null && "code" in error && typeof error.code === "string"
			? error.code
			: undefined;
		return [{ kind: "failed", code, message: String(error) }, EMPTY, EMPTY];
	}
}

/** Writes each part into the buffer the waiting thread hands in once it knows their lengths. */
function hand(header: Int32Array, parts: readonly Uint8Array[]): undefined {
	scope.onmessage = (event: MessageEvent) => {
		const data: unknown = event.data;
		if (!(data instanceof SharedArrayBuffer)) throw new Error("the child's buffer is no shared buffer");
		const bytes = new Uint8Array(data);
		let offset = 0;
		for (const part of parts) {
			bytes.set(part, offset);
			offset += part.length;
		}
		Atomics.store(header, STATE, WRITTEN);
		Atomics.notify(header, STATE);
		scope.close();
	};
	Atomics.store(header, END_LENGTH, parts[0]?.length ?? 0);
	Atomics.store(header, STDOUT_LENGTH, parts[1]?.length ?? 0);
	Atomics.store(header, STDERR_LENGTH, parts[2]?.length ?? 0);
	Atomics.store(header, STATE, MEASURED);
	Atomics.notify(header, STATE);
}

scope.onmessage = (event: MessageEvent) => {
	const asked: unknown = event.data;
	if (!isPipedRequest(asked)) throw new Error("the child's worker was handed no command");
	void run(asked).then(([end, stdout, stderr]) => {
		hand(new Int32Array(asked.header), [new TextEncoder().encode(JSON.stringify(end)), stdout, stderr]);
	});
};
