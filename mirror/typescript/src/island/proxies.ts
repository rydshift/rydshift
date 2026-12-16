// The values of the program's that a generic island function holds through the proxies of its
// slots, each by its entry in a table of its instance, and the program's
// implementation of each method a proxy forwards (`docs/whitepaper/generic-islands.md`). The
// island calls a method, gives back a value it owned and lets go of one through the functions
// of the module `rydshift` it imports. A method or a drop that throws, as a panic does, is kept
// for the export's caller by a number: the island unwinds as the program's panic, and once the
// export returns the program throws what was kept.

import { abort, writeStderr } from "../io/io.ts";
import { RustPanic } from "../lang/panic.ts";
import { type Option, type Present, unwrapUnchecked } from "../option/option.ts";
import { bool, u64 } from "./codec.ts";
import type { Island } from "./island.ts";
import { buffer, bytes, place } from "./memory.ts";
import { HostProxies, Proxies, type ProxyMethod, ProxySlot, type SlotCopying } from "./proxy-slots.ts";
import { Reader, Writer, moved, written } from "./wire.ts";

/** What a call of a generic export of `island` hands its proxies, which forward `methods`. */
export function proxies(island: Island, methods: readonly ProxyMethod[]): Proxies {
	return new Proxies(island.instance.host.proxies, methods);
}

/** The holder of the values of the call's next slot. */
export function proxySlot<T, M>(
	proxies: Proxies,
	toReference: (get: () => T, set: (value: T) => undefined) => M,
	fromReference: (reference: M) => T,
	replace: ((reference: M, value: T) => T) | undefined,
	dropped?: (value: T) => undefined,
	copying?: SlotCopying<T>,
): ProxySlot<T, M> {
	const slot = new ProxySlot(proxies, toReference, fromReference, replace, dropped, copying);
	proxies.slots.push(slot);
	return slot;
}

/** Writes the entry of each slot's implementations, which the export reads first. */
export function proxyTypes(proxies: Proxies, writer: Writer): undefined {
	for (const slot of proxies.slots) slot.writeType(writer);
	return undefined;
}

/** Hands the island `value`, which it then owns. */
export function proxyOwned<T, M>(slot: ProxySlot<T, M>, writer: Writer, value: T): undefined {
	u64.encode(writer, slot.add({ kind: "owned", value }));
}

/** Lends the island `value` for the call. */
export function proxyShared<T, M>(slot: ProxySlot<T, M>, writer: Writer, value: T): undefined {
	u64.encode(writer, slot.add({ kind: "shared", value }));
}

/** Lends the island the mutable reference `reference` for the call. */
export function proxyMutable<T, M>(slot: ProxySlot<T, M>, writer: Writer, reference: M): undefined {
	u64.encode(writer, slot.add({ kind: "mutable", place: { reference, resident: undefined } }));
}

/**
 * Answers a reference the program's method gave to a value of `slot`: that it is the receiver
 * `receiver`, which only a value held by reference can be told to be, or else the value, lent to
 * the island for the call.
 */
export function proxyReferenced<T, M>(slot: ProxySlot<T, M>, writer: Writer, answer: T, receiver: T | undefined): undefined {
	const held = (typeof answer === "object" && answer !== null) || typeof answer === "function";
	const same = held && receiver !== undefined && answer === receiver;
	bool.encode(writer, same);
	if (!same) proxyShared(slot, writer, answer);
	return undefined;
}

/** Answers a mutable reference the program's method gave to a value of `slot`, as `proxyReferenced` does. */
export function proxyReferencedMutable<T, M>(slot: ProxySlot<T, M>, writer: Writer, answer: M, receiver: M | undefined): undefined {
	const same = receiver !== undefined && answer === receiver;
	bool.encode(writer, same);
	if (!same) proxyMutable(slot, writer, answer);
	return undefined;
}

/** Answers an option a proxied method gave: whether it holds a value, then the value as `write` writes it. */
export function proxyOptional<T>(writer: Writer, answer: Option<T>, write: (value: Present<T>) => undefined): undefined {
	bool.encode(writer, answer !== null);
	if (answer !== null) write(unwrapUnchecked<T>(answer));
	return undefined;
}

/** The entry `at` names: itself, or the next the island wrote. */
function entryAt(at: bigint | Reader): bigint {
	return typeof at === "bigint" ? at : u64.decode(at);
}

/** The value at the entry `at` names, which the island gives back: it holds it no longer. */
export function proxyMoved<T, M>(slot: ProxySlot<T, M>, at: bigint | Reader): T {
	return slot.take(entryAt(at));
}

/** A shared reference to the value at the entry `at` names, which is the value. */
export function proxyRead<T, M>(slot: ProxySlot<T, M>, at: bigint | Reader): T {
	return slot.read(entryAt(at));
}

/** A mutable reference to the value at the entry `at` names. */
export function proxyChanged<T, M>(slot: ProxySlot<T, M>, at: bigint | Reader): M {
	const entry = entryAt(at);
	const held = slot.found(entry);
	switch (held.kind) {
		case "owned":
		case "copied":
			return slot.reference(held);
		case "mutable":
			return held.place.reference;
		case "shared":
		case "type":
			throw new Error(`the island changed the value of the program's at the entry ${entry}, which it only reads`);
	}
}

/** Keeps what `write` writes, which a method of the program's left of what the island lent it to change, for the island to read. */
export function proxyLeft(proxies: Proxies, write: (writer: Writer) => void): undefined {
	const writer = new Writer();
	moved(writer, () => write(writer));
	proxies.table.left = written(writer);
	return undefined;
}

/** Ends the call `proxies` was made for: the island holds what it borrowed no longer. */
export function proxiesEnd(proxies: Proxies): undefined {
	for (const entry of proxies.lent) proxies.table.entries.get(entry)?.holder.end(entry);
	proxies.lent.length = 0;
	// A place ends with its call, whatever became of the entry it was lent at.
	for (const at of proxies.places) proxies.table.places.get(at)?.closePlace(at);
	proxies.places.length = 0;
	return undefined;
}

const encoder = new TextEncoder();

/** What the program threw, as the island reports a panic's message. */
function thrownMessage(error: unknown): string {
	return error instanceof RustPanic || error instanceof Error ? error.message : String(error);
}

/** What the program threw in the method or drop that panicked by `number`, which it throws again. */
export function thrownBy(table: HostProxies, number: bigint): unknown {
	if (!table.thrown.has(number)) return new Error(`the island unwound through a panic of the program's numbered ${number}, which it never threw`);
	const error = table.thrown.get(number);
	table.thrown.delete(number);
	return error;
}

/**
 * Keeps what `body` writes as the answer and gives its length. Where it threw, what it threw is
 * kept by a number written at `panicked`, and the answer is its message.
 */
function answering(table: HostProxies, memory: () => WebAssembly.Memory, spawned: boolean, panicked: bigint, body: () => Uint8Array): bigint {
	try {
		if (spawned) {
			// The program's values are its thread's, and a thread the island spawned is another.
			writeStderr("rydshift: a value of the program's that a generic island function holds is reached only from the program's thread, and a thread the island spawned reached one, so it aborts\n");
			abort();
		}
		table.answer = body();
	} catch (error) {
		const number = table.nextThrown;
		table.nextThrown += 1n;
		table.thrown.set(number, error);
		new DataView(buffer(memory(), place(panicked) + 8)).setBigUint64(place(panicked), number, true);
		table.answer = encoder.encode(thrownMessage(error));
	}
	return BigInt(table.answer.length);
}

/** The functions of the module `rydshift` an island calls the program's methods through. */
export function proxyImports(table: HostProxies, memory: () => WebAssembly.Memory, spawned: boolean): WebAssembly.ModuleImports {
	return {
		/** Calls method `method` of the value at `entry` with the `length` bytes at `input`, and gives the length of its answer. */
		proxy_call: (entry: bigint, method: number, input: bigint, length: bigint, panicked: bigint): bigint => answering(table, memory, spawned, panicked, () => {
			table.left = new Uint8Array();
			const held = table.entries.get(entry);
			if (held === undefined) throw new Error(`the island holds no value of the program's by the entry ${entry}`);
			const forwarded = held.proxies.methods[method];
			if (forwarded === undefined) throw new Error(`the island called the method ${method} of proxies that forward ${held.proxies.methods.length}`);
			const output = new Writer();
			forwarded(entry, new Reader(bytes(memory(), place(input), place(length)).slice()), output);
			return written(output);
		}),
		/** Writes the answer of the last call at `into`, where the island made room for it. */
		proxy_answer: (into: bigint): undefined => {
			const at = place(into);
			new Uint8Array(buffer(memory(), at + table.answer.length), at, table.answer.length).set(table.answer);
			table.answer = new Uint8Array();
			return undefined;
		},
		/** Writes what the last call left of what it was lent to change at `into`, where the island made `room` for it, and gives its length. */
		proxy_left: (into: bigint, room: bigint): bigint => {
			const { left } = table;
			if (room === BigInt(left.length) && left.length > 0) {
				const at = place(into);
				new Uint8Array(buffer(memory(), at + left.length), at, left.length).set(left);
				table.left = new Uint8Array();
			}
			return BigInt(left.length);
		},
		/**
		 * Holds the value at `entry` by the slot whose implementations' entry is `types` too, of
		 * another call, and gives its entry there: none where the host holds neither.
		 */
		proxy_rehome: (entry: bigint, types: bigint, given: number): bigint => {
			const from = table.entries.get(entry);
			const to = table.entries.get(types);
			if (from === undefined || to === undefined) return 0n;
			return to.holder.rehome(from.holder, entry, from.proxies, given === 1);
		},
		/** A new entry of a copy of the value at `entry`, for the island to change alone. */
		proxy_copy: (entry: bigint): bigint => {
			const held = table.entries.get(entry);
			if (held === undefined) throw new Error(`the island copied no value of the program's by the entry ${entry}`);
			return held.holder.copy(entry);
		},
		/** Puts the value at `value` in the place the program lent at `at`, which the island's code put it in. */
		proxy_put: (at: bigint, value: bigint): undefined => {
			const holder = table.places.get(at);
			if (holder === undefined) throw new Error(`the island put a value of the program's in the place ${at}, which the program never lent it`);
			return holder.put(at, value);
		},
		/** Keeps the entry of a slot's implementations at `types` past the end of its call. */
		proxy_retain: (types: bigint): undefined => table.entries.get(types)?.holder.retain(types),
		/**
		 * Holds each value the program hands the slot whose implementations' entry is `types` in
		 * the slot whose entry is `onto`, of another call: 1, or 0 where the host holds neither.
		 */
		proxy_alias: (types: bigint, onto: bigint): bigint => {
			const from = table.entries.get(types);
			const to = table.entries.get(onto);
			if (from === undefined || to === undefined) return 0n;
			return from.holder.alias(to.holder) ? 1n : 0n;
		},
		/** Lets go of the value at `entry`, which the island owned: the program drops it, answering as `proxy_call` does. */
		proxy_release: (entry: bigint, panicked: bigint): bigint => answering(table, memory, spawned, panicked, () => {
			const held = table.entries.get(entry);
			if (held === undefined) throw new Error(`the island let go of no value of the program's by the entry ${entry}`);
			held.holder.release(entry);
			return new Uint8Array();
		}),
	};
}
