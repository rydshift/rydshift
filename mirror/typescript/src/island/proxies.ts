// The values of the program's that a generic island function holds through the proxies of its
// slots, each by its entry in a table of its instance, and the program's
// implementation of each method a proxy forwards (`docs/whitepaper/generic-islands.md`). The
// island calls a method, gives back a value it owned and lets go of one through the functions
// of the module `rydshift` it imports. A method or a drop that throws, as a panic does, is kept
// for the export's caller by a number: the island unwinds as the program's panic, and once the
// export returns the program throws what was kept.

import { abort, writeStderr } from "../io/io.ts";
import { RustPanic } from "../lang/panic.ts";
import { bool, u64 } from "./codec.ts";
import type { Island } from "./island.ts";
import { buffer, bytes, place } from "./memory.ts";
import { Reader, type Wire, Writer, written } from "./wire.ts";

/**
 * A method a proxy forwards: it reads its arguments from `input`, the value it is called on
 * aside, calls the program's implementation, and writes what that gives to `output`. `receiver`
 * is the entry of the value it is called on, or of the slot's implementations where it
 * has none.
 */
export type ProxyMethod = (receiver: bigint, input: Reader, output: Writer) => undefined;

/** What the table knows of a slot's values, whatever their type. */
interface Holder {
	/** Holds the value another slot holds at `entry`, as `ProxySlot.rehome` does. */
	rehome(from: Holder, entry: bigint, lentTo: Proxies): bigint;
	/** Keeps the entry of the slot's implementations at `entry` past the end of its call. */
	retain(entry: bigint): undefined;
	/** Holds each value it is handed from here on in `onto`, as `ProxySlot.alias` does: whether `onto` holds values of its type. */
	alias(onto: Holder): boolean;
	/** How the slot holds the value at `entry`, if it holds one there. */
	heldAt(entry: bigint): unknown;
	/** Lets go of the value at `entry`, which the program drops where the island owned it. */
	release(entry: bigint): undefined;
	/** Forgets the value at `entry`, which the island borrowed for a call that ended. */
	forget(entry: bigint): undefined;
	/** Writes the entry of the slot's implementations, which a method with no receiver is called by. */
	writeType(writer: Writer): undefined;
}

/** A value the island holds: by entry, the holder of its slot, and the call it came with. */
interface Entry {
	readonly holder: Holder;
	readonly proxies: Proxies;
}

/** The entries of the values one instance holds, and what its last call of the program answered. */
export class HostProxies {
	readonly entries = new Map<bigint, Entry>();
	next = 1n;
	/** What the program threw in a method or a drop, kept by number until the export it ran in returns. */
	readonly thrown = new Map<bigint, unknown>();
	nextThrown = 1n;
	answer: Uint8Array = new Uint8Array();
}

/** What a call of a generic export hands its proxies: the program's methods and its slots' holders. */
export class Proxies {
	readonly slots: Holder[] = [];
	/** The entries the island only borrows, which end with the call. */
	readonly lent: bigint[] = [];

	constructor(
		readonly table: HostProxies,
		readonly methods: readonly ProxyMethod[],
	) {}
}

/** How the island holds a value of a slot, `M` being how generated code holds a mutable reference to one. */
type Held<T, M> =
	| { readonly kind: "owned" | "shared"; value: T }
	| { readonly kind: "mutable"; readonly reference: M }
	| { readonly kind: "type" };

/** Whether `held` is how a slot holds a value, which is of the slot's type wherever the island's types put it in two. */
function isHeld<T, M>(held: unknown): held is Held<T, M> {
	if (typeof held !== "object" || held === null || !("kind" in held)) return false;
	switch (held.kind) {
		case "owned":
		case "shared":
			return "value" in held;
		case "mutable":
			return "reference" in held;
		case "type":
			return true;
		default:
			return false;
	}
}

/** The values of one slot of a generic export the island holds. */
export class ProxySlot<T, M> implements Holder {
	readonly held = new Map<bigint, Held<T, M>>();
	/** The slot of another call that holds each value this one is handed, as `alias` makes it. */
	aliased: ProxySlot<T, M> | undefined = undefined;
	/** How a value of the slot inside another crosses: given up to the program, or kept by it. */
	readonly moving: Wire<T> = {
		encode: (writer, value) => proxyOwned(this, writer, value),
		decode: (reader) => proxyMoved(this, reader),
	};
	/** How a value of the slot inside another the island lends crosses: read where it is held. */
	readonly reading: Wire<T> = {
		encode: (writer, value) => proxyShared(this, writer, value),
		decode: (reader) => proxyRead(this, reader),
	};

	constructor(
		readonly proxies: Proxies,
		/** A mutable reference to the place `get` reads and `set` writes. */
		readonly toReference: (get: () => T, set: (value: T) => undefined) => M,
		/** What a mutable reference refers to. */
		readonly fromReference: (reference: M) => T,
		readonly dropped: ((value: T) => undefined) | undefined,
	) {}

	add(held: Held<T, M>): bigint {
		return this.addLent(held, this.proxies);
	}

	/** Adds `held`, which ends with the call of `lentTo` where the island only borrows it. */
	addLent(held: Held<T, M>, lentTo: Proxies): bigint {
		if (this.aliased !== undefined) return this.aliased.addLent(held, lentTo);
		return this.addOwn(held, lentTo);
	}

	/** Adds `held` to this slot itself, whatever it is aliased to. */
	addOwn(held: Held<T, M>, lentTo: Proxies): bigint {
		const table = this.proxies.table;
		const entry = table.next;
		table.next += 1n;
		table.entries.set(entry, { holder: this, proxies: this.proxies });
		this.held.set(entry, held);
		if (held.kind !== "owned") lentTo.lent.push(entry);
		return entry;
	}

	/**
	 * Holds the value another call's slot holds at `entry`, which this slot's type also is: the
	 * program dispatches what the island calls of it through this call's methods. One the island
	 * owns leaves the other slot; one it borrows is borrowed by both until the other call ends.
	 */
	rehome(from: Holder, entry: bigint, lentTo: Proxies): bigint {
		// The two slots are one type of the program's, which the island's types agree on.
		const held = from.heldAt(entry);
		if (!isHeld<T, M>(held) || held.kind === "type") return 0n;
		if (held.kind === "owned") from.forget(entry);
		return this.addLent(held, lentTo);
	}

	heldAt(entry: bigint): unknown {
		return this.lookup(entry);
	}

	/** How this slot holds the value at `entry`, or the slot it is aliased to does. */
	lookup(entry: bigint): Held<T, M> | undefined {
		return this.held.get(entry) ?? this.aliased?.lookup(entry);
	}

	/**
	 * Holds each value it is handed from here on in `onto`, a slot of the call that gave an island
	 * value, of the same type of the program's: the island names the two as the island value's,
	 * whose methods it calls through that call's. What it holds already stays where it is.
	 */
	alias(onto: Holder): boolean {
		if (!(onto instanceof ProxySlot)) return false;
		if (onto !== this) this.aliased = onto;
		return true;
	}

	/** Keeps the entry of the slot's implementations at `entry` past the end of its call. */
	retain(entry: bigint): undefined {
		const lent = this.proxies.lent.indexOf(entry);
		if (lent >= 0) this.proxies.lent.splice(lent, 1);
		return undefined;
	}

	found(entry: bigint): Held<T, M> {
		const held = this.lookup(entry);
		if (held === undefined) throw new Error(`the island holds no value of the program's by the entry ${entry}`);
		return held;
	}

	release(entry: bigint): undefined {
		const held = this.found(entry);
		this.forget(entry);
		if (held.kind === "owned") this.dropped?.(held.value);
		return undefined;
	}

	forget(entry: bigint): undefined {
		if (!this.held.has(entry)) return this.aliased?.forget(entry);
		this.held.delete(entry);
		this.proxies.table.entries.delete(entry);
		return undefined;
	}

	writeType(writer: Writer): undefined {
		u64.encode(writer, this.addOwn({ kind: "type" }, this.proxies));
	}
}

/** What a call of a generic export of `island` hands its proxies, which forward `methods`. */
export function proxies(island: Island, methods: readonly ProxyMethod[]): Proxies {
	return new Proxies(island.instance.host.proxies, methods);
}

/** The holder of the values of the call's next slot. */
export function proxySlot<T, M>(
	proxies: Proxies,
	toReference: (get: () => T, set: (value: T) => undefined) => M,
	fromReference: (reference: M) => T,
	dropped?: (value: T) => undefined,
): ProxySlot<T, M> {
	const slot = new ProxySlot(proxies, toReference, fromReference, dropped);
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
	u64.encode(writer, slot.add({ kind: "mutable", reference }));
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

/** The entry `at` names: itself, or the next the island wrote. */
function entryAt(at: bigint | Reader): bigint {
	return typeof at === "bigint" ? at : u64.decode(at);
}

/** The value at the entry `at` names, which the island gives back: it holds it no longer. */
export function proxyMoved<T, M>(slot: ProxySlot<T, M>, at: bigint | Reader): T {
	const entry = entryAt(at);
	const held = slot.found(entry);
	if (held.kind !== "owned") throw new Error(`the island gave back the value of the program's at the entry ${entry}, which it does not own`);
	slot.forget(entry);
	return held.value;
}

/** A shared reference to the value at the entry `at` names, which is the value. */
export function proxyRead<T, M>(slot: ProxySlot<T, M>, at: bigint | Reader): T {
	const entry = entryAt(at);
	const held = slot.found(entry);
	switch (held.kind) {
		case "owned":
		case "shared":
			return held.value;
		case "mutable":
			return slot.fromReference(held.reference);
		case "type":
			throw new Error(`the island read the entry ${entry} of a slot's implementations as a value`);
	}
}

/** A mutable reference to the value at the entry `at` names. */
export function proxyChanged<T, M>(slot: ProxySlot<T, M>, at: bigint | Reader): M {
	const entry = entryAt(at);
	const held = slot.found(entry);
	switch (held.kind) {
		case "owned":
			return slot.toReference(() => held.value, (value) => {
				held.value = value;
				return undefined;
			});
		case "mutable":
			return held.reference;
		case "shared":
		case "type":
			throw new Error(`the island changed the value of the program's at the entry ${entry}, which it only reads`);
	}
}

/** Ends the call `proxies` was made for: the island holds what it borrowed no longer. */
export function proxiesEnd(proxies: Proxies): undefined {
	for (const entry of proxies.lent) proxies.table.entries.get(entry)?.holder.forget(entry);
	proxies.lent.length = 0;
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
		/**
		 * Holds the value at `entry` by the slot whose implementations' entry is `types` too, of
		 * another call, and gives its entry there: none where the host holds neither.
		 */
		proxy_rehome: (entry: bigint, types: bigint): bigint => {
			const from = table.entries.get(entry);
			const to = table.entries.get(types);
			if (from === undefined || to === undefined) return 0n;
			return to.holder.rehome(from.holder, entry, from.proxies);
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
