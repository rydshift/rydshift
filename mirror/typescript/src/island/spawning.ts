// The spawner of an island's threads, as the program's thread starts it, and where there is a
// process the workers of the threads the program's thread spawns. Only the program's side
// imports this: a thread's worker that did would be a worker that starts the spawner, which
// starts it, which no bundler follows.

import { startThread } from "./thread-worker.ts";
import { AGAIN, aborted, CLOSED, LIVE, nextId, report, type Request, type Shared, type Start } from "./threads.ts";

/** The spawner as the program's thread holds it, which starts it. */
export class Spawner {
	worker: Worker | undefined = undefined;

	constructor(
		readonly shared: Shared,
		/** Whether it runs as long as the program does: on a page, nothing else can start it. */
		readonly persistent: boolean,
	) {}
}

/** Starts the spawner's worker, which calls `ready` once it runs. */
function launch(spawner: Spawner, ready: () => void): undefined {
	const worker = new Worker(new URL("./spawner.js", import.meta.url), { type: "module" });
	spawner.worker = worker;
	worker.onmessage = (event) => {
		const told = report(event.data);
		if (told.kind === "ready") ready();
		else aborted();
	};
	const message: Request = { kind: "start", shared: spawner.shared, persistent: spawner.persistent };
	worker.postMessage(message);
}

/**
 * The spawner of a page's island, running before anything is asked of the island: a thread of
 * the page may wait from then on, and a worker it starts then never would.
 */
export async function persistentSpawner(shared: Shared): Promise<Spawner> {
	const spawner = new Spawner(shared, true);
	Atomics.store(shared.control, LIVE, 0);
	await new Promise<void>((resolve) => launch(spawner, resolve));
	return spawner;
}

/** Starts a thread at `argument` for the program's own thread, and gives its id. */
export function spawnFromProgram(spawner: Spawner, argument: bigint): number {
	const id = nextId(spawner.shared.control);
	if (id === undefined) return -AGAIN;
	for (;;) {
		const live = Atomics.load(spawner.shared.control, LIVE);
		if (live === CLOSED) {
			// The last spawner closed once every thread had ended. A process starts its workers
			// whatever its thread does next, so the program's thread starts the next one.
			if (Atomics.compareExchange(spawner.shared.control, LIVE, CLOSED, 1) !== CLOSED) continue;
			launch(spawner, () => undefined);
			break;
		}
		if (Atomics.compareExchange(spawner.shared.control, LIVE, live, live + 1) === live) break;
	}
	if (spawner.persistent) {
		const message: Request = { kind: "spawn", id, argument };
		spawner.worker?.postMessage(message);
		return id;
	}
	// A process starts a worker whatever its maker does next, so the thread's worker is started
	// here, not by the spawner: a worker a worker starts can take far longer to begin. The spawner
	// hears the thread, which asks it for threads of its own and tells it when it ends.
	const channel = new MessageChannel();
	const adopt: Request = { kind: "adopt", port: channel.port1 };
	spawner.worker?.postMessage(adopt, [channel.port1]);
	const start: Start = { shared: spawner.shared, id, argument, port: channel.port2 };
	startThread(start, aborted);
	return id;
}

