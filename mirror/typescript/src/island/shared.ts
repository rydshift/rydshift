// An `Rc` or an `Arc` whose value crosses as bytes is one allocation the program and an island
// share, by a link either names it by: the program makes links with the top bit clear, the island
// with it set. Each side keeps a copy of the value, and the island holds a reference for each the
// program holds, so the counts, `get_mut` and the drop are Rust's (`wire/shared.rs` of the
// island's codec). The program tells it of each reference it makes or lets go of. It hands one
// over as its link, whether it lends it for the call, the strong and weak references it holds
// besides the one it hands over, which the island reads only of a link it has not read before, and
// the value; the island gives one as its link and the value, and shows one behind a shared
// reference the same way, which the program reads without holding. A side that holds no strong
// reference takes the value it is handed.

import { type Allocation, type Change, handedOver, type Link, Rc } from "../rc/rc.ts";
import { begin, entryName, type Instance, type Island, send } from "./island.ts";
import { finish, type Reader, readU64, readU8, type Wire, type Writer, writeU64, writeU8 } from "./wire.ts";

/** The links of the allocations one island's crate shares with the program. */
class Links {
	/** Each link's allocation, while the program holds anything of it. */
	readonly allocations = new Map<bigint, WeakRef<Allocation<unknown>>>();
	/** The number of the next link the program makes. */
	next = 0n;
}

const ISLAND_LINK = 1n << 63n;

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

/** The island's half of an allocation the program shares with it. */
class IslandLink implements Link {
	constructor(
		readonly island: Island,
		readonly id: bigint,
	) {}

	/** Calls the support's export `name` with the link and `change`, and reads its answer. */
	private asked<Answer>(name: string, change: Change | null, read: (reader: Reader) => Answer): Answer {
		const writer = begin();
		writeU64(writer, this.id);
		if (change !== null) writeU8(writer, change);
		const reader = send(this.island, entryName(this.island, name), writer);
		const answer = read(reader);
		finish(reader);
		return answer;
	}

	changed(change: Change): boolean {
		return this.asked("shared_hold", change, (reader) => readU8(reader) === 1);
	}

	counts(): { strong: number; weak: number } {
		return this.asked("shared_counts", null, (reader) => {
			const strong = Number(readU64(reader));
			return { strong, weak: Number(readU64(reader)) };
		});
	}

	upgrade(): boolean {
		return this.asked("shared_upgrade", null, (reader) => readU8(reader) === 1);
	}
}

/** Whether `link` is of `island`'s crate. */
function linkedTo(link: Link, island: Island): link is IslandLink {
	return link instanceof IslandLink && link.island.instance === island.instance && link.island.key === island.key;
}

/**
 * Whether `allocation` is linked to `island`'s crate, where its link names it: the island holds
 * the allocation of a link at one type, the type of every value that crosses by it.
 */
function named<T>(allocation: Allocation<unknown> | undefined, island: Island): allocation is Allocation<T> {
	return allocation?.link !== undefined && linkedTo(allocation.link, island);
}

/** The link of `allocation` to `island`, made where it has none. */
function linkOf<T>(island: Island, allocation: Allocation<T>): IslandLink {
	const link = allocation.link;
	if (link === undefined) {
		const links = linksOf(island);
		const made = new IslandLink(island, links.next);
		links.next = (links.next + 1n) & (ISLAND_LINK - 1n);
		links.allocations.set(made.id, new WeakRef(allocation));
		allocation.link = made;
		return made;
	}
	if (!linkedTo(link, island)) {
		throw new Error("an allocation shared with one island's crate crossed to another's");
	}
	return link;
}

/**
 * The codec of an `Rc` or an `Arc` whose value crosses by `value`, to and from `island`. A
 * reference written while the writer lends is the program's again once the call is over.
 */
export function shared<T>(island: Island, value: Wire<T>): Wire<Rc<T>> {
	return {
		encode(writer: Writer, handed: Rc<T>): undefined {
			const allocation = handed.allocation;
			const link = linkOf(island, allocation);
			const lent = writer.lending > 0;
			writeU64(writer, link.id);
			writeU8(writer, lent ? 1 : 0);
			// Those it holds besides the one it hands over, which it lends or moves.
			writeU64(writer, BigInt(allocation.strong - 1));
			writeU64(writer, BigInt(allocation.weak));
			if (!lent) handedOver(handed);
			value.encode(writer, allocation.value);
		},
		decode(reader: Reader): Rc<T> {
			const id = readU64(reader);
			const read = value.decode(reader);
			// One shown by a shared reference is read through it, and none of it is the program's.
			const made = reader.showing > 0 ? 0 : 1;
			const links = linksOf(island);
			const found = links.allocations.get(id)?.deref();
			if (named<T>(found, island)) {
				// A value the program held no strong reference to is the island's as it is.
				if (found.strong === 0) found.value = read;
				found.strong += made;
				return new Rc(found);
			}
			const allocation: Allocation<T> = { value: read, strong: made, weak: 0 };
			allocation.link = new IslandLink(island, id);
			links.allocations.set(id, new WeakRef(allocation));
			return new Rc(allocation);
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
		decode(reader: Reader): T {
			reader.showing += 1;
			try {
				return value.decode(reader);
			} finally {
				reader.showing -= 1;
			}
		},
	};
}
