// The values of the program's that a generic island function holds through the proxies of its slots,
// each by its entry in a table of its instance (`docs/whitepaper/generic-islands.md`): which slot
// holds it, how the island holds it, and the places the program lends the island to change.

import { u64 } from "./codec.ts";
import type { Reader, Wire, Writer } from "./wire.ts";
/**
 * A method a proxy forwards: it reads its arguments from `input`, the value it is called on
 * aside, calls the program's implementation, and writes what that gives to `output`. `receiver`
 * is the entry of the value it is called on, or of the slot's implementations where it
 * has none.
 */
export type ProxyMethod = (receiver: bigint, input: Reader, output: Writer) => undefined;

/** What the table knows of a slot's values, whatever their type. */
export interface Holder {
	/** Holds the value another slot holds at `entry`, as `ProxySlot.rehome` does. */
	rehome(from: Holder, entry: bigint, lentTo: Proxies, given: boolean): bigint;
	/** Keeps the entry of the slot's implementations at `entry` past the end of its call. */
	retain(entry: bigint): undefined;
	/** Holds each value it is handed from here on in `onto`, as `ProxySlot.alias` does: whether `onto` holds values of its type. */
	alias(onto: Holder): boolean;
	/** Puts the value at `entry` in the place lent at `place`, as `ProxySlot.put` does. */
	put(place: bigint, entry: bigint): undefined;
	/** A new entry of a copy of the value at `entry`, as `ProxySlot.copy` gives. */
	copy(entry: bigint): bigint;
	/** Ends the loan of what the island borrowed at `entry`, as its call ends. */
	end(entry: bigint): undefined;
	/** Ends the loan of the place lent at `at`, as its call ends. */
	closePlace(at: bigint): undefined;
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
	/** The holder of each place lent to an island to change, by the entry it was lent at. */
	readonly places = new Map<bigint, Holder>();
	next = 1n;
	/** What the program threw in a method or a drop, kept by number until the export it ran in returns. */
	readonly thrown = new Map<bigint, unknown>();
	nextThrown = 1n;
	answer: Uint8Array = new Uint8Array();
	/** What the last call left of each value the island lent it to change. */
	left: Uint8Array = new Uint8Array();
}

/** What a call of a generic export hands its proxies: the program's methods and its slots' holders. */
export class Proxies {
	readonly slots: Holder[] = [];
	/** The entries the island only borrows, which end with the call. */
	readonly lent: bigint[] = [];
	/** The entries the places lent to change were lent at, which end with the call. */
	readonly places: bigint[] = [];

	constructor(
		readonly table: HostProxies,
		readonly methods: readonly ProxyMethod[],
	) {}
}

/** A place the program lent the island to change, by the entry it was lent at, and the entry of the value there, if any is. */
interface Place<M> {
	readonly reference: M;
	resident: bigint | undefined;
}

/**
 * How the island holds a value of a slot, `M` being how generated code holds a mutable reference
 * to one: its own, the program's, one whose copies in the island are all of its entry, or the one
 * in a place the program lent it.
 */
type Held<T, M> =
	| { readonly kind: "owned" | "shared" | "copied"; value: T }
	| { readonly kind: "mutable"; readonly place: Place<M> }
	| { readonly kind: "type" };

/** Whether `held` is how a slot holds a value, which is of the slot's type wherever the island's types put it in two. */
function isHeld<T, M>(held: unknown): held is Held<T, M> {
	if (typeof held !== "object" || held === null || !("kind" in held)) return false;
	switch (held.kind) {
		case "owned":
		case "shared":
		case "copied":
			return "value" in held;
		case "mutable":
			return "place" in held;
		case "type":
			return true;
		default:
			return false;
	}
}

/** How the program copies a value of a slot whose type is `Copy`, and whether the island may keep a copy past the call. */
export interface SlotCopying<T> {
	readonly copy: (value: T) => T;
	readonly outlasts: boolean;
}

/** The values of one slot of a generic export the island holds. */
export class ProxySlot<T, M> implements Holder {
	readonly held = new Map<bigint, Held<T, M>>();
	/** Each place lent to change, by the entry it was lent at. */
	readonly places = new Map<bigint, Place<M>>();
	/** The slot of another call that holds each value this one is handed, as `alias` makes it. */
	aliased: ProxySlot<T, M> | undefined = undefined;
	/** How a value of the slot inside another crosses: given up to the program, or kept by it. */
	readonly moving: Wire<T> = {
		encode: (writer, value) => u64.encode(writer, this.add({ kind: "owned", value })),
		decode: (reader) => this.take(u64.decode(reader)),
	};
	/** How a value of the slot inside another the island lends crosses: read where it is held. */
	readonly reading: Wire<T> = {
		encode: (writer, value) => u64.encode(writer, this.add({ kind: "shared", value })),
		decode: (reader) => this.read(u64.decode(reader)),
	};

	constructor(
		readonly proxies: Proxies,
		/** A mutable reference to the place `get` reads and `set` writes. */
		readonly toReference: (get: () => T, set: (value: T) => undefined) => M,
		/** What a mutable reference refers to. */
		readonly fromReference: (reference: M) => T,
		/** Puts a value in the place of a mutable reference and gives what was there, apart from the place. */
		readonly replace: ((reference: M, value: T) => T) | undefined,
		readonly dropped: ((value: T) => undefined) | undefined,
		readonly copying: SlotCopying<T> | undefined,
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
		const own = this.asCopied(held);
		this.held.set(entry, own);
		if (own.kind === "mutable") {
			own.place.resident = entry;
			this.places.set(entry, own.place);
			table.places.set(entry, this);
			lentTo.places.push(entry);
		}
		if (own.kind !== "owned" && !(own.kind === "copied" && this.copying?.outlasts === true)) lentTo.lent.push(entry);
		return entry;
	}

	/** `held` as a slot of a `Copy` type holds it, whose copies in the island are all of one entry. */
	asCopied(held: Held<T, M>): Held<T, M> {
		if (this.copying === undefined) return held;
		if (held.kind === "owned") return { kind: "copied", value: held.value };
		// A value the program lends may change before a copy kept past the call is read.
		if (held.kind === "shared" && this.copying.outlasts) return { kind: "copied", value: this.copying.copy(held.value) };
		return held;
	}

	/** A new entry of a copy of the value at `entry`, for the island to change alone. */
	copy(entry: bigint): bigint {
		if (this.copying === undefined) throw new Error(`the island copied the value of the program's at the entry ${entry}, whose type is not \`Copy\``);
		return this.add({ kind: "copied", value: this.copying.copy(this.read(entry)) });
	}

	/** The value at `entry`, where it is. */
	read(entry: bigint): T {
		const held = this.found(entry);
		switch (held.kind) {
			case "owned":
			case "shared":
			case "copied":
				return held.value;
			case "mutable":
				return this.fromReference(held.place.reference);
			case "type":
				throw new Error(`the island read the entry ${entry} of a slot's implementations as a value`);
		}
	}

	/** What was in the place of `reference`, apart from the place, where `value` now is. */
	detached(reference: M, value: T): T {
		if (this.replace === undefined) throw new Error("the island replaced a value of the program's whose type has no size");
		return this.replace(reference, value);
	}

	/** The value at `entry` taken out of where it is, which the island holds no longer. */
	take(entry: bigint): T {
		const held = this.found(entry);
		switch (held.kind) {
			case "owned":
				this.forget(entry);
				return held.value;
			case "copied":
				return this.copying === undefined ? held.value : this.copying.copy(held.value);
			case "mutable": {
				const value = this.fromReference(held.place.reference);
				if (this.copying !== undefined) return this.copying.copy(value);
				if (held.place.resident === entry) held.place.resident = undefined;
				// The place is given another value before the program reads it, in the same object.
				return this.detached(held.place.reference, value);
			}
			case "shared":
				if (this.copying !== undefined) return this.copying.copy(held.value);
				throw new Error(`the island gave back the value of the program's at the entry ${entry}, which it only borrows`);
			case "type":
				throw new Error(`the island gave back the value of the program's at the entry ${entry}, which it does not own`);
		}
	}

	/**
	 * Puts the value at `entry` in the place lent at `at`, as the island's code did. What was there
	 * is held by its own entry from here on, where the island still holds it.
	 */
	put(at: bigint, entry: bigint): undefined {
		const place = this.places.get(at);
		if (place === undefined) throw new Error(`the island put a value in the place ${at}, which the program never lent it`);
		if (place.resident === entry) return undefined;
		const value = this.take(entry);
		const previous = this.detached(place.reference, value);
		if (place.resident !== undefined) this.keep(place.resident, previous);
		if (this.copying === undefined) {
			place.resident = entry;
			this.settle(entry, { kind: "mutable", place });
			this.proxies.lent.push(entry);
		} else {
			place.resident = undefined;
		}
		return undefined;
	}

	/** Holds `value`, which was in a place, by its own entry `entry`. */
	keep(entry: bigint, value: T): undefined {
		const held = this.asCopied({ kind: "owned", value });
		if (held.kind === "owned" || this.copying?.outlasts === true) this.retain(entry);
		return this.settle(entry, held);
	}

	/** Holds the value at `entry` as `held`, in this slot or the one it is aliased to. */
	settle(entry: bigint, held: Held<T, M>): undefined {
		if (!this.held.has(entry) && this.aliased?.lookup(entry) !== undefined) return this.aliased.settle(entry, held);
		this.proxies.table.entries.set(entry, { holder: this, proxies: this.proxies });
		this.held.set(entry, held);
		return undefined;
	}

	/**
	 * Holds the value another call's slot holds at `entry`, which this slot's type also is: the
	 * program dispatches what the island calls of it through this call's methods. One the island
	 * owns leaves the other slot; one it borrows is borrowed by both until the other call ends.
	 */
	rehome(from: Holder, entry: bigint, lentTo: Proxies, given: boolean): bigint {
		// The two slots are one type of the program's, which the island's types agree on.
		const held = from.heldAt(entry);
		if (!isHeld<T, M>(held) || held.kind === "type") return 0n;
		switch (held.kind) {
			case "owned":
				if (given) {
					from.forget(entry);
					return this.addLent(held, lentTo);
				}
				return this.addLent({ kind: "mutable", place: { reference: this.reference(held), resident: undefined } }, lentTo);
			case "mutable":
				if (given && this.copying === undefined) {
					const value = this.detached(held.place.reference, this.fromReference(held.place.reference));
					held.place.resident = undefined;
					from.forget(entry);
					return this.addLent({ kind: "owned", value }, lentTo);
				}
				return this.addLent({ kind: "mutable", place: { reference: held.place.reference, resident: undefined } }, lentTo);
			case "shared":
			case "copied":
				return this.addLent(held, lentTo);
		}
	}

	/** A mutable reference to the value `held` is. */
	reference(held: { value: T }): M {
		return this.toReference(() => held.value, (value) => {
			held.value = value;
			return undefined;
		});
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
		// The place is the island's to fill again before its loan ends.
		if (held.kind === "mutable" && held.place.resident === entry) {
			held.place.resident = undefined;
			this.dropped?.(this.fromReference(held.place.reference));
		}
		return undefined;
	}

	/** The end of the call the island borrowed the value at `entry` for. */
	end(entry: bigint): undefined {
		const held = this.held.get(entry);
		this.closePlace(entry);
		// A copy of what is in the place may be kept past the call.
		if (held?.kind === "mutable" && this.copying?.outlasts === true) {
			this.held.set(entry, { kind: "copied", value: this.copying.copy(this.fromReference(held.place.reference)) });
			return undefined;
		}
		return this.forget(entry);
	}

	closePlace(at: bigint): undefined {
		this.places.delete(at);
		this.proxies.table.places.delete(at);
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
