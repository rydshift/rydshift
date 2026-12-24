// An `Rc` or an `Arc` whose value crosses as bytes is one allocation the program and an island
// share, by a link either names it by: the program makes links with the top bit clear, the island
// with it set. Each side keeps a copy of the value, and the island holds a reference for each the
// program holds, so the counts, `get_mut` and the drop are Rust's (`wire/shared.rs` of the
// island's codec). The program tells it of each reference it makes or lets go of. It hands one
// over as its link, whether it lends it for the call, the value the first time it writes the link,
// and the references it holds besides; the island gives one as its link and the value, and shows
// one behind a shared reference the same way, which the program reads without holding. A weak
// reference has no value after it the island wrote: the program asks for it as it upgrades one.
//
// The cells, allocations and kept values in a value are the island's copy's from then on, and come
// back with the last strong reference, where the program let go of it or is to change the value.
//
// An allocation linked to one crate's island crosses to another crate's where it is: every crate's
// island is in one memory, so the program asks the first for its pointer, or for one of the
// references it holds, and writes the second the pointer; one the second gives back is handed to
// the first, which holds it for the program from then on (`shared/foreign.rs` of the codec).

import {
	type Allocation,
	type Change,
	HAND_STRONG,
	HAND_WEAK,
	handedOver,
	type Link,
	originOf,
	Rc,
	RELEASE_STRONG,
	Weak,
	weakHandedOver,
} from "../rc/rc.ts";
import { PlaceAddress } from "../lang/address.ts";
import { ref } from "../lang/ref.ts";
import { abandon } from "./cells.ts";
import type { LentValue } from "./given-references.ts";
import { ask, begin, entryName, type Instance, type Island } from "./island.ts";
import { detach, finish, type Reader, readU64, readU8, type Wire, type Writer, writeU64, writeU8 } from "./wire.ts";

/** The links of the allocations one island's crate shares with the program. */
class Links {
	/** Each link's allocation, while the program holds anything of it. */
	readonly allocations = new Map<bigint, WeakRef<Allocation<unknown>>>();
	/** The number of the next link the program makes. */
	next = 0n;
	/** Forgets each link whose allocation nothing reaches. */
	readonly forgotten = new FinalizationRegistry((link: bigint) => {
		if (this.allocations.get(link)?.deref() === undefined) this.allocations.delete(link);
	});

	name(link: bigint, allocation: Allocation<unknown>): undefined {
		this.allocations.set(link, new WeakRef(allocation));
		this.forgotten.register(allocation, link);
	}
}

const ISLAND_LINK = 1n << 63n;
/** What the program asks a link of an allocation it lends another crate's island. */
const WHERE = 6;
const SURRENDER_STRONG = 7;
const SURRENDER_WEAK = 8;
const ADOPT_STRONG = 9;
const ADOPT_WEAK = 10;
/** What follows the link of a strong or a weak reference another crate's island holds. */
const FOREIGN = 2;
const FOREIGN_WEAK = 3;

/**
 * The allocations the program lent an island of another crate than theirs, by their pointers,
 * while it holds any of them: that island may give a reference to one back as one of its own.
 */
const ELSEWHERE = new Map<string, Allocation<unknown>>();

/** What of the value follows a weak reference the program writes. */
const NOTHING = 0;
const VALUE = 1;
const DROPPED = 2;

/** The links of each crate of each instance, which a crate's support keeps of its own. */
const LINKS = new WeakMap<Instance, Map<string, Links>>();

function linksOf(island: Island): Links {
	let crates = LINKS.get(island.instance);
	if (crates === undefined) {
		crates = new Map();
		LINKS.set(island.instance, crates);
	}
	let links = crates.get(island.key);
	if (links === undefined) {
		links = new Links();
		crates.set(island.key, links);
	}
	return links;
}

/** The island's half of an allocation the program shares with it, whose value crosses by `value`. */
class IslandLink<T> implements Link<T> {
	/** Whether the program has a copy of the value. */
	held = true;
	/** Whether the island knows the link. */
	given = false;
	/** Whether the value has parts that are the island's copy's. */
	hasParts = false;
	/** Whether the program asked whether the allocation is one it lent from another crate's island. */
	checked = false;

	constructor(
		readonly island: Island,
		readonly id: bigint,
		readonly value: Wire<T>,
		/** The name of the value's type, which a reference the island gives back into it is found by. */
		readonly kind: string,
	) {}

	/** Calls the support's export `name` with the link and `flags`, and reads its answer. */
	private asked<Answer>(name: string, flags: readonly number[], read: (reader: Reader) => Answer): Answer {
		const writer = begin();
		writeU64(writer, this.id);
		for (const flag of flags) writeU8(writer, flag);
		const reader = ask(this.island, entryName(this.island, name), writer);
		const answer = read(reader);
		finish(reader);
		return answer;
	}

	changed(allocation: Allocation<T>, change: Change): boolean {
		const returns = change === RELEASE_STRONG && this.hasParts;
		if (returns && allocation.strong === 0) abandon(this.island, this.id);
		return this.asked("shared_hold", [change, returns ? 1 : 0], (reader) => {
			const last = readU8(reader) === 1;
			if (last && returns) allocation.value = this.value.decode(reader);
			if (last && change === RELEASE_STRONG) this.value.letGo?.(this.id);
			return last;
		});
	}

	/** Asks `act` of the allocation another crate's island is lent, and reads the pointer it answers. */
	foreign(act: number, pointer: readonly bigint[]): bigint[] {
		const writer = begin();
		writeU64(writer, this.id);
		writeU8(writer, act);
		if (act === ADOPT_STRONG || act === ADOPT_WEAK) writePointer(writer, pointer);
		const reader = ask(this.island, entryName(this.island, "shared_hold"), writer);
		const answer = act === ADOPT_STRONG || act === ADOPT_WEAK ? [] : readPointer(reader);
		finish(reader);
		return answer;
	}

	counts(): { strong: number; weak: number } {
		return this.asked("shared_counts", [], (reader) => {
			const strong = Number(readU64(reader));
			return { strong, weak: Number(readU64(reader)) };
		});
	}

	upgrade(allocation: Allocation<T>): boolean {
		return this.asked("shared_upgrade", [this.held ? 0 : 1], (reader) => {
			if (readU8(reader) === 0) return false;
			if (!this.held) this.read(allocation, reader);
			return true;
		});
	}

	sever(allocation: Allocation<T>): undefined {
		this.changed(allocation, RELEASE_STRONG);
		allocation.link = undefined;
		linksOf(this.island).allocations.delete(this.id);
	}

	/** Reads the value as the island shows it, holding none of its parts. */
	read(allocation: Allocation<T>, reader: Reader): undefined {
		const parts = reader.parts;
		allocation.value = shown(reader, this.value);
		this.held = true;
		this.hasParts = reader.parts > parts;
	}

	/** Writes the value, whose parts the island's copy then has. */
	write(allocation: Allocation<T>, writer: Writer): undefined {
		const { lending, sharing, parts } = writer;
		writer.lending = 0;
		writer.sharing = this.id;
		this.value.encode(writer, allocation.value);
		writer.sharing = sharing;
		writer.lending = lending;
		this.hasParts = writer.parts > parts;
	}

	/**
	 * Writes the references the program holds once it has handed over `strong` and `weak` of them
	 * and those in the value, which `writeValue` writes first where the island has not read it.
	 */
	counted(allocation: Allocation<T>, writer: Writer, strong: number, weak: number, writeValue: boolean): undefined {
		const inside = { strong: 0, weak: 0 };
		if (writeValue) {
			writer.inside.set(this.id, inside);
			this.write(allocation, writer);
			writer.inside.delete(this.id);
		}
		writeU64(writer, BigInt(allocation.strong - strong - inside.strong));
		writeU64(writer, BigInt(allocation.weak - weak - inside.weak));
	}

}

/** Writes a pointer as the words an island wrote it as. */
function writePointer(writer: Writer, words: readonly bigint[]): undefined {
	writeU8(writer, words.length);
	for (const word of words) writeU64(writer, word);
}

function readPointer(reader: Reader): bigint[] {
	const words: bigint[] = [];
	for (let count = readU8(reader); count > 0; count -= 1) words.push(readU64(reader));
	return words;
}

/** The link of `allocation` to another crate's island than `island`'s, where it has one. */
function elsewhere<T>(allocation: Allocation<T>, island: Island): IslandLink<T> | undefined {
	const link = allocation.link;
	return link instanceof IslandLink && !linkedTo(link, island) ? link : undefined;
}

/**
 * Writes a strong or a weak reference to `allocation`, linked to `home` of another crate's island,
 * to this one as its pointer, which counts none: one lent is counted by the reference `home` holds
 * for the program, and one moved by the one `home` surrenders, as is one handed over, which the
 * island it was lent holds already.
 */
function lentElsewhere<T>(writer: Writer, home: IslandLink<T>, allocation: Allocation<T>, strong: boolean, handed: () => undefined): undefined {
	if (writer.handing) {
		home.foreign(strong ? SURRENDER_STRONG : SURRENDER_WEAK, []);
		handed();
		return;
	}
	const lent = writer.lending > 0;
	const pointer = home.foreign(lent ? WHERE : strong ? SURRENDER_STRONG : SURRENDER_WEAK, []);
	writer.parts += 1;
	if (!strong) writeU8(writer, 1);
	lentAt(pointer, allocation);
	writeU64(writer, 0n);
	writeU8(writer, lent ? 1 : 0);
	writeU8(writer, strong ? FOREIGN : FOREIGN_WEAK);
	writePointer(writer, pointer);
	if (!lent) handed();
}

/** Notes `allocation`, lent another crate's island than its link's, at `pointer`. */
function lentAt<T>(pointer: readonly bigint[], allocation: Allocation<T>): undefined {
	for (const [at, lent] of ELSEWHERE) if (lent.strong + lent.weak === 0) ELSEWHERE.delete(at);
	ELSEWHERE.set(pointer.join(","), allocation);
}

/**
 * The allocation of a reference `island` gave or showed by its link `id`, where it is one the
 * program lent it from another crate's island: the reference given is surrendered, and the island
 * of that link holds it for the program. `allocation` is what the link names otherwise.
 */
function lentBack<T>(reader: Reader, island: Island, id: bigint, allocation: Allocation<T>, strong: boolean): Allocation<T> {
	const link = allocation.link;
	if (!(link instanceof IslandLink)) return allocation;
	let home = link;
	if (linkedTo(link, island)) {
		if (link.checked || ELSEWHERE.size === 0) return allocation;
		link.checked = true;
		// What the island answers lands where the answer being read is.
		detach(reader);
		const lent = ELSEWHERE.get(link.foreign(WHERE, []).join(","));
		if (lent?.link === undefined || !(lent.link instanceof IslandLink) || !named<T>(lent, lent.link.island)) {
			return allocation;
		}
		if (lent.strong + lent.weak === 0) return allocation;
		linksOf(island).name(id, lent);
		home = lent.link;
		allocation = lent;
	}
	if (reader.showing === 0) {
		detach(reader);
		const pointer = new IslandLink(island, id, link.value, link.kind).foreign(strong ? SURRENDER_STRONG : SURRENDER_WEAK, []);
		home.foreign(strong ? ADOPT_STRONG : ADOPT_WEAK, pointer);
	}
	return allocation;
}

/** Reads by `value` what the island holds still. */
function shown<T, Input>(reader: Reader, value: Wire<T, Input>): T {
	reader.showing += 1;
	try {
		return value.decode(reader);
	} finally {
		reader.showing -= 1;
	}
}

/**
 * Whether `allocation` is linked to `island`'s crate, where its link names it: the island holds
 * the allocation of a link at one type, the type of every value that crosses by it.
 */
function named<T>(allocation: Allocation<unknown> | undefined, island: Island): allocation is Allocation<T> {
	return allocation?.link !== undefined && linkedTo(allocation.link, island);
}

/** Whether `link` is of `island`'s crate. */
function linkedTo<T>(link: Link<T>, island: Island): link is IslandLink<T> {
	return link instanceof IslandLink && link.island.instance === island.instance && link.island.key === island.key;
}

/** The link of `allocation` to `island`, made where it has none. */
function linkOf<T>(island: Island, allocation: Allocation<T>, value: Wire<T>, kind: string): IslandLink<T> {
	const link = allocation.link;
	if (link === undefined) {
		const links = linksOf(island);
		const made = new IslandLink(island, links.next, value, kind);
		links.next = (links.next + 1n) & (ISLAND_LINK - 1n);
		links.name(made.id, allocation);
		allocation.link = made;
		return made;
	}
	if (!linkedTo(link, island)) throw new Error("an allocation shared with one island's crate is linked to another's");
	return link;
}

/** The value of the allocation `island` names `id`, where the program holds it: it lies in the allocation. */
export function sharedValue(island: Island, id: bigint): LentValue | undefined {
	const allocation = linksOf(island).allocations.get(id)?.deref();
	const link = allocation?.link;
	if (allocation === undefined || !(link instanceof IslandLink) || !link.held) return undefined;
	return {
		kind: link.kind,
		reference: ref(() => allocation.value, (value) => { allocation.value = value; }),
		wire: link.value,
		lying: () => new PlaceAddress(originOf(allocation), 0n),
	};
}

/** The program's half of the allocation the island names `id`: one whose value it has not read. */
function allocationOf<T>(island: Island, id: bigint, value: Wire<T>, kind: string): Allocation<T> {
	const links = linksOf(island);
	const found = links.allocations.get(id)?.deref();
	if (named<T>(found, island)) return found;
	// One the program lent the island from another crate's (`lentBack`).
	if (found?.link instanceof IslandLink && named<T>(found, found.link.island)) return found;
	const link = new IslandLink(island, id, value, kind);
	link.held = false;
	link.given = true;
	const made: Allocation<T> = Object.assign(Object.create(Object.prototype), { strong: 0, weak: 0, link });
	links.name(id, made);
	return made;
}

/**
 * The codec of an `Rc` or an `Arc` whose value crosses by `value`, to and from `island`. A
 * reference written while the writer lends is the program's again once the call is over.
 */
export function shared<T>(island: Island, value: Wire<T, NoInfer<T>>, kind = ""): Wire<Rc<T>> {
	return {
		encode(writer: Writer, handed: Rc<T>): undefined {
			const allocation = handed.allocation;
			const home = elsewhere(allocation, island);
			if (home !== undefined) return lentElsewhere(writer, home, allocation, true, () => handedOver(handed));
			const link = linkOf(island, allocation, value, kind);
			if (writer.handing) {
				handedOver(handed);
				link.changed(allocation, HAND_STRONG);
				return;
			}
			const lent = writer.lending > 0;
			const isNew = !link.given;
			writer.parts += 1;
			writeU64(writer, link.id);
			writeU8(writer, lent ? 1 : 0);
			writeU8(writer, isNew ? 1 : 0);
			// A reference inside the value names the link the island is reading.
			link.given = true;
			const within = writer.inside.get(link.id);
			if (lent && within !== undefined) within.strong += 1;
			link.counted(allocation, writer, 1, 0, isNew);
			if (!lent) handedOver(handed);
		},
		decode(reader: Reader): Rc<T> {
			const id = readU64(reader);
			const found = allocationOf(island, id, value, kind);
			reader.parts += 1;
			const link = found.link;
			if (found.strong === 0 && link !== undefined && linkedTo(link, island)) {
				// A value the program held no strong reference to is the island's as it is.
				link.read(found, reader);
			} else if (found.strong === 0) {
				found.value = shown(reader, value);
			} else {
				shown(reader, value);
			}
			const allocation = lentBack(reader, island, id, found, true);
			if (allocation !== found && allocation.strong === 0) allocation.value = found.value;
			// One shown by a shared reference is read through it, and none of it is the program's.
			if (reader.showing === 0) allocation.strong += 1;
			return new Rc(allocation);
		},
	};
}

/** The codec of a `Weak` to a value that crosses by `value`, to and from `island`. */
export function weak<T>(island: Island, value: Wire<T, NoInfer<T>>, kind = ""): Wire<Weak<T>> {
	return {
		encode(writer: Writer, handed: Weak<T>): undefined {
			const allocation = handed.allocation;
			if (allocation === null) return writeU8(writer, 0);
			const home = elsewhere(allocation, island);
			if (home !== undefined) {
				return lentElsewhere(writer, home, allocation, false, () => weakHandedOver(handed, allocation));
			}
			const link = linkOf(island, allocation, value, kind);
			if (writer.handing) {
				weakHandedOver(handed, allocation);
				link.changed(allocation, HAND_WEAK);
				return undefined;
			}
			const lent = writer.lending > 0;
			writer.parts += 1;
			writeU8(writer, 1);
			writeU64(writer, link.id);
			writeU8(writer, lent ? 1 : 0);
			const follows = link.given ? NOTHING : allocation.strong > 0 ? VALUE : DROPPED;
			writeU8(writer, follows);
			link.given = true;
			const within = writer.inside.get(link.id);
			if (lent && within !== undefined) within.weak += 1;
			link.counted(allocation, writer, 0, 1, follows === VALUE);
			// The island makes its reference to a value dropped before it saw it of the pointer's metadata.
			if (follows === DROPPED && value.extent !== undefined) writeU64(writer, value.extent(allocation.value));
			if (!lent) weakHandedOver(handed, allocation);
		},
		decode(reader: Reader): Weak<T> {
			if (readU8(reader) === 0) return new Weak<T>(null);
			const id = readU64(reader);
			const allocation = lentBack(reader, island, id, allocationOf(island, id, value, kind), false);
			reader.parts += 1;
			if (reader.showing === 0) allocation.weak += 1;
			return new Weak(allocation);
		},
	};
}

/**
 * The codec of a value behind a shared reference, as `value` writes it: one the program writes is
 * lent for the call, and one it reads is shown, held by the island still.
 */
export function lending<T, Input>(value: Wire<T, Input>): Wire<T, Input> {
	return {
		encode(writer: Writer, lent: Input): undefined {
			writer.lending += 1;
			try {
				value.encode(writer, lent);
			} finally {
				writer.lending -= 1;
			}
		},
		decode: (reader: Reader): T => shown(reader, value),
	};
}
