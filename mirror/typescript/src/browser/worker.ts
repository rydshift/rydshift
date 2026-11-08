// Workers that run a function of the program, with messages both ways. A message is the bytes
// of its value, written and read by the codec of its Rust type, and its buffer is transferred:
// what the other side reads is a copy, as Rust copies a value it sends.
import { panic } from "../lang/panic.ts";
import { finish, Reader, type Wire, Writer, written } from "../island/wire.ts";
import { entry } from "./boundary.ts";
import { isInstance } from "./exceptions.ts";
import type { DedicatedWorkerGlobalScope, MessageEvent, Worker } from "./globals.ts";
import { host } from "./host.js";

/** One side of a worker: where it posts its messages, and the codecs of what it sends and gets. */
class Side<Port, Sent, Received> {
	constructor(
		readonly port: Port,
		readonly sending: Wire<Sent>,
		readonly receiving: Wire<Received>,
	) {}
}

/** The page's side of a worker: the platform's `Worker`, sent `In` and sending `Out`. */
export class SpawnedWorker<In, Out> extends Side<Worker, In, Out> {}

/** The worker's own side: its global, sending `Out` and sent `In`. */
export class WorkerScope<In, Out> extends Side<DedicatedWorkerGlobalScope, Out, In> {}

/** The function that makes each function's worker, `new Worker(..)` of the module written for it. */
const workerModules = new WeakMap<object, () => object>();

/**
 * `run`, a function a worker can run, made a value: registered with what makes its worker, which
 * the place it became a value names, so a bundler finds its module.
 */
export function workerEntry<Run extends object>(run: Run, making: () => object): Run {
	workerModules.set(run, making);
	return run;
}

/**
 * A worker of `run`, a function value registered where it became one, made of the module
 * written for it, with the codecs of its messages.
 */
export function spawnWorker<In, Out>(run: object, sending: Wire<In>, receiving: Wire<Out>): SpawnedWorker<In, Out> {
	const making = workerModules.get(run);
	if (making === undefined) return panic("rydshift: a worker spawned with a function no module was written for");
	const worker = making();
	if (!isInstance(worker, "Worker")) return panic("`new Worker(..)` made no worker");
	return new SpawnedWorker(worker, sending, receiving);
}

/**
 * What a worker's module runs: `run` handed the worker's side, as an entry into the program,
 * in a dedicated worker's global scope.
 */
export function serveWorker<In, Out>(run: (scope: WorkerScope<In, Out>) => undefined, receiving: Wire<In>, sending: Wire<Out>): undefined {
	if (!isInstance(host, "DedicatedWorkerGlobalScope")) return panic("a worker's module runs in a dedicated worker");
	const global = host;
	entry(() => run(new WorkerScope(global, sending, receiving)));
}

/** Posts a copy of `message`, as its bytes, from one side to the other. */
export function postMessage<Port extends Worker | DedicatedWorkerGlobalScope, Sent, Received>(side: Side<Port, Sent, Received>, message: Sent): undefined {
	const writer = new Writer();
	side.sending.encode(writer, message);
	const bytes = written(writer).slice();
	side.port.postMessage(bytes, [bytes.buffer]);
}

/** The value a message event of the other side carries. */
export function receiveMessage<Port, Sent, Received>(side: Side<Port, Sent, Received>, event: MessageEvent): Received {
	const data: unknown = event.data;
	if (!(data instanceof Uint8Array)) return panic("a worker's message is not the bytes of a value");
	const reader = new Reader(data);
	const value = side.receiving.decode(reader);
	finish(reader);
	return value;
}

/** What a side's messages are dispatched at: the page's `Worker`, or the worker's global. */
export function messagePort<Port, Sent, Received>(side: Side<Port, Sent, Received>): Port {
	return side.port;
}

/** Stops a worker the page spawned. */
export function terminateWorker<In, Out>(worker: SpawnedWorker<In, Out>): undefined {
	worker.port.terminate();
}
