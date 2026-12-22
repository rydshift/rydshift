// The codecs of the iterators of operating-system text in a worker's message: a path's
// components, their text and its ancestors, the paths a variable lists, and the process's
// arguments and variables, each what it has left. Text the program holds as strings is made
// again held as it holds them.
import { Args, ArgsOs, SplitPaths, type StringHolding, Vars, VarsOs } from "../../env/iterators.ts";
import { Ancestors, Components, componentsAt, PathIter } from "../../path/components.ts";
import type { Component } from "../../path/components.ts";
import type { OsBytes } from "../../path/os-str.ts";
import { panic } from "../../lang/panic.ts";
import { u8 } from "../codec.ts";
import { osBytes } from "../paths.ts";
import { option, readU32, readU8, type Reader, type Wire, type Writer, writeLength, writeU8 } from "../wire.ts";
import { vec } from "../runs.ts";
import type { Adapted } from "./items.ts";
import { readCount, writeCount } from "./items.ts";

function unheld(kind: string): never {
	return panic(`rydshift: a worker's message holds as ${kind} an iterator of another kind`);
}

const pathBytes = vec(u8);

/** A path's components: its bytes, what is left of them and the state of each end. */
const componentsWire: Wire<Components> = {
	encode(writer: Writer, value: Components) {
		pathBytes.encode(writer, Array.from(value.path));
		writeCount(writer, value.start);
		writeCount(writer, value.end);
		writeU8(writer, value.hasPhysicalRoot ? 1 : 0);
		writeU8(writer, value.front);
		writeU8(writer, value.back);
	},
	decode(reader: Reader) {
		const path = pathBytes.decode(reader);
		const start = readCount(reader);
		const end = readCount(reader);
		const rooted = readU8(reader) === 1;
		const front = readU8(reader);
		return componentsAt(path, start, end, rooted, front, readU8(reader));
	},
};

export function pathComponents(): Adapted<Component> {
	return {
		holds: (value) => value instanceof Components,
		write(writer, value) {
			if (!(value instanceof Components)) return unheld("a path's components");
			componentsWire.encode(writer, value);
		},
		read: (reader) => componentsWire.decode(reader),
		clone: (value) => (value instanceof Components ? value.clone() : undefined),
	};
}

export function pathIter(): Adapted<OsBytes> {
	return {
		holds: (value) => value instanceof PathIter,
		write(writer, value) {
			if (!(value instanceof PathIter)) return unheld("a path's iterator");
			componentsWire.encode(writer, value.inner);
		},
		read: (reader) => new PathIter(componentsWire.decode(reader)),
		clone: (value) => (value instanceof PathIter ? value.clone() : undefined),
	};
}

const following = option(osBytes);

export function pathAncestors(): Adapted<OsBytes> {
	return {
		holds: (value) => value instanceof Ancestors,
		write(writer, value) {
			if (!(value instanceof Ancestors)) return unheld("a path's ancestors");
			following.encode(writer, value.following);
		},
		read: (reader) => new Ancestors(following.decode(reader)),
		clone: (value) => (value instanceof Ancestors ? new Ancestors(value.following) : undefined),
	};
}

export function splitPaths(): Adapted<OsBytes> {
	return {
		holds: (value) => value instanceof SplitPaths,
		write(writer, value) {
			if (!(value instanceof SplitPaths)) return unheld("a variable's paths");
			writeU8(writer, value.remaining === null ? 0 : 1);
			if (value.remaining !== null) osBytes.encode(writer, value.remaining);
		},
		read: (reader) => new SplitPaths(readU8(reader) === 1 ? osBytes.decode(reader) : null),
		clone: (value) => (value instanceof SplitPaths ? new SplitPaths(value.remaining) : undefined),
	};
}

function writeTexts(writer: Writer, texts: readonly OsBytes[]): undefined {
	writeLength(writer, texts.length);
	for (const held of texts) osBytes.encode(writer, held);
}

function readTexts(reader: Reader): OsBytes[] {
	const count = readU32(reader);
	const texts: OsBytes[] = [];
	for (let index = 0; index < count; index += 1) texts.push(osBytes.decode(reader));
	return texts;
}

function writePairs(writer: Writer, pairs: readonly [OsBytes, OsBytes][]): undefined {
	writeLength(writer, pairs.length);
	for (const [key, value] of pairs) {
		osBytes.encode(writer, key);
		osBytes.encode(writer, value);
	}
}

function readPairs(reader: Reader): [OsBytes, OsBytes][] {
	const count = readU32(reader);
	const pairs: [OsBytes, OsBytes][] = [];
	for (let index = 0; index < count; index += 1) {
		const key = osBytes.decode(reader);
		pairs.push([key, osBytes.decode(reader)]);
	}
	return pairs;
}

export function argsOs(): Adapted<OsBytes> {
	return {
		holds: (value) => value instanceof ArgsOs,
		write(writer, value) {
			if (!(value instanceof ArgsOs)) return unheld("the process's arguments");
			writeTexts(writer, value.remaining);
		},
		read: (reader) => new ArgsOs(readTexts(reader)),
		clone: () => undefined,
	};
}

export function args<T>(holding: StringHolding<T>): Adapted<T> {
	return {
		holds: (value) => value instanceof Args,
		write(writer, value) {
			if (!(value instanceof Args)) return unheld("the process's arguments");
			writeTexts(writer, value.inner.remaining);
		},
		read: (reader) => new Args(new ArgsOs(readTexts(reader)), holding),
		clone: () => undefined,
	};
}

export function varsOs(): Adapted<[OsBytes, OsBytes]> {
	return {
		holds: (value) => value instanceof VarsOs,
		write(writer, value) {
			if (!(value instanceof VarsOs)) return unheld("the process's variables");
			writePairs(writer, value.remaining);
		},
		read: (reader) => new VarsOs(readPairs(reader)),
		clone: () => undefined,
	};
}

export function vars<T>(holding: StringHolding<T>): Adapted<[T, T]> {
	return {
		holds: (value) => value instanceof Vars,
		write(writer, value) {
			if (!(value instanceof Vars)) return unheld("the process's variables");
			writePairs(writer, value.inner.remaining);
		},
		read: (reader) => new Vars(new VarsOs(readPairs(reader)), holding),
		clone: () => undefined,
	};
}
