// A trait object in an allocation the program and an island share, an `Rc<dyn Trait>` or an
// `Arc<dyn Trait>` (`wire/objects.rs` of the island's codec). The program writes each of its
// objects, whatever it is, as an entry of the holder of the island function the driver writes for
// the trait object, which the island holds a proxy of; it reads one of the island's as the island
// value it holds the object by, which `standsFor` makes the object of.

import type { Instance, Island } from "./island.ts";
import type { ProxySlot } from "./proxy-slots.ts";
import { type Reader, readU64, readU8, type Wire, type Writer, writeU64, writeU8 } from "./wire.ts";

/** An object of the program's, which it holds by an entry of its own. */
const PROGRAM_OBJECT = 0;
/** An object of the island's, which the program holds a stand-in of. */
const ISLAND_OBJECT = 1;

/** What the program's function of a trait object makes its codec of (`adapters/objects.rs`). */
export interface ObjectShares<T, M, S> {
	/** The object the program holds an island value of the island's as. */
	readonly standsFor: (standIn: S) => T;
	/** The holder of the program's objects, made anew. */
	readonly slot: () => ProxySlot<T, M>;
}

/** The program's function of a trait object, as generated code writes it. */
export function objectShares<T, M, S>(standsFor: (standIn: S) => T, slot: () => ProxySlot<T, M>): ObjectShares<T, M, S> {
	return { standsFor, slot };
}

/** The program's objects an instance of the island holds of one trait object. */
interface Objects<T, M> {
	readonly holder: ProxySlot<T, M>;
	/** The entry of the object in each allocation the island holds, by the allocation's link. */
	readonly entries: Map<bigint, bigint>;
}

/** The objects of each instance, by the function that makes their holder, each made once. */
const OBJECTS = new WeakMap<Instance, Map<object, object>>();
/** What made the holder of each. */
const MAKERS = new WeakMap<object, object>();

function madeBy<T, M>(objects: object, slot: () => ProxySlot<T, M>): objects is Objects<T, M> {
	return MAKERS.get(objects) === slot;
}

/** The program's objects of `shares`' trait object `island`'s instance holds. */
function objectsOf<T, M, S>(island: Island, shares: ObjectShares<T, M, S>): Objects<T, M> {
	let all = OBJECTS.get(island.instance);
	if (all === undefined) {
		all = new Map();
		OBJECTS.set(island.instance, all);
	}
	const found = all.get(shares.slot);
	if (found !== undefined && madeBy(found, shares.slot)) return found;
	const made: Objects<T, M> = { holder: shares.slot(), entries: new Map() };
	MAKERS.set(made, shares.slot);
	all.set(shares.slot, made);
	return made;
}

/**
 * The codec of the value of an allocation of a trait object shared with `island`: an object of the
 * program's is one entry for as long as the island holds it, and one of the island's crosses as
 * `standIn`, its island value.
 */
export function islandObject<T, M, S>(island: Island, shares: ObjectShares<T, M, S>, standIn: Wire<S>): Wire<T> {
	return {
		encode(writer: Writer, value: T): undefined {
			const link = writer.sharing;
			if (link === undefined) throw new Error("a trait object was written outside the allocation it is shared in");
			const { holder, entries } = objectsOf(island, shares);
			writeU8(writer, PROGRAM_OBJECT);
			const entered = entries.get(link);
			if (entered !== undefined && holder.lookup(entered) !== undefined) {
				writeU64(writer, entered);
				return undefined;
			}
			const entry = holder.add({ kind: "owned", value });
			entries.set(link, entry);
			writeU64(writer, entry);
			return undefined;
		},
		decode(reader: Reader): T {
			const tag = readU8(reader);
			switch (tag) {
				case PROGRAM_OBJECT:
					return objectsOf(island, shares).holder.read(readU64(reader));
				case ISLAND_OBJECT:
					return shares.standsFor(standIn.decode(reader));
				default:
					throw new Error(`the island wrote a trait object of no kind ${tag}`);
			}
		},
		letGo(link: bigint): undefined {
			const { holder, entries } = objectsOf(island, shares);
			const entry = entries.get(link);
			if (entry === undefined) return undefined;
			entries.delete(link);
			holder.forget(entry);
			return undefined;
		},
	};
}
