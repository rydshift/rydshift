// The worker of one thread of an island: an instance of the island over the memory every
// thread shares, which runs the thread and ends with it.

import { writeStderr } from "../io/io.ts";
import { flushStdout } from "../io/streams.ts";
import { workerScope } from "./scope.ts";
import { type SystemClient, threadClient } from "./system/client.ts";
import { type Request, aborted, spawnFromThread, start, streamsOf } from "./threads.ts";
import { wasiHost } from "./wasi.ts";

/** What `wasi-threads` has every module compiled for threads export, which runs a thread. */
const THREAD_START = "wasi_thread_start";

const scope = workerScope();

scope.onmessage = (event) => {
	const thread = start(event.data);
	const { shared, port } = thread;
	/** Ends the program as a process aborts, the spawner told where nothing ends it. */
	const abort = (): undefined => {
		flushStdout();
		const message: Request = { kind: "aborted" };
		port.postMessage(message);
		aborted();
		scope.close();
	};
	let client: SystemClient | undefined;
	const system = (): SystemClient | undefined => {
		if (shared.system !== undefined) client ??= threadClient(shared.system);
		return client;
	};
	const host = wasiHost(() => shared.memory, {
		memory: shared.memory,
		spawn: (argument) => spawnFromThread(shared, port, argument),
		spawned: true,
		streams: streamsOf(shared.control),
	}, system);
	try {
		const instance = new WebAssembly.Instance(shared.module, host.imports);
		const run = instance.exports[THREAD_START];
		if (typeof run !== "function") throw new Error(`the island exports no \`${THREAD_START}\``);
		run(thread.id, thread.argument);
	} catch (error) {
		// A trap is how a thread of the island aborts, after Rust said why: the program aborts
		// with it, as a process does. Anything else is the host's failure, said here.
		if (!(error instanceof WebAssembly.RuntimeError)) writeStderr(`${error instanceof Error ? (error.stack ?? error.message) : String(error)}\n`);
		abort();
		return;
	}
	if (host.failure !== undefined) {
		const cause = host.failure.cause;
		writeStderr(`rydshift: the host of a thread of the island failed: ${cause instanceof Error ? (cause.stack ?? cause.message) : String(cause)}\n`);
		abort();
		return;
	}
	flushStdout();
	const message: Request = { kind: "ended" };
	port.postMessage(message);
	scope.close();
};
