// The worker that starts the workers of an island's threads. It never waits, so a worker it
// starts runs whatever the thread that asked for it does next.

import { writeStderr } from "../io/io.ts";
import { workerScope } from "./scope.ts";
import { type Report, type Request, type Shared, type Start, aborted, ended, request } from "./threads.ts";

const scope = workerScope();
let running: { shared: Shared; persistent: boolean } | undefined;

function tell(message: Report): undefined {
	scope.postMessage(message);
}

/** The program aborted: on a page, where nothing ends it, whoever started this is told. */
function relayAbort(): undefined {
	tell({ kind: "aborted" });
	aborted();
}

/** Starts the worker of the thread `id`, which runs from `argument`. */
function spawn(id: number, argument: bigint): undefined {
	if (running === undefined) throw new Error("the spawner of an island's threads was asked for a thread before it started");
	const worker = new Worker(new URL("./thread.js", import.meta.url), { type: "module" });
	worker.onerror = (event) => {
		event.preventDefault();
		writeStderr(`rydshift: the worker of a thread of the island failed: ${event.message}\n`);
		relayAbort();
	};
	const channel = new MessageChannel();
	channel.port1.onmessage = (event) => handle(request(event.data));
	const start: Start = { shared: running.shared, id, argument, port: channel.port2 };
	worker.postMessage(start, [channel.port2]);
}

function handle(asked: Request): undefined {
	if (asked.kind === "start") {
		running = { shared: asked.shared, persistent: asked.persistent };
		tell({ kind: "ready" });
	} else if (asked.kind === "spawn") {
		spawn(asked.id, asked.argument);
	} else if (asked.kind === "aborted") {
		relayAbort();
	} else if (running !== undefined && ended(running)) {
		scope.close();
	}
}

scope.onmessage = (event) => handle(request(event.data));
