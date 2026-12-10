// The codecs of the set operations in a worker's message. Each borrows two sets, so a copy holds
// what it has left of each and copies of the sets it searches, made by their codecs, which call
// none of the program's code: a tree's by how far each walk stands and the strategy Rust picked,
// a hash set's by the walks it chains and the set each keeps or leaves out the elements of.
import {
	cloneDifference,
	cloneIntersection,
	cloneSymmetricDifference,
	cloneUnion,
	Difference,
	Intersection,
	Merge,
	SymmetricDifference,
	Union,
} from "../../collections/btree-set/operations.ts";
import type { BTreeSet } from "../../collections/btree-set/btree-set.ts";
import {
	cloneDifference as cloneHashDifference,
	type HashSet,
	isMembership,
	membership,
} from "../../collections/hash-set/hash-set.ts";
import { cloneArray } from "../../iter/clone.ts";
import { ArrayIter, ChainIter, FilterIter, type Iter } from "../../iter/iter.ts";
import type { Location } from "../../lang/location.ts";
import { panic } from "../../lang/panic.ts";
import type { Option } from "../../option/option.ts";
import { names, option, type Reader, readU8, type Wire, type Writer, writeU8 } from "../wire.ts";
import { arrayIter } from "./array.ts";
import type { Adapted } from "./items.ts";

function unheld(kind: string): never {
	return panic(`rydshift: a worker's message holds as ${kind} an iterator of another kind`);
}

/** What a tree's operation peeked at, or that it has not. */
function peeked<T>(element: Wire<T>): Wire<Option<T> | undefined> {
	const held = option(element);
	return {
		encode(writer, value) {
			writeU8(writer, value === undefined ? 0 : 1);
			if (value !== undefined) held.encode(writer, value);
		},
		decode: (reader) => (readU8(reader) === 0 ? undefined : held.decode(reader)),
	};
}

const DIFFERENCES = names(["iterate", "search", "stitch"]);
const INTERSECTIONS = names(["answer", "search", "stitch"]);
const SIDES = names(["a", "b"]);

/** `btree_set::Difference`: its strategy, what it has left of its own set, the other set, the other's walk, and what it peeked at. */
export function btreeDifference<T>(element: Wire<T>, set: Wire<BTreeSet<T>>): Adapted<T> {
	const elements = arrayIter(element, undefined);
	const ahead = peeked(element);
	return {
		holds: (value) => value instanceof Difference,
		write(writer, value) {
			if (!(value instanceof Difference)) return unheld("a tree's difference");
			DIFFERENCES.encode(writer, value.kind);
			elements.encode(writer, value.own);
			set.encode(writer, value.other);
			elements.encode(writer, value.others);
			ahead.encode(writer, value.peeked);
		},
		read(reader) {
			const kind = DIFFERENCES.decode(reader);
			const own = elements.decode(reader);
			const other = set.decode(reader);
			const made = new Difference(kind, own, other, elements.decode(reader));
			made.peeked = ahead.decode(reader);
			return made;
		},
		clone: (value, at) => (value instanceof Difference ? cloneDifference<T>().clone(value, at) : undefined),
	};
}

/** `btree_set::Intersection`: its strategy, its answer, the smaller set's walk, the larger set, and the larger's walk. */
export function btreeIntersection<T>(element: Wire<T>, set: Wire<BTreeSet<T>>): Adapted<T> {
	const elements = arrayIter(element, undefined);
	const answer = option(element);
	return {
		holds: (value) => value instanceof Intersection,
		write(writer, value) {
			if (!(value instanceof Intersection)) return unheld("a tree's intersection");
			INTERSECTIONS.encode(writer, value.kind);
			answer.encode(writer, value.answer);
			elements.encode(writer, value.small);
			set.encode(writer, value.large);
			elements.encode(writer, value.others);
		},
		read(reader) {
			const kind = INTERSECTIONS.decode(reader);
			const held = answer.decode(reader);
			const small = elements.decode(reader);
			const large = set.decode(reader);
			return new Intersection(kind, held, small, large, elements.decode(reader));
		},
		clone: (value, at) => (value instanceof Intersection ? cloneIntersection<T>().clone(value, at) : undefined),
	};
}

/** Two walks in step: the set they compare by, each walk, and the element held back from either. */
function merge<T>(element: Wire<T>, set: Wire<BTreeSet<T>>): Wire<Merge<T>> {
	const elements = arrayIter(element, undefined);
	return {
		encode(writer, value) {
			set.encode(writer, value.set);
			elements.encode(writer, value.first);
			elements.encode(writer, value.second);
			const held = value.peeked;
			writeU8(writer, held === null ? 0 : 1);
			if (held !== null) {
				SIDES.encode(writer, held.side);
				element.encode(writer, held.value);
			}
		},
		decode(reader) {
			const compared = set.decode(reader);
			const first = elements.decode(reader);
			const made = new Merge(compared, first, elements.decode(reader));
			if (readU8(reader) === 1) {
				const side = SIDES.decode(reader);
				made.peeked = { side, value: element.decode(reader) };
			}
			return made;
		},
	};
}

/** `btree_set::Union`: its walks in step. */
export function btreeUnion<T>(element: Wire<T>, set: Wire<BTreeSet<T>>): Adapted<T> {
	const merged = merge(element, set);
	return {
		holds: (value) => value instanceof Union,
		write(writer, value) {
			if (!(value instanceof Union)) return unheld("a tree's union");
			merged.encode(writer, value.merge);
		},
		read: (reader) => new Union(merged.decode(reader)),
		clone: (value, at) => (value instanceof Union ? cloneUnion<T>().clone(value, at) : undefined),
	};
}

/** `btree_set::SymmetricDifference`: its walks in step. */
export function btreeSymmetricDifference<T>(element: Wire<T>, set: Wire<BTreeSet<T>>): Adapted<T> {
	const merged = merge(element, set);
	return {
		holds: (value) => value instanceof SymmetricDifference,
		write(writer, value) {
			if (!(value instanceof SymmetricDifference)) return unheld("a tree's symmetric difference");
			merged.encode(writer, value.merge);
		},
		read: (reader) => new SymmetricDifference(merged.decode(reader)),
		clone: (value, at) => (value instanceof SymmetricDifference ? cloneSymmetricDifference<T>().clone(value, at) : undefined),
	};
}

// Which part of a hash set's operation a walk is, by the byte it crosses as.
const ELEMENTS = 0;
const KEPT = 1;
const CHAINED = 2;

/**
 * A hash set's `Difference`, `Intersection`, `Union` or `SymmetricDifference`: a walk of a set's
 * elements, a walk kept to or clear of another set's, or two of those in turn, each half while it
 * holds one.
 */
export function hashSetOperation<T, S>(element: Wire<T>, set: Wire<HashSet<T, S>>): Adapted<T> {
	const elements = arrayIter(element, undefined);
	const write = (writer: Writer, value: Iter<T> | null): undefined => {
		if (value === null) {
			writeU8(writer, 3);
		} else if (value instanceof ArrayIter) {
			writeU8(writer, ELEMENTS);
			elements.encode(writer, value);
		} else if (value instanceof FilterIter && isMembership<T, S>(value.predicate)) {
			writeU8(writer, KEPT);
			writeU8(writer, value.predicate.held ? 1 : 0);
			set.encode(writer, value.predicate.set);
			write(writer, value.source);
		} else if (value instanceof ChainIter) {
			writeU8(writer, CHAINED);
			write(writer, value.first);
			write(writer, value.second);
		} else {
			unheld("a hash set's operation");
		}
	};
	const read = (reader: Reader): Iter<T> | null => {
		const part = readU8(reader);
		switch (part) {
			case ELEMENTS:
				return elements.decode(reader);
			case KEPT: {
				const held = readU8(reader) === 1;
				const searched = set.decode(reader);
				const walked = read(reader) ?? panic("rydshift: a worker's message holds a hash set's operation that walks nothing");
				return new FilterIter(walked, membership(searched, held));
			}
			case CHAINED: {
				const first = read(reader);
				return new ChainIter(first, read(reader));
			}
			case 3:
				return null;
			default:
				return panic(`rydshift: a worker's message holds a hash set's operation of no part there is (${part})`);
		}
	};
	// A clone of each part, as Rust's clones a union's walk and difference, or two differences.
	const cloned = (value: Iter<T> | null, at: Location | undefined): Iter<T> | undefined => {
		if (value === null) return undefined;
		if (value instanceof ArrayIter) return cloneArray<T>().clone(value, at);
		if (value instanceof FilterIter) return cloneHashDifference<T>().clone(value, at);
		if (value instanceof ChainIter) return new ChainIter(cloned(value.first, at) ?? null, cloned(value.second, at) ?? null);
		return undefined;
	};
	return {
		holds: (value) => value instanceof ChainIter || (value instanceof FilterIter && isMembership(value.predicate)),
		write: (writer, value) => write(writer, value),
		read: (reader) => read(reader) ?? panic("rydshift: a worker's message holds a hash set's operation that walks nothing"),
		clone: (value, at) => cloned(value, at),
	};
}
