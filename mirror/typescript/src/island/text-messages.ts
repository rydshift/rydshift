// The codecs of a search of text in a worker's message: the text, the pattern, and where the
// searcher stands from either end, which a search made again of them continues from; a split as
// its searcher and how far it has split, and the words and the lines of text as their split.
import { isRustWhitespace } from "../char/char.ts";
import { panic } from "../lang/panic.ts";
import {
	cloneCrossedMatchIndices,
	cloneStrMatchIndices,
	cloneStrMatchIndicesWide,
	cloneStrPieces,
	SplitAsciiWhitespace,
	SplitPieces,
	SplitWhitespace,
	splitAsciiWhitespace,
	StrLines,
	StrMatches,
	StrMatchIndices,
	StrMatchIndicesWide,
	StrSplit,
} from "../str/pieces.ts";
import { CrossedIter } from "../iter/iter.ts";
import { arrayOf } from "../vec/indexing.ts";
import { Pieces } from "../vec/pieces.ts";
import { CharSearcher, type ManyChars, MultiCharEqSearcher, type Searcher, utf8 } from "../str/searchers.ts";
import { StrSearcher } from "../str/str-searcher.ts";
import { charIndices } from "../str/iterators.ts";
import { type Adapted, readCount, writeCount } from "./iterator-messages/items.ts";
import { of, type Reader, readU32, readU8, text, type Wire, type Writer, writeLength, writeU8 } from "./wire.ts";

/** A predicate a search of many characters calls, which crosses as the program's function does. */
type Predicate = (character: string) => boolean;

// Which searcher a search is, by the byte it crosses as.
const CHAR = 0;
const STR = 1;
const MANY = 2;

const MANY_KINDS: readonly ManyChars[] = ["array", "arrayRef", "slice", "predicate"];

// Which split of text, or search of what a pattern matches, one is, by the byte it crosses as.
const SPLIT = 0;
const WORDS = 1;
const LINES = 2;
const MATCHES = 3;
const ASCII_WORDS = 4;

function writeFlag(writer: Writer, flag: boolean): undefined {
	writeU8(writer, flag ? 1 : 0);
}

function readFlag(reader: Reader): boolean {
	return readU8(reader) === 1;
}

/** A count that may be none: a two-way search's memory of a long period, a split's limit. */
function writeHeldCount(writer: Writer, count: number | null | undefined): undefined {
	writeFlag(writer, count !== null && count !== undefined);
	if (count !== null && count !== undefined) writeCount(writer, count);
}

function readHeldCount(reader: Reader): number | null {
	return readFlag(reader) ? readCount(reader) : null;
}

/**
 * A searcher of text: the text, its pattern and where it stands. `predicate` writes the function
 * a search by a predicate calls, or none where no such search crosses.
 */
export function searcher(predicate: Wire<Predicate> | undefined): Wire<Searcher> {
	return of<Searcher>({
		encode(writer, value) {
			if (value instanceof CharSearcher) {
				writeU8(writer, CHAR);
				text.encode(writer, value.haystack);
				text.encode(writer, value.needle);
				writeCount(writer, value.finger);
				writeCount(writer, value.fingerBack);
			} else if (value instanceof StrSearcher) {
				writeU8(writer, STR);
				text.encode(writer, value.haystack);
				text.encode(writer, value.needle);
				const searching = value.searching;
				switch (searching.kind) {
					case "empty":
						writeU8(writer, 0);
						writeCount(writer, searching.position);
						writeCount(writer, searching.end);
						writeFlag(writer, searching.matchForward);
						writeFlag(writer, searching.matchBackward);
						writeFlag(writer, searching.finished);
						break;
					case "byte":
						writeU8(writer, 1);
						writeCount(writer, searching.position);
						writeCount(writer, searching.end);
						break;
					case "twoWay":
						writeU8(writer, 2);
						writeCount(writer, searching.searcher.position);
						writeCount(writer, searching.searcher.end);
						writeHeldCount(writer, searching.searcher.memory);
						writeHeldCount(writer, searching.searcher.memoryBack);
						break;
				}
			} else if (value instanceof MultiCharEqSearcher) {
				writeU8(writer, MANY);
				text.encode(writer, value.haystack);
				writeU8(writer, MANY_KINDS.indexOf(value.kind));
				writeLength(writer, value.needles.length);
				for (const needle of value.needles) text.encode(writer, needle);
				writeCount(writer, value.indices.front);
				writeCount(writer, value.indices.back);
				writeCount(writer, value.indices.bytesLeft);
				if (value.kind === "predicate") {
					if (predicate === undefined) return panic("rydshift: a worker's message holds a search by a predicate no codec was handed of");
					predicate.encode(writer, value.matches);
				}
			} else {
				return panic("rydshift: a worker's message holds a search of text of no kind there is");
			}
		},
		decode(reader) {
			const kind = readU8(reader);
			const haystack = text.decode(reader);
			const bytes = utf8(haystack);
			if (kind === CHAR) {
				const made = new CharSearcher(haystack, bytes, text.decode(reader));
				made.finger = readCount(reader);
				made.fingerBack = readCount(reader);
				return made;
			}
			if (kind === STR) {
				const made = new StrSearcher(haystack, bytes, text.decode(reader));
				const searching = readU8(reader);
				const position = readCount(reader);
				const end = readCount(reader);
				if (searching === 0 && made.searching.kind === "empty") {
					made.searching = {
						kind: "empty",
						position,
						end,
						matchForward: readFlag(reader),
						matchBackward: readFlag(reader),
						finished: readFlag(reader),
					};
				} else if (searching === 1 && made.searching.kind === "byte") {
					made.searching = { kind: "byte", byte: made.searching.byte, position, end };
				} else if (searching === 2 && made.searching.kind === "twoWay") {
					const twoWay = made.searching.searcher;
					twoWay.position = position;
					twoWay.end = end;
					twoWay.memory = readHeldCount(reader);
					twoWay.memoryBack = readHeldCount(reader);
				} else {
					return panic("rydshift: a worker's message holds a search of text whose state its needle does not have");
				}
				return made;
			}
			if (kind === MANY) {
				const many = MANY_KINDS[readU8(reader)];
				if (many === undefined) return panic("rydshift: a worker's message holds a search of characters of no kind there is");
				const count = readU32(reader);
				const needles: string[] = [];
				for (let index = 0; index < count; index += 1) needles.push(text.decode(reader));
				const indices = charIndices(haystack);
				indices.front = readCount(reader);
				indices.back = readCount(reader);
				indices.bytesLeft = readCount(reader);
				let matches: Predicate = (character) => needles.includes(character);
				if (many === "predicate") {
					if (predicate === undefined) return panic("rydshift: a worker's message holds a search by a predicate no codec was handed of");
					matches = predicate.decode(reader);
				}
				return new MultiCharEqSearcher(haystack, bytes, matches, many, needles, indices);
			}
			return panic(`rydshift: a worker's message holds a search of text of no kind there is (${kind})`);
		},
	});
}

/** A split of text: its searcher, how far it has split from either end, and how it splits. */
export function strSplit(predicate: Wire<Predicate> | undefined): Wire<StrSplit> {
	const searching = searcher(predicate);
	return of<StrSplit>({
		encode(writer, value) {
			const pieces = value.pieces;
			searching.encode(writer, pieces.matcher);
			writeFlag(writer, pieces.trailing);
			writeCount(writer, pieces.start);
			writeCount(writer, pieces.end);
			writeFlag(writer, pieces.allowTrailingEmpty);
			writeFlag(writer, pieces.finished);
			writeFlag(writer, value.backward);
			writeFlag(writer, value.inclusive);
			writeHeldCount(writer, value.limit);
		},
		decode(reader) {
			const matcher = searching.decode(reader);
			const pieces = new SplitPieces(matcher, readFlag(reader));
			pieces.start = readCount(reader);
			pieces.end = readCount(reader);
			pieces.allowTrailingEmpty = readFlag(reader);
			pieces.finished = readFlag(reader);
			const backward = readFlag(reader);
			const inclusive = readFlag(reader);
			const limit = readHeldCount(reader);
			return new StrSplit(pieces, backward, inclusive, limit ?? undefined);
		},
	});
}

/** What a split at whitespace calls: the runtime's own, on both sides. */
const whitespace: Wire<Predicate> = of<Predicate>({
	encode: () => undefined,
	decode: () => isRustWhitespace,
});

const whitespaceSplit = strSplit(whitespace);

const linesSplit = strSplit(undefined);

/** `SplitWhitespace`: its split at whitespace. */
export const splitWhitespace: Wire<SplitWhitespace> = of<SplitWhitespace>({
	encode: (writer, value) => whitespaceSplit.encode(writer, value.split),
	decode: (reader) => new SplitWhitespace(whitespaceSplit.decode(reader)),
});

/** `Lines`: its split after each line's end. */
export const lines: Wire<StrLines> = of<StrLines>({
	encode: (writer, value) => linesSplit.encode(writer, value.split),
	decode: (reader) => new StrLines(linesSplit.decode(reader)),
});

/** What a search's matches are: its searcher, and the end it takes them from. */
const matchesOf = of<StrMatches>({
	encode(writer, value) {
		patternless.encode(writer, value.matcher);
		writeFlag(writer, value.backward);
	},
	decode(reader) {
		const matcher = patternless.decode(reader);
		return new StrMatches(matcher, readFlag(reader));
	},
});

const patternless = searcher(undefined);

/** `SplitAsciiWhitespace`: the bytes it splits, and where its split of them stands. */
const asciiWords = of<SplitAsciiWhitespace>({
	encode(writer, value) {
		if (!(value.runs instanceof Pieces)) return panic("rydshift: a split at ASCII whitespace holds no split of its bytes");
		const at = value.runs.at;
		const bytes: readonly number[] = arrayOf(at.values);
		writeLength(writer, bytes.length);
		for (const byte of bytes) writeU8(writer, byte);
		writeCount(writer, at.start);
		writeCount(writer, at.end);
		writeFlag(writer, at.finished);
		writeHeldCount(writer, at.left);
	},
	decode(reader) {
		const count = readU32(reader);
		const bytes = new Uint8Array(count);
		for (let index = 0; index < count; index += 1) bytes[index] = readU8(reader);
		const made = splitAsciiWhitespace(new TextDecoder("utf-8", { ignoreBOM: true }).decode(bytes));
		const start = readCount(reader);
		const end = readCount(reader);
		const finished = readFlag(reader);
		const left = readHeldCount(reader) ?? undefined;
		if (!(made.runs instanceof Pieces)) return panic("rydshift: a split at ASCII whitespace holds no split of its bytes");
		made.runs.resume({ values: made.runs.at.values, start, end, finished, left });
		return made;
	},
});

/** Whether `value` is a split of text, or a search of what a pattern matches in it. */
function isTextSearch(value: unknown): value is StrSplit | SplitWhitespace | StrLines | StrMatches | SplitAsciiWhitespace {
	return value instanceof StrSplit
		|| value instanceof SplitWhitespace
		|| value instanceof StrLines
		|| value instanceof StrMatches
		|| value instanceof SplitAsciiWhitespace;
}

/**
 * The searches of text a stepped iterator of pieces of text may be: a split by a pattern no
 * predicate is, at whitespace, after each line, what a pattern matches, and at ASCII whitespace.
 */
export function textSplits(): Adapted<string> {
	const splitting = strSplit(undefined);
	return {
		holds: isTextSearch,
		write(writer, value) {
			if (value instanceof StrSplit) {
				writeU8(writer, SPLIT);
				splitting.encode(writer, value);
			} else if (value instanceof SplitWhitespace) {
				writeU8(writer, WORDS);
				splitWhitespace.encode(writer, value);
			} else if (value instanceof StrLines) {
				writeU8(writer, LINES);
				lines.encode(writer, value);
			} else if (value instanceof StrMatches) {
				writeU8(writer, MATCHES);
				matchesOf.encode(writer, value);
			} else if (value instanceof SplitAsciiWhitespace) {
				writeU8(writer, ASCII_WORDS);
				asciiWords.encode(writer, value);
			} else {
				return panic("rydshift: a worker's message holds as a split of text an iterator of another kind");
			}
		},
		read(reader) {
			const kind = readU8(reader);
			if (kind === SPLIT) return splitting.decode(reader);
			if (kind === WORDS) return splitWhitespace.decode(reader);
			if (kind === LINES) return lines.decode(reader);
			if (kind === MATCHES) return matchesOf.decode(reader);
			if (kind === ASCII_WORDS) return asciiWords.decode(reader);
			return panic(`rydshift: a worker's message holds a split of text of no kind there is (${kind})`);
		},
		clone: (value, at) => (isTextSearch(value) ? cloneStrPieces().clone(value, at) : undefined),
	};
}

/** `MatchIndices` of a crate that holds `usize` as a number: its search's matches. */
export function matchIndices(): Adapted<[number, string]> {
	return {
		holds: (value) => value instanceof StrMatchIndices,
		write(writer, value) {
			if (!(value instanceof StrMatchIndices)) return panic("rydshift: a worker's message holds as match indices an iterator of another kind");
			matchesOf.encode(writer, value.matches);
		},
		read: (reader) => new StrMatchIndices(matchesOf.decode(reader)),
		clone: (value, at) => (value instanceof StrMatchIndices ? cloneStrMatchIndices().clone(value, at) : undefined),
	};
}

/** `MatchIndices` of a crate that holds `usize` as a bigint. */
export function matchIndicesWide(): Adapted<[bigint, string]> {
	return {
		holds: (value) => value instanceof StrMatchIndicesWide,
		write(writer, value) {
			if (!(value instanceof StrMatchIndicesWide)) return panic("rydshift: a worker's message holds as match indices an iterator of another kind");
			matchesOf.encode(writer, value.indices.matches);
		},
		read: (reader) => new StrMatchIndicesWide(new StrMatchIndices(matchesOf.decode(reader))),
		clone: (value, at) => (value instanceof StrMatchIndicesWide ? cloneStrMatchIndicesWide().clone(value, at) : undefined),
	};
}

/** `MatchIndices` of a crate that holds `usize` exactly: the runtime's, whose items cross into the crate as `convert` makes them. */
export function matchIndicesCrossed<U>(convert: (item: [number, string]) => U): Adapted<U> {
	return {
		holds: (value) => value instanceof CrossedIter && value.source instanceof StrMatchIndices,
		write(writer, value) {
			if (!(value instanceof CrossedIter) || !(value.source instanceof StrMatchIndices)) {
				return panic("rydshift: a worker's message holds as match indices an iterator of another kind");
			}
			matchesOf.encode(writer, value.source.matches);
		},
		read: (reader) => new CrossedIter(new StrMatchIndices(matchesOf.decode(reader)), convert),
		clone: (value, at) =>
			value instanceof CrossedIter && value.source instanceof StrMatchIndices ? cloneCrossedMatchIndices<U>().clone(value, at) : undefined,
	};
}
