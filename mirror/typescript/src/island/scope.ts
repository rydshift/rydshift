// The global of a worker the runtime starts for an island's threads.

/** What a worker's global has that the runtime's workers use. */
export interface WorkerScope {
	postMessage(message: unknown): void;
	onmessage: ((event: MessageEvent) => void) | null;
	close(): void;
}

function isWorkerScope(scope: object): scope is WorkerScope {
	return "postMessage" in scope && typeof scope.postMessage === "function"
		&& "close" in scope && typeof scope.close === "function"
		&& "onmessage" in scope;
}

/** The global of the worker this module runs in. */
export function workerScope(): WorkerScope {
	const scope: object = globalThis;
	if (!isWorkerScope(scope)) throw new Error("a module of an island's threads runs in a worker");
	return scope;
}
