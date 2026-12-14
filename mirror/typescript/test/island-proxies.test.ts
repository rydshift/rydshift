import { describe, expect, it } from "vitest";
import { u32 } from "../src/island/codec.ts";
import { begin, type Island, send } from "../src/island/island.ts";
import { HostProxies, Proxies, ProxySlot, type SlotCopying } from "../src/island/proxy-slots.ts";
import {
	proxies,
	proxiesEnd,
	proxyImports,
	proxyChanged,
	proxyMoved,
	proxyMutable,
	proxyOwned,
	proxySlot,
	proxyRead,
	proxyTypes,
} from "../src/island/proxies.ts";
import { finish, type Writer } from "../src/island/wire.ts";
import { RustPanic } from "../src/lang/panic.ts";
import { probe, thrown } from "./island-probe.ts";

/** A counter of the program's, which the probe's generic `tally` holds through its proxy. */
interface Counter {
	name: string;
	count: number;
}

/** What is at `place`, as a counter of its own, where `value`'s parts now are. */
function exchanged(place: Counter, value: Counter): Counter {
	const previous = { name: place.name, count: place.count };
	place.name = value.name;
	place.count = value.count;
	return previous;
}

/** What a call of `tally` is told to do wrong, and what it saw dropped. */
interface Watched {
	dropped: string[];
	countPanics?: unknown;
	dropPanics?: unknown;
}

/**
 * Calls the probe's `tally` with `first` and `second`, as generated code calls a generic export:
 * the program's implementation of each of the bound's methods, in the order the island numbers
 * them, and the holder of the slot's values.
 */
function tally(island: Island, first: Counter, second: Counter, watched: Watched): Counter {
	return called(island, "probe_proxied_tally", watched, (held, writer) => {
		proxyOwned(held, writer, first);
		proxyMutable(held, writer, second);
		return undefined;
	});
}

/** Calls the export `name` with what `given` writes after the slot's entry, and gives its counter. */
function called(
	island: Island,
	name: string,
	watched: Watched,
	given: (held: ProxySlot<Counter, Counter>, writer: Writer) => undefined,
): Counter {
	let held: ProxySlot<Counter, Counter> | undefined;
	const holder = (): ProxySlot<Counter, Counter> => {
		if (held === undefined) throw new Error("the slot's holder is made before the call");
		return held;
	};
	const calls = proxies(island, [
		(receiver, input, output) => {
			if (watched.countPanics !== undefined) throw watched.countPanics;
			const counter = proxyRead(holder(), receiver);
			finish(input);
			u32.encode(output, counter.count);
			return undefined;
		},
		(receiver, input) => {
			const counter = proxyChanged(holder(), receiver);
			counter.count += u32.decode(input);
			finish(input);
			return undefined;
		},
		(_receiver, input, output) => {
			finish(input);
			proxyOwned(holder(), output, { name: "fresh", count: 100 });
			return undefined;
		},
		(receiver, input, output) => {
			const counter = proxyRead(holder(), receiver);
			finish(input);
			proxyOwned(holder(), output, { name: `${counter.name} twin`, count: counter.count });
			return undefined;
		},
	]);
	held = proxySlot<Counter, Counter>(calls, (get) => get(), (reference) => reference, exchanged, (value) => {
		if (value.name === "first" && watched.dropPanics !== undefined) throw watched.dropPanics;
		watched.dropped.push(value.name);
		return undefined;
	});
	try {
		const writer = begin();
		proxyTypes(calls, writer);
		given(held, writer);
		const answer = send(island, name, writer);
		const moved = proxyMoved(held, answer);
		finish(answer);
		return moved;
	} finally {
		proxiesEnd(calls);
	}
}

describe("a generic island function", () => {
	it("calls the program's implementation of each method of its bound", async () => {
		const island = await probe();
		const watched: Watched = { dropped: [] };
		const second = { name: "second", count: 5 };
		const given = tally(island, { name: "first", count: 3 }, second, watched);
		expect(second.count).toBe(8);
		expect(given).toStrictEqual({ name: "fresh twin", count: 100 });
		// The island let go of what it owned as it dropped it: the first value, then the fresh one.
		expect(watched.dropped).toStrictEqual(["first", "fresh"]);
		expect(island.instance.host.proxies.entries.size).toBe(0);
	});

	it("unwinds through the island where the program panics, and throws that panic", async () => {
		const island = await probe();
		const panic = new RustPanic("counting failed");
		const watched: Watched = { dropped: [], countPanics: panic };
		const second = { name: "second", count: 5 };
		expect(thrown(() => tally(island, { name: "first", count: 3 }, second, watched))).toBe(panic);
		// The island dropped what it owned as it unwound.
		expect(watched.dropped).toStrictEqual(["first"]);
		expect(second.count).toBe(5);
		expect(island.instance.host.proxies.entries.size).toBe(0);
		expect(island.instance.host.proxies.thrown.size).toBe(0);
	});

	it("unwinds where the program's drop of what the island let go of panics", async () => {
		const island = await probe();
		const panic = new RustPanic("dropping failed");
		const watched: Watched = { dropped: [], dropPanics: panic };
		const second = { name: "second", count: 5 };
		expect(thrown(() => tally(island, { name: "first", count: 3 }, second, watched))).toBe(panic);
		expect(second.count).toBe(8);
		expect(watched.dropped).toStrictEqual([]);
		expect(island.instance.host.proxies.entries.size).toBe(0);
	});
});

describe("a place the program lends a generic island function", () => {
	it("holds what the island's code last put there", async () => {
		const island = await probe();
		const watched: Watched = { dropped: [] };
		const first = { name: "first", count: 3 };
		const second = { name: "second", count: 5 };
		const replaced = called(island, "probe_proxied_replace", watched, (held, writer) => {
			proxyMutable(held, writer, first);
			proxyMutable(held, writer, second);
			return undefined;
		});
		expect(replaced).toStrictEqual({ name: "second", count: 6 });
		expect(first).toStrictEqual({ name: "fresh", count: 100 });
		expect(second).toStrictEqual({ name: "first", count: 3 });
		expect(watched.dropped).toStrictEqual([]);
		expect(island.instance.host.proxies.entries.size).toBe(0);
		expect(island.instance.host.proxies.places.size).toBe(0);
	});
});

/** The import of `imports` called `name`, which the island calls with entries. */
function imported(imports: WebAssembly.ModuleImports, name: string): (...entries: (bigint | number)[]) => unknown {
	const found = imports[name];
	if (typeof found !== "function") throw new Error(`the host has no import ${name}`);
	return (...entries) => found(...entries);
}

describe("a value of the program's an island value takes in another call", () => {
	/** Two calls of generic exports, the outer one's slot of the type the inner one's value is. */
	function calls(dropped: string[]) {
		const table = new HostProxies();
		const outer = new Proxies(table, []);
		const inner = new Proxies(table, []);
		const drop = (value: Counter): undefined => {
			dropped.push(value.name);
			return undefined;
		};
		const outerSlot = new ProxySlot<Counter, Counter>(outer, (get) => get(), (reference) => reference, exchanged, drop, undefined);
		const innerSlot = new ProxySlot<Counter, Counter>(inner, (get) => get(), (reference) => reference, exchanged, drop, undefined);
		const imports = proxyImports(table, () => new WebAssembly.Memory({ initial: 1 }), false);
		return {
			table,
			outer,
			inner,
			outerSlot,
			innerSlot,
			rehome: imported(imports, "proxy_rehome"),
			retain: imported(imports, "proxy_retain"),
			alias: imported(imports, "proxy_alias"),
		};
	}

	it("moves one the island owns into the outer call's slot, which lets the program drop it", () => {
		const dropped: string[] = [];
		const { table, outerSlot, innerSlot, rehome } = calls(dropped);
		const types = outerSlot.add({ kind: "type" });
		const value = { name: "moved", count: 1 };
		const entry = innerSlot.add({ kind: "owned", value });
		const moved = rehome(entry, types, 1);
		expect(typeof moved).toBe("bigint");
		expect(table.entries.has(entry)).toBe(false);
		if (typeof moved !== "bigint") return;
		expect(outerSlot.held.get(moved)).toStrictEqual({ kind: "owned", value });
		outerSlot.release(moved);
		expect(dropped).toStrictEqual(["moved"]);
	});

	it("lends one the island borrows to the outer call's slot until the inner call ends", () => {
		const { table, inner, outerSlot, innerSlot, rehome } = calls([]);
		const types = outerSlot.add({ kind: "type" });
		const entry = innerSlot.add({ kind: "shared", value: { name: "lent", count: 2 } });
		const lent = rehome(entry, types, 0);
		expect(typeof lent).toBe("bigint");
		if (typeof lent !== "bigint") return;
		expect(table.entries.has(entry) && table.entries.has(lent)).toBe(true);
		proxiesEnd(inner);
		expect(table.entries.has(entry) || table.entries.has(lent)).toBe(false);
	});

	it("is none where the host holds no value or no slot by the entries", () => {
		const { outerSlot, innerSlot, rehome } = calls([]);
		const types = outerSlot.add({ kind: "type" });
		const entry = innerSlot.add({ kind: "owned", value: { name: "kept", count: 3 } });
		expect(rehome(99n, types, 1)).toBe(0n);
		expect(rehome(entry, 99n, 1)).toBe(0n);
		// The entry of a slot's implementations is no value to move.
		expect(rehome(types, types, 1)).toBe(0n);
	});

	it("keeps the outer call's slot past its end where the island retains it", () => {
		const { table, outer, outerSlot, retain } = calls([]);
		const types = outerSlot.add({ kind: "type" });
		const ended = outerSlot.add({ kind: "type" });
		retain(types);
		proxiesEnd(outer);
		expect(table.entries.has(types)).toBe(true);
		expect(table.entries.has(ended)).toBe(false);
		outerSlot.release(types);
		expect(table.entries.size).toBe(0);
	});

	it("holds what the program hands an aliased slot in the outer call's, and finds it from either", () => {
		const dropped: string[] = [];
		const { table, outer, outerSlot, innerSlot, alias } = calls(dropped);
		const outerTypes = outerSlot.add({ kind: "type" });
		const innerTypes = innerSlot.add({ kind: "type" });
		const before = innerSlot.add({ kind: "owned", value: { name: "before", count: 1 } });
		expect(alias(innerTypes, outerTypes)).toBe(1n);
		const value = { name: "after", count: 2 };
		const after = innerSlot.add({ kind: "owned", value });
		// What it held already stays; what it is handed now is the outer call's, dispatched through its methods.
		expect(innerSlot.held.has(before)).toBe(true);
		expect(outerSlot.held.get(after)).toStrictEqual({ kind: "owned", value });
		expect(table.entries.get(after)?.proxies).toBe(outer);
		expect(proxyMoved(innerSlot, after)).toBe(value);
		expect(table.entries.has(after)).toBe(false);
		innerSlot.release(before);
		expect(dropped).toStrictEqual(["before"]);
	});

	it("lends what an aliased slot is lent until the call it was lent to ends", () => {
		const { table, inner, outerSlot, innerSlot, alias } = calls([]);
		const outerTypes = outerSlot.add({ kind: "type" });
		const innerTypes = innerSlot.add({ kind: "type" });
		alias(innerTypes, outerTypes);
		const lent = innerSlot.add({ kind: "shared", value: { name: "lent", count: 3 } });
		expect(outerSlot.held.has(lent)).toBe(true);
		proxiesEnd(inner);
		expect(table.entries.has(lent)).toBe(false);
	});

	it("is none where the host holds neither slot by the entries", () => {
		const { outerSlot, innerSlot, alias } = calls([]);
		const outerTypes = outerSlot.add({ kind: "type" });
		const innerTypes = innerSlot.add({ kind: "type" });
		expect(alias(99n, outerTypes)).toBe(0n);
		expect(alias(innerTypes, 99n)).toBe(0n);
	});
});

describe("a value of a `Copy` type the island holds", () => {
	/** A slot of a `Copy` type, whose copies the island keeps past the call where it `outlasts`. */
	function copying(outlasts: boolean) {
		const table = new HostProxies();
		const call = new Proxies(table, []);
		const copied: SlotCopying<Counter> = { copy: ({ name, count }) => ({ name, count }), outlasts };
		const slot = new ProxySlot<Counter, Counter>(call, (get) => get(), (reference) => reference, exchanged, undefined, copied);
		const imports = proxyImports(table, () => new WebAssembly.Memory({ initial: 1 }), false);
		return { table, call, slot, copy: imported(imports, "proxy_copy"), put: imported(imports, "proxy_put") };
	}

	it("is given back as a copy each time, and ends with the call", () => {
		const { table, call, slot } = copying(false);
		const entry = slot.add({ kind: "owned", value: { name: "copied", count: 1 } });
		const first = proxyMoved(slot, entry);
		expect(proxyMoved(slot, entry)).toStrictEqual(first);
		expect(proxyMoved(slot, entry)).not.toBe(first);
		proxiesEnd(call);
		expect(table.entries.size).toBe(0);
	});

	it("is changed alone once it is copied to an entry of its own", () => {
		const { slot, copy } = copying(false);
		const entry = slot.add({ kind: "owned", value: { name: "copied", count: 1 } });
		const own = copy(entry);
		expect(typeof own).toBe("bigint");
		if (typeof own !== "bigint") return;
		proxyChanged(slot, own).count = 9;
		expect(proxyRead(slot, own).count).toBe(9);
		expect(proxyRead(slot, entry).count).toBe(1);
	});

	it("is copied into the place the program lent", () => {
		const { slot, put } = copying(false);
		const reference = { name: "place", count: 1 };
		const place = slot.add({ kind: "mutable", place: { reference, resident: undefined } });
		const entry = slot.add({ kind: "owned", value: { name: "put", count: 2 } });
		put(place, entry);
		expect(reference).toStrictEqual({ name: "put", count: 2 });
		// What was there is still a value the island has by its entry.
		expect(proxyRead(slot, place)).toStrictEqual({ name: "place", count: 1 });
		expect(proxyRead(slot, entry)).toStrictEqual({ name: "put", count: 2 });
	});

	it("is kept as it was when the call ended where the island may keep it", () => {
		const { call, slot } = copying(true);
		const reference = { name: "place", count: 1 };
		const place = slot.add({ kind: "mutable", place: { reference, resident: undefined } });
		const shared = { name: "shared", count: 1 };
		const entry = slot.add({ kind: "shared", value: shared });
		reference.count = 2;
		proxiesEnd(call);
		reference.count = 3;
		shared.count = 3;
		expect(proxyRead(slot, place).count).toBe(2);
		expect(proxyRead(slot, entry).count).toBe(1);
	});
});
