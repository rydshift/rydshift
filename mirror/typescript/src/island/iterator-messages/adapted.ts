// The codecs of the adapters whose sources yield items of other types than their own, in a worker's
// message: `Zip`, `Enumerate` by how the crate holds `usize`, `Cloned` and `Copied`. Each is handed
// what crosses of its sources' items, and is one of the adapters its own items may be made by.
import { copied, enumerate, enumerateWide } from "../../iter/adapters.ts";
import { cloneChain, cloneCopied, cloneCrossedEnumerate, cloneCrossedText, cloneEnumerate, cloneZip } from "../../iter/clone.ts";
import { ChainIter, ClonedIter, CopiedIter, CrossedIter, EnumerateIter, type Iter, TextIter, ZipIter } from "../../iter/iter.ts";
import { panic } from "../../lang/panic.ts";
import type { Clone } from "../../lang/traits.ts";
import { steppedClone } from "./clone.ts";
import { characterLength } from "../../str/utf8.ts";
import { text } from "../text-wire.ts";
import { of, type Reader, readU32, type Writer, writeLength } from "../wire.ts";
import { type Adapted, type Items, readCount, writeCount } from "./items.ts";
import { steppedIter } from "./stepped.ts";

function unheld(kind: string): never {
	return panic(`rydshift: a worker's message holds as ${kind} an iterator of another kind`);
}

/** `Zip<A, B>`: how far it has read by position and how far it reads, then each side. */
export function zipped<A, B>(left: Items<A>, right: Items<B>): Adapted<[A, B]> {
	const leftWire = steppedIter(left);
	const rightWire = steppedIter(right);
	return {
		holds: (value) => value instanceof ZipIter,
		write(writer, value) {
			if (!(value instanceof ZipIter)) return unheld("a zip");
			writeCount(writer, value.index);
			writeCount(writer, value.length);
			leftWire.encode(writer, value.left);
			rightWire.encode(writer, value.right);
		},
		read(reader) {
			const index = readCount(reader);
			const length = readCount(reader);
			const leftSource = leftWire.decode(reader);
			const made = new ZipIter(leftSource, rightWire.decode(reader), left.drop);
			made.index = index;
			made.length = length;
			return made;
		},
		clone: (value, at) => (value instanceof ZipIter ? cloneZip(steppedClone(left), steppedClone(right)).clone(value, at) : undefined),
	};
}

/** `Enumerate<I>` of a crate that holds `usize` as a number: the count of its next item, then its source. */
export function enumerated<T>(source: Items<T>): Adapted<[number, T]> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof EnumerateIter,
		write(writer, value) {
			if (!(value instanceof EnumerateIter)) return unheld("an enumeration");
			writeCount(writer, value.index);
			wire.encode(writer, value.source);
		},
		read(reader) {
			const index = readCount(reader);
			const made = enumerate(wire.decode(reader));
			made.index = index;
			return made;
		},
		clone: (value, at) => (value instanceof EnumerateIter ? cloneEnumerate(steppedClone(source)).clone(value, at) : undefined),
	};
}

/** `Enumerate<I>` of a crate that holds `usize` as a bigint. */
export function enumeratedWide<T>(source: Items<T>): Adapted<[bigint, T]> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof EnumerateIter,
		write(writer, value) {
			if (!(value instanceof EnumerateIter)) return unheld("an enumeration");
			writeCount(writer, value.index);
			wire.encode(writer, value.source);
		},
		read(reader) {
			const index = readCount(reader);
			const made = enumerateWide(wire.decode(reader));
			made.index = index;
			return made;
		},
		clone: (value, at) =>
			value instanceof EnumerateIter ? cloneEnumerate<T, bigint>(steppedClone(source)).clone(value, at) : undefined,
	};
}

/**
 * `Enumerate<I>` of a crate that holds `usize` exactly: the runtime's enumeration, whose items
 * cross into the crate as `convert` makes them.
 */
export function enumeratedCrossed<T, U>(source: Items<T>, convert: (item: [number, T]) => U): Adapted<U> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof CrossedIter && value.source instanceof EnumerateIter,
		write(writer, value) {
			if (!(value instanceof CrossedIter) || !(value.source instanceof EnumerateIter)) return unheld("an enumeration");
			writeCount(writer, value.source.index);
			wire.encode(writer, value.source.source);
		},
		read(reader) {
			const index = readCount(reader);
			const made = enumerate(wire.decode(reader));
			made.index = index;
			return new CrossedIter(made, convert);
		},
		clone: (value, at) =>
			value instanceof CrossedIter && value.source instanceof EnumerateIter
				? cloneCrossedEnumerate<T, U>(steppedClone(source)).clone(value, at)
				: undefined,
	};
}

/** What a text's iterator of each character beside the byte it starts at has left, as the runtime counts them. */
const charIndices = of<TextIter<[number, string]>>({
	encode(writer: Writer, value: TextIter<[number, string]>) {
		const left = value.items.slice(value.front, value.back);
		writeLength(writer, left.length);
		for (const [offset, character] of left) {
			writeCount(writer, offset);
			text.encode(writer, character);
		}
	},
	decode(reader: Reader) {
		const count = readU32(reader);
		const left: Array<[number, string]> = [];
		for (let index = 0; index < count; index += 1) {
			const offset = readCount(reader);
			left.push([offset, text.decode(reader)]);
		}
		return new TextIter(left, left.map(([, character]) => characterLength(character)));
	},
});

/**
 * `CharIndices` of a crate that holds `usize` exactly: the runtime's, whose items cross into the
 * crate as `convert` makes them.
 */
export function charIndicesCrossed<U>(convert: (item: [number, string]) => U): Adapted<U> {
	return {
		holds: (value) => value instanceof CrossedIter && value.source instanceof TextIter,
		write(writer, value) {
			if (!(value instanceof CrossedIter) || !(value.source instanceof TextIter)) return unheld("a text's iterator");
			charIndices.encode(writer, value.source);
		},
		read: (reader) => new CrossedIter(charIndices.decode(reader), convert),
		clone: (value, at) =>
			value instanceof CrossedIter && value.source instanceof TextIter ? cloneCrossedText<[number, string], U>().clone(value, at) : undefined,
	};
}

/** `Cloned<I>`: its source, whose items are what `clone` clones. */
export function clonedItems<T>(source: Items<T>, clone: Clone<T>): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof ClonedIter,
		write(writer, value) {
			if (!(value instanceof ClonedIter)) return unheld("a clone of items");
			wire.encode(writer, value.source);
		},
		read: (reader) => new ClonedIter(wire.decode(reader), clone),
		clone: (value, at) => (value instanceof ClonedIter ? cloneCopied(steppedClone(source)).clone(value, at) : undefined),
	};
}

/** `Copied<I>`: its source, whose items `copy` copies where a copy is not the value itself. */
export function copiedItems<T>(source: Items<T>, copy: ((value: T) => T) | undefined): Adapted<T> {
	const wire = steppedIter(source);
	return {
		holds: (value) => value instanceof CopiedIter,
		write(writer, value) {
			if (!(value instanceof CopiedIter)) return unheld("a copy of items");
			wire.encode(writer, value.source);
		},
		read: (reader): Iter<T> => copied(wire.decode(reader), copy),
		clone: (value, at) => (value instanceof CopiedIter ? cloneCopied(steppedClone(source)).clone(value, at) : undefined),
	};
}

/**
 * `Chain<A, B>`: each half while it holds one, each by the codec of its own sources, which the
 * other's need not share.
 */
export function chained<T>(first: Items<T>, second: Items<T>): Adapted<T> {
	const firstWire = steppedIter(first);
	const secondWire = steppedIter(second);
	const writeHalf = (writer: Writer, wire: typeof firstWire, held: Iter<T> | null): undefined => {
		writeLength(writer, held === null ? 0 : 1);
		if (held !== null) wire.encode(writer, held);
	};
	const readHalf = (reader: Reader, wire: typeof firstWire): Iter<T> | null => (readU32(reader) === 1 ? wire.decode(reader) : null);
	return {
		holds: (value) => value instanceof ChainIter,
		write(writer, value) {
			if (!(value instanceof ChainIter)) return unheld("a chain");
			writeHalf(writer, firstWire, value.first);
			writeHalf(writer, secondWire, value.second);
		},
		read(reader) {
			const held = readHalf(reader, firstWire);
			return new ChainIter(held, readHalf(reader, secondWire));
		},
		clone: (value, at) => (value instanceof ChainIter ? cloneChain(steppedClone(first), steppedClone(second)).clone(value, at) : undefined),
	};
}
