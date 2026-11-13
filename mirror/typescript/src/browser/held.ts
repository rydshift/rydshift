// The messages that reach a worker before the program listens for them. A worker's module
// imports this before anything else: a message dispatched while a later import awaits, as an
// island loads, finds no listener and is lost, so each is held until the program's listeners
// are added, then dispatched again in the order it came.
import { panic } from "../lang/panic.ts";
import { isInstance } from "./exceptions.ts";
import type { MessageEvent } from "./globals.ts";
import { host } from "./host.js";

const held: MessageEvent[] = [];

function hold(event: unknown): undefined {
	if (isInstance(event, "MessageEvent")) held.push(event);
}

let holding = false;
if (isInstance(host, "DedicatedWorkerGlobalScope")) {
	host.addEventListener("message", hold);
	holding = true;
}

/** Stops holding, and dispatches again what was held: once the program listens. */
export function releaseHeld(): undefined {
	if (!holding || !isInstance(host, "DedicatedWorkerGlobalScope")) return;
	host.removeEventListener("message", hold);
	holding = false;
	const made = host.MessageEvent;
	if (made === undefined) return panic("a dedicated worker has no `MessageEvent` to dispatch its held messages as");
	for (const event of held.splice(0)) {
		host.dispatchEvent(new made("message", { data: event.data, ports: event.ports }));
	}
}
