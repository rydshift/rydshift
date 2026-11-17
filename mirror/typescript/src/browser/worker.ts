// Workers that run a function of the program, with messages both ways. A message is the bytes
// of its value, written and read by the codec of its Rust type, and its buffer is transferred:
// what the other side reads is a copy, as Rust copies a value it sends.
import { panic } from "../lang/panic.ts";
import { finish, Reader, type Wire, Writer, written } from "../island/wire.ts";
import { entry } from "./boundary.ts";
import { isInstance } from "./exceptions.ts";
import { releaseHeld } from "./held.ts";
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
 * The key of an instance of a generic function: the identities of its type arguments, then its
 * const arguments' values, each written so that equal values are equal text.
 */
export function instanceKey(identities: readonly string[], consts: readonly unknown[]): string {
	return `${identities.join(",")}|${consts.map(keyText).join(",")}`;
}

/** `value`, a const argument, as text equal values share: a scalar, or a struct, enum, tuple or array of them. */
function keyText(value: unknown): string {
	if (typeof value === "bigint" || typeof value === "number" || typeof value === "boolean") return String(value);
	if (typeof value === "string") return JSON.stringify(value);
	if (value === null || value === undefined) return String(value);
	if (Array.isArray(value)) return `[${value.map(keyText).join(",")}]`;
	if (typeof value === "object") {
		const fields = Object.entries(value).sort(([left], [right]) => (left < right ? -1 : left > right ? 1 : 0));
		return `{${fields.map(([name, field]) => `${JSON.stringify(name)}:${keyText(field)}`).join(",")}}`;
	}
	return panic("a const argument is no value a key is written of");
}

/** What of `choices` the instance `key` names: each place written for each instance has one per instance rustc makes. */
function chosen<T>(key: string, choices: readonly (readonly [string, T])[]): T {
	for (const [instance, choice] of choices) {
		if (instance === key) return choice;
	}
	return panic("rydshift: a worker's place runs at an instance of its function no crate of the program made");
}

/**
 * `run`, a function made a value at a place written for each instance of the generic function
 * around it, registered with the module of the instance `key` names.
 */
export function chosenWorkerEntry<Run extends object>(run: Run, key: string, instances: readonly (readonly [string, () => object])[]): Run {
	return workerEntry(run, chosen(key, instances));
}

/**
 * A worker of `run`, a function value registered where it became one, made of the module
 * written for it, with the codecs of its messages.
 */
// What a message is decoded as decides its type: a codec may encode a wider one, as an array's
// encodes any slice of its length.
export function spawnWorker<In, Out>(run: object, sending: Wire<In, NoInfer<In>>, receiving: Wire<Out, NoInfer<Out>>): SpawnedWorker<In, Out> {
	const making = workerModules.get(run);
	if (making === undefined) return panic("rydshift: a worker spawned with a function no module was written for");
	const worker = making();
	if (!isInstance(worker, "Worker")) return panic("`new Worker(..)` made no worker");
	return new SpawnedWorker(worker, sending, receiving);
}

/**
 * What a worker's module runs: `run` handed the worker's side, as an entry into the program,
 * in a dedicated worker's global scope, then the messages that came before it listened.
 */
export function serveWorker<In, Out>(run: (scope: WorkerScope<In, Out>) => undefined, receiving: Wire<In, NoInfer<In>>, sending: Wire<Out, NoInfer<Out>>): undefined {
	if (!isInstance(host, "DedicatedWorkerGlobalScope")) return panic("a worker's module runs in a dedicated worker");
	const global = host;
	entry(() => run(new WorkerScope(global, sending, receiving)));
	releaseHeld();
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
