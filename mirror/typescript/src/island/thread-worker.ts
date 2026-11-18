// Starting the worker of one thread of an island, which the spawner does and, where there is a
// process, the program's thread does for the threads it spawns.

import { writeStderr } from "../io/io.ts";
import type { Start } from "./threads.ts";

/** Starts the worker that runs `start`'s thread; `failed` is called when the worker cannot run. */
export function startThread(start: Start, failed: () => undefined): undefined {
	const worker = new Worker(new URL("./thread.js", import.meta.url), { type: "module" });
	worker.onerror = (event) => {
		event.preventDefault();
		writeStderr(`rydshift: the worker of a thread of the island failed: ${event.message}\n`);
		failed();
	};
	worker.postMessage(start, [start.port]);
}
