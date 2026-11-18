// The worker that starts the workers of an island's threads. It never waits, so a worker it
// starts runs whatever the thread that asked for it does next. Every thread asks it for threads
// of its own and tells it when it ends, through a port it holds.

import { startThread } from "./thread-worker.ts";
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

/** Hears what the thread at the other end of `port` asks. */
function adopt(port: MessagePort): undefined {
	port.onmessage = (event) => handle(request(event.data));
}

/** Starts the worker of the thread `id`, which runs from `argument`. */
function spawn(id: number, argument: bigint): undefined {
	if (running === undefined) throw new Error("the spawner of an island's threads was asked for a thread before it started");
	const channel = new MessageChannel();
	adopt(channel.port1);
	const start: Start = { shared: running.shared, id, argument, port: channel.port2 };
	startThread(start, relayAbort);
}

function handle(asked: Request): undefined {
	if (asked.kind === "start") {
		running = { shared: asked.shared, persistent: asked.persistent };
		tell({ kind: "ready" });
	} else if (asked.kind === "spawn") {
		spawn(asked.id, asked.argument);
	} else if (asked.kind === "adopt") {
		adopt(asked.port);
	} else if (asked.kind === "aborted") {
		relayAbort();
	} else if (running !== undefined && ended(running)) {
		scope.close();
	}
}

scope.onmessage = (event) => handle(request(event.data));
